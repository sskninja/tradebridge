pub mod applicability;
pub mod assessments;
pub mod evidence;
pub mod models;
pub mod requirements;
pub mod test_records;
pub mod validation;

use axum::{
    routing::{get, patch, post},
    Json, Router,
};

use crate::{auth::AuthUser, AppState};

async fn legacy_check_handler(
    _user: AuthUser,
    Json(input): Json<applicability::LegacyComplianceCheckInput>,
) -> Json<Vec<applicability::LegacyComplianceItem>> {
    Json(applicability::legacy_check(&input))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/compliance/check", post(legacy_check_handler))
        .route("/v1/compliance/requirements", get(requirements::list_requirements))
        .route(
            "/v1/compliance/requirements/{req_id}",
            get(requirements::get_requirement),
        )
        .route(
            "/v1/organisations/{org_id}/products/{product_id}/compliance-assessments",
            get(assessments::list_assessments).post(assessments::create_assessment),
        )
        .route(
            "/v1/organisations/{org_id}/compliance-assessments/{assessment_id}",
            get(assessments::get_assessment),
        )
        .route(
            "/v1/organisations/{org_id}/compliance-assessments/{assessment_id}/evaluate",
            post(assessments::evaluate_assessment),
        )
        .route(
            "/v1/organisations/{org_id}/compliance-assessments/{assessment_id}/submit-for-review",
            post(assessments::submit_for_review),
        )
        .route(
            "/v1/organisations/{org_id}/compliance-assessments/{assessment_id}/record-review",
            post(assessments::record_review),
        )
        .route(
            "/v1/organisations/{org_id}/compliance-assessments/{assessment_id}/items/{item_id}",
            patch(assessments::update_assessment_item),
        )
        .route(
            "/v1/organisations/{org_id}/compliance-assessments/{assessment_id}/items/{item_id}/evidence",
            get(evidence::list_evidence).post(evidence::attach_evidence),
        )
        .route(
            "/v1/organisations/{org_id}/compliance-evidence/{evidence_id}",
            patch(evidence::update_evidence),
        )
        .route(
            "/v1/organisations/{org_id}/products/{product_id}/test-records",
            get(test_records::list_test_records).post(test_records::create_test_record),
        )
        .route(
            "/v1/organisations/{org_id}/test-records/{test_record_id}",
            patch(test_records::update_test_record).delete(test_records::delete_test_record),
        )
}
