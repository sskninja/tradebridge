use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::post,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

#[derive(Debug, Serialize, Deserialize)]
pub struct OriginAssessmentInput {
    pub product_id: Uuid,
    pub hs_heading: String,
    pub manufacturing_country: String,
    pub qualifying_processes_completed: Vec<String>,
    pub has_supplier_declarations: bool,
    pub non_originating_weight_pct: f64,
    pub max_tolerance_pct: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct OriginAssessmentResult {
    pub rule_evaluated: String,
    pub conditions_satisfied: Vec<String>,
    pub conditions_not_satisfied: Vec<String>,
    pub missing_evidence: Vec<String>,
    pub source_reference: String,
    pub assessment_version: i32,
    pub review_status: &'static str,
}

/// Deterministic origin evaluation. Always requires human review before certification.
pub fn evaluate_origin(input: &OriginAssessmentInput) -> OriginAssessmentResult {
    let mut satisfied = Vec::new();
    let mut not_satisfied = Vec::new();
    let mut missing = Vec::new();

    if input.manufacturing_country.trim().eq_ignore_ascii_case("IN") {
        satisfied.push("Final manufacturing performed in India (IN)".into());
    } else {
        not_satisfied.push("Final manufacturing is not recorded in India (IN)".into());
    }

    if input.qualifying_processes_completed.len() >= 2 {
        satisfied.push(format!(
            "Multiple processing stages recorded ({})",
            input.qualifying_processes_completed.join(", ")
        ));
    } else {
        not_satisfied.push(
            "Insufficient qualifying textile processing stages recorded for double-transformation check".into(),
        );
    }

    let tolerance = input.max_tolerance_pct.unwrap_or(10.0);
    if input.non_originating_weight_pct <= tolerance {
        satisfied.push(format!(
            "Non-originating material weight ({:.2}%) within {:.2}% tolerance",
            input.non_originating_weight_pct, tolerance
        ));
    } else {
        not_satisfied.push(format!(
            "Non-originating material weight ({:.2}%) exceeds {:.2}% tolerance",
            input.non_originating_weight_pct, tolerance
        ));
    }

    if input.has_supplier_declarations {
        satisfied.push("Supplier origin declarations attached".into());
    } else {
        missing.push("Signed supplier declaration(s) for yarn/fabric origin".into());
    }

    missing.push("Human verification against verbatim Annex 3-B Product-Specific Rule".into());

    OriginAssessmentResult {
        rule_evaluated: format!(
            "EU-India FTA Chapter 3 / Annex 3-B candidate rule for HS {}",
            input.hs_heading.trim()
        ),
        conditions_satisfied: satisfied,
        conditions_not_satisfied: not_satisfied,
        missing_evidence: missing,
        source_reference: "EU-India FTA Chapter 3 & Annexes 3-A/3-B (pending line-by-line PSR verification)".into(),
        assessment_version: 1,
        review_status: "PENDING_HUMAN_REVIEW",
    }
}

async fn assess_origin_handler(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(input): Json<OriginAssessmentInput>,
) -> Result<(StatusCode, Json<OriginAssessmentResult>), AppError> {
    if input.hs_heading.trim().is_empty() {
        return Err(AppError::BadRequest("hs_heading is required".into()));
    }

    let result = evaluate_origin(&input);

    if let Some(pool) = &state.db {
        let mut tx = begin_authed_tx(pool, &user).await?;
        let is_member: bool = sqlx::query_scalar(
            "select exists(select 1 from public.organisation_members where organisation_id = $1 and user_id = $2)",
        )
        .bind(org_id)
        .bind(user.user_id)
        .fetch_one(&mut *tx)
        .await?;

        if !is_member {
            return Err(AppError::Forbidden("not a member of this organisation".into()));
        }

        let inputs_json = serde_json::to_value(&input)
            .map_err(|e| AppError::Internal(e.to_string()))?;
        let sat_json = serde_json::to_value(&result.conditions_satisfied)
            .map_err(|e| AppError::Internal(e.to_string()))?;
        let unsat_json = serde_json::to_value(&result.conditions_not_satisfied)
            .map_err(|e| AppError::Internal(e.to_string()))?;
        let miss_json = serde_json::to_value(&result.missing_evidence)
            .map_err(|e| AppError::Internal(e.to_string()))?;

        sqlx::query(
            r#"
            insert into public.origin_assessments
              (organisation_id, product_id, assessment_version, inputs_json, satisfied_conditions, unsatisfied_conditions, missing_evidence, review_status)
            values ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
        )
        .bind(org_id)
        .bind(input.product_id)
        .bind(result.assessment_version)
        .bind(inputs_json)
        .bind(sat_json)
        .bind(unsat_json)
        .bind(miss_json)
        .bind(result.review_status)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
    } else {
        let _ = require_pool(&state.db)?;
    }

    Ok((StatusCode::CREATED, Json(result)))
}

pub fn router() -> Router<AppState> {
    Router::new().route("/api/v1/organisations/{org_id}/origin/assess", post(assess_origin_handler))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_assessment_always_requires_human_review_and_flags_missing_decl() {
        let input = OriginAssessmentInput {
            product_id: Uuid::new_v4(),
            hs_heading: "6109".into(),
            manufacturing_country: "IN".into(),
            qualifying_processes_completed: vec!["knitting".into(), "making-up".into()],
            has_supplier_declarations: false,
            non_originating_weight_pct: 5.0,
            max_tolerance_pct: Some(10.0),
        };
        let res = evaluate_origin(&input);
        assert_eq!(res.review_status, "PENDING_HUMAN_REVIEW");
        assert!(res.conditions_not_satisfied.is_empty());
        assert!(res
            .missing_evidence
            .iter()
            .any(|m| m.contains("supplier declaration")));
    }

    #[test]
    fn origin_assessment_flags_tolerance_exceeded() {
        let input = OriginAssessmentInput {
            product_id: Uuid::new_v4(),
            hs_heading: "6203".into(),
            manufacturing_country: "IN".into(),
            qualifying_processes_completed: vec!["making-up".into()],
            has_supplier_declarations: true,
            non_originating_weight_pct: 18.0,
            max_tolerance_pct: Some(10.0),
        };
        let res = evaluate_origin(&input);
        assert_eq!(res.conditions_not_satisfied.len(), 2);
    }
}
