use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

use super::{
    models::{
        AssessmentResultRow, OriginAssessmentView, OriginEligibilityStatus, TariffEligibilityStatus,
    },
    validation::validate_country,
};

#[derive(Debug, Deserialize)]
pub struct CreateOriginAssessmentRequest {
    pub agreement_id: Uuid,
    pub origin_rule_id: Option<Uuid>,
    pub origin_country: String,
    pub destination_country: String,
}

#[derive(Debug, Deserialize)]
pub struct RecordReviewRequest {
    pub approved: bool,
    pub comments: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct OriginAssessmentDetail {
    pub assessment: OriginAssessmentView,
    pub results: Vec<AssessmentResultRow>,
}

#[derive(Debug, Clone)]
pub struct DeterministicEvalInput {
    pub agreement_is_active: bool,
    pub rule_verified: bool,
    pub rule_type: Option<String>,
    pub material_count: usize,
    pub materials_missing_origin: usize,
    pub processing_steps_count: usize,
    pub verified_supplier_declarations: usize,
}

#[derive(Debug, Clone)]
pub struct DeterministicEvalOutput {
    pub tariff_eligibility_status: TariffEligibilityStatus,
    pub origin_eligibility_status: OriginEligibilityStatus,
    pub assessment_status: &'static str,
    pub missing_information: Vec<String>,
    pub checks: Vec<(&'static str, &'static str, String)>,
    pub summary: String,
}

/// Deterministic origin evaluation separating Tariff Eligibility from Origin Eligibility.
/// Unsupported or unverified legal rules always escalate to REQUIRES_HUMAN_REVIEW.
pub fn evaluate_origin_rules(input: &DeterministicEvalInput) -> DeterministicEvalOutput {
    let mut missing = Vec::new();
    let mut checks = Vec::new();

    let tariff_status = if input.agreement_is_active {
        checks.push((
            "AGREEMENT_APPLICABILITY",
            "PASSED",
            "Selected trade agreement is legally active on assessment date.".into(),
        ));
        TariffEligibilityStatus::PreferentialRateAvailable
    } else {
        checks.push((
            "AGREEMENT_APPLICABILITY",
            "NOT_APPLICABLE",
            "Trade agreement is signed/pending entry into force; preferential tariff is not yet claimable.".into(),
        ));
        TariffEligibilityStatus::PreferentialRateNotAvailable
    };

    if input.material_count == 0 {
        missing.push("Product material composition is empty".into());
    } else if input.materials_missing_origin > 0 {
        missing.push(format!(
            "{} material(s) are missing origin country",
            input.materials_missing_origin
        ));
    }

    if input.processing_steps_count == 0 {
        missing.push("Manufacturing / processing steps not recorded".into());
    }

    if input.verified_supplier_declarations == 0 {
        missing.push("No reviewed/verified supplier declarations attached".into());
    }

    let origin_status = if !input.agreement_is_active {
        OriginEligibilityStatus::NotApplicable
    } else if !input.rule_verified || input.rule_type.is_none() {
        missing.push("Verified product-specific rule text from Annex 3-B required".into());
        checks.push((
            "PRODUCT_SPECIFIC_RULE",
            "REQUIRES_HUMAN_REVIEW",
            "Product-specific rule is unverified or not structured; human review required.".into(),
        ));
        OriginEligibilityStatus::RequiresHumanReview
    } else if !missing.is_empty() {
        checks.push((
            "EVIDENCE_COMPLETENESS",
            "INSUFFICIENT_INFORMATION",
            "Mandatory material origin, processing, or supplier declaration inputs are missing."
                .into(),
        ));
        OriginEligibilityStatus::InsufficientInformation
    } else {
        checks.push((
            "PRELIMINARY_RULE_CHECK",
            "POTENTIALLY_QUALIFYING",
            "Recorded materials, processing steps, and supplier declarations satisfy structured checks; final human review required.".into(),
        ));
        OriginEligibilityStatus::PotentiallyQualifying
    };

    let assessment_status = match origin_status {
        OriginEligibilityStatus::RequiresHumanReview => "REQUIRES_REVIEW",
        OriginEligibilityStatus::InsufficientInformation => "INCOMPLETE",
        _ => "PRELIMINARY_ASSESSMENT",
    };

    let summary = format!(
        "Tariff status: {}; Origin status: {}. Missing items: {}.",
        tariff_status.as_str(),
        origin_status.as_str(),
        missing.len()
    );

    DeterministicEvalOutput {
        tariff_eligibility_status: tariff_status,
        origin_eligibility_status: origin_status,
        assessment_status,
        missing_information: missing,
        checks,
        summary,
    }
}

pub async fn create_origin_assessment(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<CreateOriginAssessmentRequest>,
) -> Result<(StatusCode, Json<OriginAssessmentView>), AppError> {
    let origin = validate_country(&req.origin_country, "origin_country")?;
    let dest = validate_country(&req.destination_country, "destination_country")?;

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let owns_product: bool = sqlx::query_scalar(
        "select exists(select 1 from public.products where id = $1 and organisation_id = $2)",
    )
    .bind(product_id)
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    if !owns_product {
        return Err(AppError::Forbidden(
            "product does not belong to this organisation".into(),
        ));
    }

    let next_version: i32 = sqlx::query_scalar(
        "select coalesce(max(assessment_version), 0) + 1 from public.origin_assessments where organisation_id = $1 and product_id = $2",
    )
    .bind(org_id)
    .bind(product_id)
    .fetch_one(&mut *tx)
    .await?;

    let view = sqlx::query_as::<_, OriginAssessmentView>(
        r#"
        insert into public.origin_assessments
          (organisation_id, product_id, agreement_id, origin_rule_id, origin_country, destination_country,
           assessment_status, tariff_eligibility_status, origin_eligibility_status, assessment_version, assessed_by)
        values ($1, $2, $3, $4, $5, $6, 'DRAFT', 'NOT_ASSESSED', 'NOT_ASSESSED', $7, $8)
        returning id, product_id, agreement_id, origin_rule_id, origin_country, destination_country,
                  assessment_status, tariff_eligibility_status, origin_eligibility_status,
                  missing_information, assessment_summary, assessment_version, review_status,
                  reviewed_by, reviewed_at, created_at
        "#,
    )
    .bind(org_id)
    .bind(product_id)
    .bind(req.agreement_id)
    .bind(req.origin_rule_id)
    .bind(origin)
    .bind(dest)
    .bind(next_version)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(view)))
}

