pub mod assessment;
pub mod evidence;
pub mod models;
pub mod processing;
pub mod rules;
pub mod validation;

use axum::{
    routing::{get, patch, post},
    Router,
};

use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/trade-intelligence/origin-rules",
            get(rules::list_origin_rules),
        )
        .route(
            "/v1/organisations/{org_id}/products/{product_id}/processing-steps",
            get(processing::list_processing_steps).post(processing::create_processing_step),
        )
        .route(
            "/v1/organisations/{org_id}/products/{product_id}/processing-steps/{step_id}",
            patch(processing::update_processing_step).delete(processing::delete_processing_step),
        )
        .route(
            "/v1/organisations/{org_id}/supplier-declarations",
            get(evidence::list_supplier_declarations).post(evidence::create_supplier_declaration),
        )
        .route(
            "/v1/organisations/{org_id}/supplier-declarations/{decl_id}",
            patch(evidence::update_supplier_declaration),
        )
        .route(
            "/v1/organisations/{org_id}/products/{product_id}/origin-assessments",
            get(assessment::list_origin_assessments).post(assessment::create_origin_assessment),
        )
        .route(
            "/v1/organisations/{org_id}/origin-assessments/{assessment_id}",
            get(assessment::get_origin_assessment),
        )
        .route(
            "/v1/organisations/{org_id}/origin-assessments/{assessment_id}/evaluate",
            post(assessment::evaluate_assessment_handler),
        )
        .route(
            "/v1/organisations/{org_id}/origin-assessments/{assessment_id}/submit-for-review",
            post(assessment::submit_for_review),
        )
        .route(
            "/v1/organisations/{org_id}/origin-assessments/{assessment_id}/record-review",
            post(assessment::record_review),
        )
        .route(
            "/v1/organisations/{org_id}/origin-assessments/{assessment_id}/evidence",
            get(evidence::list_evidence).post(evidence::attach_evidence),
        )
}
