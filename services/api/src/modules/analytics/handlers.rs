use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::Serialize;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

use super::{
    export::render_csv,
    models::{AnalyticsOverview, CurrencyTotal, OriginComplianceSummary, SupplierMetric},
};

pub async fn get_overview(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<AnalyticsOverview>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let active_projects: i64 = sqlx::query_scalar(
        "select count(*) from public.trade_projects where owner_organisation_id = $1 and archived_at is null and status not in ('COMPLETED', 'CANCELLED')",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let open_rfqs: i64 = sqlx::query_scalar(
        "select count(*) from public.rfqs where buyer_organisation_id = $1 and status in ('SENT', 'VIEWED')",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let submitted_quotations: i64 = sqlx::query_scalar(
        "select count(*) from public.quotations where (buyer_organisation_id = $1 or supplier_organisation_id = $1) and status in ('SUBMITTED', 'UNDER_REVIEW')",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let issued_purchase_orders: i64 = sqlx::query_scalar(
        "select count(*) from public.trade_orders where (buyer_organisation_id = $1 or supplier_organisation_id = $1) and status in ('ISSUED', 'ACKNOWLEDGED', 'IN_PRODUCTION', 'READY_FOR_DISPATCH', 'DISPATCHED')",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let active_shipments: i64 = sqlx::query_scalar(
        "select count(*) from public.shipments where organisation_id = $1 and archived_at is null and shipment_status not in ('DELIVERED', 'CANCELLED')",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let delivered_shipments: i64 = sqlx::query_scalar(
        "select count(*) from public.shipments where organisation_id = $1 and archived_at is null and shipment_status = 'DELIVERED'",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let open_shipment_exceptions: i64 = sqlx::query_scalar(
        "select count(*) from public.shipment_exceptions where organisation_id = $1 and resolution_status in ('OPEN', 'UNDER_REVIEW', 'ACTION_REQUIRED')",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let open_tasks: i64 = sqlx::query_scalar(
        "select count(*) from public.tasks where organisation_id = $1 and archived_at is null and status in ('OPEN', 'IN_PROGRESS', 'BLOCKED')",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let pending_document_reviews: i64 = sqlx::query_scalar(
        "select count(*) from public.documents where organisation_id = $1 and archived_at is null and processing_status = 'EXTRACTED_PENDING_REVIEW'",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let origin_reviews_required: i64 = sqlx::query_scalar(
        "select count(*) from public.origin_assessments where organisation_id = $1 and assessment_status in ('REQUIRES_REVIEW', 'INCOMPLETE')",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let compliance_reviews_required: i64 = sqlx::query_scalar(
        "select count(*) from public.compliance_assessments where organisation_id = $1 and overall_readiness in ('REVIEW_REQUIRED', 'EVIDENCE_PENDING', 'INCOMPLETE')",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let po_totals_by_currency = sqlx::query_as::<_, CurrencyTotal>(
        r#"
        select currency, count(*) as count, coalesce(sum(total_amount), 0)::float8 as total_amount
        from public.trade_orders
        where (buyer_organisation_id = $1 or supplier_organisation_id = $1)
          and status <> 'CANCELLED'
        group by currency
        order by currency asc
        "#,
    )
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(AnalyticsOverview {
        active_projects,
        open_rfqs,
        submitted_quotations,
        issued_purchase_orders,
        active_shipments,
        delivered_shipments,
        open_shipment_exceptions,
        open_tasks,
        pending_document_reviews,
        origin_reviews_required,
        compliance_reviews_required,
        po_totals_by_currency,
    }))
}

pub async fn get_supplier_analytics(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<Vec<SupplierMetric>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    // Only buyer-owned RFQs/quotes are aggregated here so supplier confidentiality is preserved.
    let rows = sqlx::query_as::<_, SupplierMetric>(
        r#"
        select
          r.supplier_organisation_id,
          o.name as supplier_name,
          count(distinct r.id) as rfqs_received,
          count(distinct case when q.status <> 'DRAFT' then q.id end) as quotations_submitted,
          count(distinct case when q.status = 'ACCEPTED' then q.id end) as accepted_quotations,
          count(distinct po.id) as purchase_orders_received
        from public.rfqs r
        left join public.organisations o on o.id = r.supplier_organisation_id
        left join public.quotations q on q.rfq_id = r.id
        left join public.trade_orders po on po.quotation_id = q.id
        where r.buyer_organisation_id = $1
        group by r.supplier_organisation_id, o.name
        order by rfqs_received desc
        "#,
    )
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn get_origin_compliance_analytics(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<OriginComplianceSummary>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let origin_total: i64 = sqlx::query_scalar(
        "select count(*) from public.origin_assessments where organisation_id = $1",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let origin_requires_review: i64 = sqlx::query_scalar(
        "select count(*) from public.origin_assessments where organisation_id = $1 and origin_eligibility_status = 'REQUIRES_HUMAN_REVIEW'",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let origin_insufficient_info: i64 = sqlx::query_scalar(
        "select count(*) from public.origin_assessments where organisation_id = $1 and origin_eligibility_status = 'INSUFFICIENT_INFORMATION'",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let compliance_total: i64 = sqlx::query_scalar(
        "select count(*) from public.compliance_assessments where organisation_id = $1",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let compliance_review_required: i64 = sqlx::query_scalar(
        "select count(*) from public.compliance_assessments where organisation_id = $1 and overall_readiness = 'REVIEW_REQUIRED'",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let compliance_evidence_pending: i64 = sqlx::query_scalar(
        "select count(*) from public.compliance_assessments where organisation_id = $1 and overall_readiness = 'EVIDENCE_PENDING'",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(OriginComplianceSummary {
        origin_total,
        origin_requires_review,
        origin_insufficient_info,
        compliance_total,
        compliance_review_required,
        compliance_evidence_pending,
    }))
}

#[derive(Debug, Serialize)]
pub struct GenericReportResponse {
    pub report_type: String,
    pub headers: Vec<&'static str>,
    pub rows: Vec<Vec<String>>,
}

async fn build_report_data(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    org_id: Uuid,
    report_type: &str,
) -> Result<(Vec<&'static str>, Vec<Vec<String>>), AppError> {
    match report_type {
        "projects" => {
            let rows: Vec<(String, String, String, String, String)> = sqlx::query_as(
                r#"
                select coalesce(project_reference, ''), title, trade_direction, coalesce(destination_country, ''), status
                from public.trade_projects
                where owner_organisation_id = $1 and archived_at is null
                order by updated_at desc
                limit 200
                "#,
            )
            .bind(org_id)
            .fetch_all(&mut **tx)
            .await?;
            Ok((
                vec!["Reference", "Title", "Direction", "Destination", "Status"],
                rows.into_iter()
                    .map(|r| vec![r.0, r.1, r.2, r.3, r.4])
                    .collect(),
            ))
        }
        "purchase-orders" => {
            let rows: Vec<(String, String, f64, String)> = sqlx::query_as(
                r#"
                select reference_no, currency, total_amount::float8, status
                from public.trade_orders
                where buyer_organisation_id = $1 or supplier_organisation_id = $1
                order by created_at desc
                limit 200
                "#,
            )
            .bind(org_id)
            .fetch_all(&mut **tx)
            .await?;
            Ok((
                vec!["PO Reference", "Currency", "Total Amount", "Status"],
                rows.into_iter()
                    .map(|r| vec![r.0, r.1, format!("{:.2}", r.2), r.3])
                    .collect(),
            ))
        }
        "shipments" => {
            let rows: Vec<(String, String, String, String, String)> = sqlx::query_as(
                r#"
                select coalesce(shipment_reference, ''), transport_mode, coalesce(origin_country, ''), coalesce(destination_country, ''), shipment_status
                from public.shipments
                where organisation_id = $1 and archived_at is null
                order by updated_at desc
                limit 200
                "#,
            )
            .bind(org_id)
            .fetch_all(&mut **tx)
            .await?;
            Ok((
                vec!["Shipment Ref", "Mode", "Origin", "Destination", "Status"],
                rows.into_iter()
                    .map(|r| vec![r.0, r.1, r.2, r.3, r.4])
                    .collect(),
            ))
        }
        "documents" => {
            let rows: Vec<(String, String, i64, String)> = sqlx::query_as(
                r#"
                select coalesce(display_name, filename), document_type, size_bytes, processing_status
                from public.documents
                where organisation_id = $1 and archived_at is null
                order by created_at desc
                limit 200
                "#,
            )
            .bind(org_id)
            .fetch_all(&mut **tx)
            .await?;
            Ok((
                vec!["Document Name", "Type", "Size (Bytes)", "Status"],
                rows.into_iter()
                    .map(|r| vec![r.0, r.1, r.2.to_string(), r.3])
                    .collect(),
            ))
        }
        _ => Err(AppError::BadRequest(
            "unsupported report_type; use projects, purchase-orders, shipments, or documents"
                .into(),
        )),
    }
}

pub async fn get_report(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, report_type)): Path<(Uuid, String)>,
) -> Result<Json<GenericReportResponse>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let (headers, rows) = build_report_data(&mut tx, org_id, &report_type).await?;
    tx.commit().await?;

    Ok(Json(GenericReportResponse {
        report_type,
        headers,
        rows,
    }))
}

pub async fn export_report_csv(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, report_type)): Path<(Uuid, String)>,
) -> Result<impl IntoResponse, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let (headers, rows) = build_report_data(&mut tx, org_id, &report_type).await?;
    tx.commit().await?;

    let csv = render_csv(&headers, &rows);
    let disposition = format!("attachment; filename=\"{report_type}-report.csv\"");

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (header::CONTENT_DISPOSITION, disposition),
        ],
        csv,
    ))
}
