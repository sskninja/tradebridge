use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

use super::{models::QuotationView, validation::compute_line_total};

#[derive(Debug, Deserialize)]
pub struct QuotationLineInput {
    pub project_product_id: Option<Uuid>,
    pub description: String,
    pub quantity: f64,
    pub unit_price: f64,
    pub estimated_production_days: Option<i32>,
    pub supplier_notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateQuotationRequest {
    pub quotation_reference: String,
    pub valid_until: Option<NaiveDate>,
    pub currency: Option<String>,
    pub payment_terms: Option<String>,
    pub incoterm: Option<String>,
    pub lead_time_days: Option<i32>,
    pub moq: Option<i32>,
    pub shipping_estimate: Option<f64>,
    #[serde(default)]
    pub lines: Vec<QuotationLineInput>,
}

#[derive(Debug, Serialize)]
pub struct QuoteComparisonRow {
    pub quotation_id: Uuid,
    pub quotation_reference: String,
    pub supplier_organisation_id: Uuid,
    pub supplier_name: Option<String>,
    pub currency: String,
    pub total_amount: f64,
    pub shipping_estimate: Option<f64>,
    pub incoterm: Option<String>,
    pub payment_terms: Option<String>,
    pub lead_time_days: Option<i32>,
    pub moq: Option<i32>,
    pub valid_until: Option<NaiveDate>,
    pub status: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct QuoteComparisonResponse {
    pub project_id: Uuid,
    pub has_mixed_currencies: bool,
    pub rows: Vec<QuoteComparisonRow>,
}

pub async fn create_quotation(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, rfq_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<CreateQuotationRequest>,
) -> Result<(StatusCode, Json<QuotationView>), AppError> {
    if req.quotation_reference.trim().is_empty() {
        return Err(AppError::BadRequest(
            "quotation_reference is required".into(),
        ));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rfq_info: Option<(Uuid, Uuid, Uuid)> = sqlx::query_as(
        "select project_id, buyer_organisation_id, supplier_organisation_id from public.rfqs where id = $1 and supplier_organisation_id = $2 and status <> 'DRAFT'",
    )
    .bind(rfq_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?;

    let (project_id, buyer_org_id, supplier_org_id) =
        rfq_info.ok_or_else(|| AppError::Forbidden("RFQ not shared with this supplier".into()))?;

    let currency = req.currency.as_deref().unwrap_or("EUR");
    let mut total = 0.0_f64;
    for l in &req.lines {
        total += compute_line_total(l.quantity, l.unit_price)?;
    }

    let q = sqlx::query_as::<_, QuotationView>(
        r#"
        insert into public.quotations
          (rfq_id, project_id, buyer_organisation_id, supplier_organisation_id, quotation_reference,
           valid_until, currency, payment_terms, incoterm, lead_time_days, moq, shipping_estimate,
           total_amount, status, created_by)
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, 'DRAFT', $14)
        returning id, rfq_id, project_id, buyer_organisation_id, supplier_organisation_id,
                  quotation_reference, version_number, valid_until, currency, payment_terms,
                  incoterm, lead_time_days, moq, shipping_estimate::float8 as shipping_estimate,
                  total_amount::float8 as total_amount, status, created_at
        "#,
    )
    .bind(rfq_id)
    .bind(project_id)
    .bind(buyer_org_id)
    .bind(supplier_org_id)
    .bind(req.quotation_reference.trim())
    .bind(req.valid_until)
    .bind(currency)
    .bind(req.payment_terms.as_deref().map(str::trim))
    .bind(req.incoterm.as_deref().map(str::trim))
    .bind(req.lead_time_days)
    .bind(req.moq)
    .bind(req.shipping_estimate)
    .bind(total)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    for l in req.lines {
        let line_total = compute_line_total(l.quantity, l.unit_price)?;
        sqlx::query(
            r#"
            insert into public.quotation_lines
              (quotation_id, project_product_id, description, quantity, unit_price, total_line_value, currency, estimated_production_days, supplier_notes)
            values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
        )
        .bind(q.id)
        .bind(l.project_product_id)
        .bind(l.description.trim())
        .bind(l.quantity)
        .bind(l.unit_price)
        .bind(line_total)
        .bind(currency)
        .bind(l.estimated_production_days)
        .bind(l.supplier_notes.as_deref().map(str::trim))
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(q)))
}

pub async fn submit_quotation(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, quotation_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<QuotationView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let q = sqlx::query_as::<_, QuotationView>(
        r#"
        update public.quotations
        set status = 'SUBMITTED', updated_at = now()
        where id = $1 and supplier_organisation_id = $2 and status = 'DRAFT'
        returning id, rfq_id, project_id, buyer_organisation_id, supplier_organisation_id,
                  quotation_reference, version_number, valid_until, currency, payment_terms,
                  incoterm, lead_time_days, moq, shipping_estimate::float8 as shipping_estimate,
                  total_amount::float8 as total_amount, status, created_at
        "#,
    )
    .bind(quotation_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::BadRequest("draft quotation not found".into()))?;

    tx.commit().await?;
    Ok(Json(q))
}

pub async fn accept_or_reject_quotation(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, quotation_id)): Path<(Uuid, Uuid)>,
    accept: bool,
) -> Result<Json<QuotationView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let target_status = if accept { "ACCEPTED" } else { "REJECTED" };
    let q = sqlx::query_as::<_, QuotationView>(
        r#"
        update public.quotations
        set status = $3, updated_at = now()
        where id = $1 and buyer_organisation_id = $2 and status in ('SUBMITTED', 'UNDER_REVIEW')
        returning id, rfq_id, project_id, buyer_organisation_id, supplier_organisation_id,
                  quotation_reference, version_number, valid_until, currency, payment_terms,
                  incoterm, lead_time_days, moq, shipping_estimate::float8 as shipping_estimate,
                  total_amount::float8 as total_amount, status, created_at
        "#,
    )
    .bind(quotation_id)
    .bind(org_id)
    .bind(target_status)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::BadRequest("submitted quotation not found for buyer".into()))?;

    tx.commit().await?;
    Ok(Json(q))
}