pub async fn list_origin_assessments(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<OriginAssessmentView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, OriginAssessmentView>(
        r#"
        select id, product_id, agreement_id, origin_rule_id, origin_country, destination_country,
               assessment_status, tariff_eligibility_status, origin_eligibility_status,
               missing_information, assessment_summary, assessment_version, review_status,
               reviewed_by, reviewed_at, created_at
        from public.origin_assessments
        where organisation_id = $1 and product_id = $2
        order by assessment_version desc, created_at desc
        "#,
    )
    .bind(org_id)
    .bind(product_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn get_origin_assessment(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, assessment_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<OriginAssessmentDetail>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let assessment = sqlx::query_as::<_, OriginAssessmentView>(
        r#"
        select id, product_id, agreement_id, origin_rule_id, origin_country, destination_country,
               assessment_status, tariff_eligibility_status, origin_eligibility_status,
               missing_information, assessment_summary, assessment_version, review_status,
               reviewed_by, reviewed_at, created_at
        from public.origin_assessments
        where id = $1 and organisation_id = $2
        "#,
    )
    .bind(assessment_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("assessment not found".into()))?;

    let results = sqlx::query_as::<_, AssessmentResultRow>(
        r#"
        select id, assessment_id, rule_component, result_status, explanation, created_at
        from public.origin_assessment_results
        where organisation_id = $1 and assessment_id = $2
        order by created_at asc
        "#,
    )
    .bind(org_id)
    .bind(assessment_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(OriginAssessmentDetail {
        assessment,
        results,
    }))
}

pub async fn evaluate_assessment_handler(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, assessment_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<OriginAssessmentDetail>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row: Option<(Uuid, Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
        "select product_id, agreement_id, origin_rule_id from public.origin_assessments where id = $1 and organisation_id = $2",
    )
    .bind(assessment_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?;

    let (product_id, agreement_id, rule_id) =
        row.ok_or_else(|| AppError::NotFound("assessment not found".into()))?;

    let agreement_active: bool = match agreement_id {
        Some(aid) => sqlx::query_scalar(
            "select legal_status in ('IN_FORCE', 'PROVISIONALLY_APPLIED') from public.trade_agreements where id = $1",
        )
        .bind(aid)
        .fetch_optional(&mut *tx)
        .await?
        .unwrap_or(false),
        None => false,
    };

    let (rule_verified, rule_type): (bool, Option<String>) = match rule_id {
        Some(rid) => {
            let r: Option<(String, String)> = sqlx::query_as(
                "select verification_status, rule_type from public.origin_rules where id = $1",
            )
            .bind(rid)
            .fetch_optional(&mut *tx)
            .await?;
            match r {
                Some((vs, rt)) => (vs == "VERIFIED", Some(rt)),
                None => (false, None),
            }
        }
        None => (false, None),
    };

    let material_count: i64 = sqlx::query_scalar(
        "select count(*) from public.product_materials where product_id = $1 and organisation_id = $2",
    )
    .bind(product_id)
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let materials_missing_origin: i64 = sqlx::query_scalar(
        "select count(*) from public.product_materials where product_id = $1 and organisation_id = $2 and origin_country is null",
    )
    .bind(product_id)
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let processing_steps_count: i64 = sqlx::query_scalar(
        "select count(*) from public.product_processing_steps where product_id = $1 and organisation_id = $2",
    )
    .bind(product_id)
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let verified_decls: i64 = sqlx::query_scalar(
        "select count(*) from public.supplier_declarations where organisation_id = $1 and verification_status in ('RECEIVED', 'REVIEWED')",
    )
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    let eval = evaluate_origin_rules(&DeterministicEvalInput {
        agreement_is_active: agreement_active,
        rule_verified,
        rule_type,
        material_count: material_count as usize,
        materials_missing_origin: materials_missing_origin as usize,
        processing_steps_count: processing_steps_count as usize,
        verified_supplier_declarations: verified_decls as usize,
    });

    let missing_json = serde_json::to_value(&eval.missing_information)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let assessment = sqlx::query_as::<_, OriginAssessmentView>(
        r#"
        update public.origin_assessments
        set
          assessment_status = $3,
          tariff_eligibility_status = $4,
          origin_eligibility_status = $5,
          missing_information = $6,
          assessment_summary = $7,
          updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, product_id, agreement_id, origin_rule_id, origin_country, destination_country,
                  assessment_status, tariff_eligibility_status, origin_eligibility_status,
                  missing_information, assessment_summary, assessment_version, review_status,
                  reviewed_by, reviewed_at, created_at
        "#,
    )
    .bind(assessment_id)
    .bind(org_id)
    .bind(eval.assessment_status)
    .bind(eval.tariff_eligibility_status.as_str())
    .bind(eval.origin_eligibility_status.as_str())
    .bind(missing_json)
    .bind(&eval.summary)
    .fetch_one(&mut *tx)
    .await?;

    let mut results = Vec::with_capacity(eval.checks.len());
    for (comp, status, explanation) in eval.checks {
        let r = sqlx::query_as::<_, AssessmentResultRow>(
            r#"
            insert into public.origin_assessment_results
              (organisation_id, assessment_id, rule_component, result_status, explanation)
            values ($1, $2, $3, $4, $5)
            returning id, assessment_id, rule_component, result_status, explanation, created_at
            "#,
        )
        .bind(org_id)
        .bind(assessment_id)
        .bind(comp)
        .bind(status)
        .bind(explanation)
        .fetch_one(&mut *tx)
        .await?;
        results.push(r);
    }

    tx.commit().await?;
    Ok(Json(OriginAssessmentDetail {
        assessment,
        results,
    }))
}

pub async fn submit_for_review(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, assessment_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<OriginAssessmentView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let view = sqlx::query_as::<_, OriginAssessmentView>(
        r#"
        update public.origin_assessments
        set assessment_status = 'REQUIRES_REVIEW', review_status = 'PENDING_HUMAN_REVIEW', updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, product_id, agreement_id, origin_rule_id, origin_country, destination_country,
                  assessment_status, tariff_eligibility_status, origin_eligibility_status,
                  missing_information, assessment_summary, assessment_version, review_status,
                  reviewed_by, reviewed_at, created_at
        "#,
    )
    .bind(assessment_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("assessment not found".into()))?;

    tx.commit().await?;
    Ok(Json(view))
}

pub async fn record_review(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, assessment_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<RecordReviewRequest>,
) -> Result<Json<OriginAssessmentView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let (assess_status, review_status) = if req.approved {
        ("REVIEWED", "APPROVED")
    } else {
        ("REJECTED", "REJECTED")
    };

    let view = sqlx::query_as::<_, OriginAssessmentView>(
        r#"
        update public.origin_assessments
        set
          assessment_status = $3,
          review_status = $4,
          assessment_summary = coalesce($5, assessment_summary),
          reviewed_by = $6,
          reviewed_at = now(),
          updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, product_id, agreement_id, origin_rule_id, origin_country, destination_country,
                  assessment_status, tariff_eligibility_status, origin_eligibility_status,
                  missing_information, assessment_summary, assessment_version, review_status,
                  reviewed_by, reviewed_at, created_at
        "#,
    )
    .bind(assessment_id)
    .bind(org_id)
    .bind(assess_status)
    .bind(review_status)
    .bind(req.comments.as_deref().map(str::trim))
    .bind(user.user_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("assessment not found".into()))?;

    tx.commit().await?;
    Ok(Json(view))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inapplicable_agreement_sets_tariff_and_origin_not_applicable() {
        let out = evaluate_origin_rules(&DeterministicEvalInput {
            agreement_is_active: false,
            rule_verified: true,
            rule_type: Some("SPECIFIC_PROCESS".into()),
            material_count: 1,
            materials_missing_origin: 0,
            processing_steps_count: 2,
            verified_supplier_declarations: 1,
        });
        assert_eq!(
            out.tariff_eligibility_status,
            TariffEligibilityStatus::PreferentialRateNotAvailable
        );
        assert_eq!(
            out.origin_eligibility_status,
            OriginEligibilityStatus::NotApplicable
        );
    }

    #[test]
    fn unverified_rule_escalates_to_human_review() {
        let out = evaluate_origin_rules(&DeterministicEvalInput {
            agreement_is_active: true,
            rule_verified: false,
            rule_type: Some("SPECIFIC_PROCESS".into()),
            material_count: 1,
            materials_missing_origin: 0,
            processing_steps_count: 2,
            verified_supplier_declarations: 1,
        });
        assert_eq!(
            out.origin_eligibility_status,
            OriginEligibilityStatus::RequiresHumanReview
        );
        assert_eq!(out.assessment_status, "REQUIRES_REVIEW");
    }

    #[test]
    fn missing_material_origin_returns_insufficient_information() {
        let out = evaluate_origin_rules(&DeterministicEvalInput {
            agreement_is_active: true,
            rule_verified: true,
            rule_type: Some("SPECIFIC_PROCESS".into()),
            material_count: 2,
            materials_missing_origin: 1,
            processing_steps_count: 2,
            verified_supplier_declarations: 1,
        });
        assert_eq!(
            out.origin_eligibility_status,
            OriginEligibilityStatus::InsufficientInformation
        );
        assert!(!out.missing_information.is_empty());
    }
}
