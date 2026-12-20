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

use super::models::RfqView;

#[derive(Debug, Deserialize)]
pub struct CreateRfqRequest {
    pub supplier_organisation_id: Uuid,
    pub rfq_reference: String,
    pub response_deadline: Option<NaiveDate>,
    pub currency: Option<String>,
    pub delivery_destination: Option<String>,
    pub incoterm: Option<String>,
    pub payment_terms: Option<String>,
    pub additional_instructions: Option<String>,
}

pub async fn create_rfq(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, project_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<CreateRfqRequest>,
) -> Result<(StatusCode, Json<RfqView>), AppError> {
    if req.rfq_reference.trim().is_empty() {
        return Err(AppError::BadRequest("rfq_reference is required".into()));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, RfqView>(
        r#"
        insert into public.rfqs
          (project_id, buyer_organisation_id, supplier_organisation_id, rfq_reference,
           response_deadline, currency, delivery_destination, incoterm, payment_terms,
           additional_instructions, status, created_by)
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'DRAFT', $11)
        returning id, project_id, buyer_organisation_id, supplier_organisation_id, rfq_reference,
                  response_deadline, currency, delivery_destination, incoterm, payment_terms,
                  status, created_at
        "#,
    )
    .bind(project_id)
    .bind(org_id)
    .bind(req.supplier_organisation_id)
    .bind(req.rfq_reference.trim())
    .bind(req.response_deadline)
    .bind(req.currency.as_deref().unwrap_or("EUR"))
    .bind(req.delivery_destination.as_deref().map(str::trim))
    .bind(req.incoterm.as_deref().map(str::trim))
    .bind(req.payment_terms.as_deref().map(str::trim))
    .bind(req.additional_instructions.as_deref().map(str::trim))
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn list_rfqs(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, project_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<RfqView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, RfqView>(
        r#"
        select id, project_id, buyer_organisation_id, supplier_organisation_id, rfq_reference,
               response_deadline, currency, delivery_destination, incoterm, payment_terms,
               status, created_at
        from public.rfqs
        where project_id = $1
          and (buyer_organisation_id = $2 or (status <> 'DRAFT' and supplier_organisation_id = $2))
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

pub async fn send_rfq(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, rfq_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<RfqView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, RfqView>(
        r#"
        update public.rfqs
        set status = 'SENT', issue_date = current_date, updated_at = now()
        where id = $1 and buyer_organisation_id = $2 and status = 'DRAFT'
        returning id, project_id, buyer_organisation_id, supplier_organisation_id, rfq_reference,
                  response_deadline, currency, delivery_destination, incoterm, payment_terms,
                  status, created_at
        "#,
    )
    .bind(rfq_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::BadRequest("draft RFQ not found".into()))?;

    tx.commit().await?;
    Ok(Json(row))
}
