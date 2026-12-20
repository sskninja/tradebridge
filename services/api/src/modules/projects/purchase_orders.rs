use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::NaiveDate;
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

use super::{
    models::{PoStatus, PurchaseOrderView},
    validation::can_transition_po,
};

#[derive(Debug, Deserialize)]
pub struct CreatePoRequest {
    pub quotation_id: Uuid,
    pub reference_no: String,
    pub delivery_destination: Option<String>,
    pub promised_delivery_date: Option<NaiveDate>,
}

pub async fn create_purchase_order(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, project_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<CreatePoRequest>,
) -> Result<(StatusCode, Json<PurchaseOrderView>), AppError> {
    if req.reference_no.trim().is_empty() {
        return Err(AppError::BadRequest("reference_no is required".into()));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let quote: Option<(Uuid, String, f64, Option<String>, Option<String>)> = sqlx::query_as(
        r#"
        select supplier_organisation_id, currency, total_amount::float8, incoterm, payment_terms
        from public.quotations
        where id = $1 and project_id = $2 and buyer_organisation_id = $3 and status = 'ACCEPTED'
        "#,
    )
    .bind(req.quotation_id)
    .bind(project_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?;

    let (supplier_org_id, currency, total_amount, incoterm, payment_terms) =
        quote.ok_or_else(|| {
            AppError::BadRequest("accepted quotation not found for this project".into())
        })?;

    let snapshot = serde_json::json!({
        "quotation_id": req.quotation_id,
        "currency": currency,
        "total_amount": total_amount,
        "incoterm": incoterm,
        "payment_terms": payment_terms,
    });

    let po = sqlx::query_as::<_, PurchaseOrderView>(
        r#"
        insert into public.trade_orders
          (project_id, order_type, buyer_organisation_id, supplier_organisation_id, quotation_id,
           reference_no, currency, total_amount, incoterm, delivery_destination, payment_terms,
           promised_delivery_date, snapshot_json, status, created_by)
        values ($1, 'PURCHASE_ORDER', $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, 'DRAFT', $13)
        returning id, project_id, buyer_organisation_id, supplier_organisation_id, quotation_id,
                  reference_no, currency, total_amount::float8 as total_amount, incoterm,
                  delivery_destination, payment_terms, promised_delivery_date, status,
                  issued_at, acknowledged_at, created_at
        "#,
    )
    .bind(project_id)
    .bind(org_id)
    .bind(supplier_org_id)
    .bind(req.quotation_id)
    .bind(req.reference_no.trim())
    .bind(&currency)
    .bind(total_amount)
    .bind(&incoterm)
    .bind(req.delivery_destination.as_deref().map(str::trim))
    .bind(&payment_terms)
    .bind(req.promised_delivery_date)
    .bind(snapshot)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(po)))
}

pub async fn list_purchase_orders(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, project_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<PurchaseOrderView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, PurchaseOrderView>(
        r#"
        select id, project_id, buyer_organisation_id, supplier_organisation_id, quotation_id,
               reference_no, currency, total_amount::float8 as total_amount, incoterm,
               delivery_destination, payment_terms, promised_delivery_date, status,
               issued_at, acknowledged_at, created_at
        from public.trade_orders
        where project_id = $1 and (buyer_organisation_id = $2 or supplier_organisation_id = $2)
        order by created_at desc
        "#,
    )
    .bind(project_id)
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn transition_purchase_order(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, po_id)): Path<(Uuid, Uuid)>,
    target: PoStatus,
    require_supplier: bool,
) -> Result<Json<PurchaseOrderView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row: Option<(String, Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
        "select status, buyer_organisation_id, supplier_organisation_id from public.trade_orders where id = $1 for update",
    )
    .bind(po_id)
    .fetch_optional(&mut *tx)
    .await?;

    let (curr_str, buyer_id, supplier_id) =
        row.ok_or_else(|| AppError::NotFound("purchase order not found".into()))?;

    if require_supplier {
        if supplier_id != Some(org_id) {
            return Err(AppError::Forbidden(
                "only the supplier organisation can acknowledge this PO".into(),
            ));
        }
    } else if buyer_id != Some(org_id) {
        return Err(AppError::Forbidden(
            "only the buyer organisation can issue or cancel this PO".into(),
        ));
    }

    let current = PoStatus::from_db(&curr_str)
        .ok_or_else(|| AppError::Internal("invalid PO status".into()))?;
    if !can_transition_po(current, target) {
        return Err(AppError::BadRequest(format!(
            "cannot transition PO from {} to {}",
            current.as_str(),
            target.as_str()
        )));
    }

    let po = sqlx::query_as::<_, PurchaseOrderView>(
        r#"
        update public.trade_orders
        set status = $2,
            issued_at = case when $2 = 'ISSUED' then now() else issued_at end,
            acknowledged_at = case when $2 = 'ACKNOWLEDGED' then now() else acknowledged_at end,
            updated_at = now()
        where id = $1
        returning id, project_id, buyer_organisation_id, supplier_organisation_id, quotation_id,
                  reference_no, currency, total_amount::float8 as total_amount, incoterm,
                  delivery_destination, payment_terms, promised_delivery_date, status,
                  issued_at, acknowledged_at, created_at
        "#,
    )
    .bind(po_id)
    .bind(target.as_str())
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(po))
}
