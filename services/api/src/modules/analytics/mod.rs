pub mod export;
pub mod handlers;
pub mod models;

use axum::{routing::get, Router};

use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/organisations/{org_id}/analytics/overview",
            get(handlers::get_overview),
        )
        .route(
            "/v1/organisations/{org_id}/analytics/suppliers",
            get(handlers::get_supplier_analytics),
        )
        .route(
            "/v1/organisations/{org_id}/analytics/origin-compliance",
            get(handlers::get_origin_compliance_analytics),
        )
        .route(
            "/v1/organisations/{org_id}/reports/{report_type}",
            get(handlers::get_report),
        )
        .route(
            "/v1/organisations/{org_id}/reports/{report_type}/export",
            get(handlers::export_report_csv),
        )
}