pub async fn compare_quotations(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, project_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<QuoteComparisonResponse>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows: Vec<(
        Uuid,
        String,
        Uuid,
        Option<String>,
        String,
        f64,
        Option<f64>,
        Option<String>,
        Option<String>,
        Option<i32>,
        Option<i32>,
        Option<NaiveDate>,
        String,
    )> = sqlx::query_as(
        r#"
            select q.id, q.quotation_reference, q.supplier_organisation_id, o.name,
                   q.currency, q.total_amount::float8, q.shipping_estimate::float8,
                   q.incoterm, q.payment_terms, q.lead_time_days, q.moq, q.valid_until, q.status
            from public.quotations q
            left join public.organisations o on o.id = q.supplier_organisation_id
            where q.project_id = $1 and q.buyer_organisation_id = $2 and q.status <> 'DRAFT'
            order by q.created_at desc
            "#,
    )
    .bind(project_id)
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;

    let mut currencies = std::collections::HashSet::new();
    let mut out_rows = Vec::with_capacity(rows.len());
    for r in rows {
        currencies.insert(r.4.clone());
        let mut warnings = Vec::new();
        if r.6.is_none() {
            warnings.push("Shipping estimate not provided (not assumed to be zero).".into());
        }
        out_rows.push(QuoteComparisonRow {
            quotation_id: r.0,
            quotation_reference: r.1,
            supplier_organisation_id: r.2,
            supplier_name: r.3,
            currency: r.4,
            total_amount: r.5,
            shipping_estimate: r.6,
            incoterm: r.7,
            payment_terms: r.8,
            lead_time_days: r.9,
            moq: r.10,
            valid_until: r.11,
            status: r.12,
            warnings,
        });
    }

    Ok(Json(QuoteComparisonResponse {
        project_id,
        has_mixed_currencies: currencies.len() > 1,
        rows: out_rows,
    }))
}
