use serde::Serialize;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, FromRow)]
pub struct CurrencyTotal {
    pub currency: String,
    pub count: i64,
    pub total_amount: f64,
}

#[derive(Debug, Serialize)]
pub struct AnalyticsOverview {
    pub active_projects: i64,
    pub open_rfqs: i64,
    pub submitted_quotations: i64,
    pub issued_purchase_orders: i64,
    pub active_shipments: i64,
    pub delivered_shipments: i64,
    pub open_shipment_exceptions: i64,
    pub open_tasks: i64,
    pub pending_document_reviews: i64,
    pub origin_reviews_required: i64,
    pub compliance_reviews_required: i64,
    pub po_totals_by_currency: Vec<CurrencyTotal>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct SupplierMetric {
    pub supplier_organisation_id: Uuid,
    pub supplier_name: Option<String>,
    pub rfqs_received: i64,
    pub quotations_submitted: i64,
    pub accepted_quotations: i64,
    pub purchase_orders_received: i64,
}

#[derive(Debug, Serialize)]
pub struct OriginComplianceSummary {
    pub origin_total: i64,
    pub origin_requires_review: i64,
    pub origin_insufficient_info: i64,
    pub compliance_total: i64,
    pub compliance_review_required: i64,
    pub compliance_evidence_pending: i64,
}
