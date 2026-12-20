use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

use super::{
    applicability::{
        evaluate_requirement_applicability, ProductAttributesInput, RequirementConditionSpec,
    },
    models::{ApplicabilityStatus, ComplianceAssessmentItemView, ComplianceAssessmentView},
    validation::validate_country,
};

#[derive(Debug, Deserialize)]
pub struct CreateComplianceAssessmentRequest {
    pub destination_country: String,
    pub assessment_date: Option<NaiveDate>,
}

#[derive(Debug, Deserialize)]
pub struct EvaluateComplianceRequest {
    pub textile_fibre_pct: Option<f64>,
    pub has_animal_origin_parts: Option<bool>,
    pub has_metal_trims: Option<bool>,
    pub has_packaging: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAssessmentItemRequest {
    pub compliance_status: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RecordComplianceReviewRequest {
    pub summary: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ComplianceAssessmentDetail {
    pub assessment: ComplianceAssessmentView,
    pub items: Vec<ComplianceAssessmentItemView>,
}

#[derive(FromRow)]
struct DbReqRow {
    id: Uuid,
    requirement_code: String,
    effective_from: Option<NaiveDate>,
    effective_to: Option<NaiveDate>,
    applicability_conditions: serde_json::Value,
}

pub async fn create_assessment(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<CreateComplianceAssessmentRequest>,
) -> Result<(StatusCode, Json<ComplianceAssessmentView>), AppError> {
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

    let date = req
        .assessment_date
        .unwrap_or_else(|| chrono::Utc::now().date_naive());

    let view = sqlx::query_as::<_, ComplianceAssessmentView>(
        r#"
        insert into public.compliance_assessments
          (organisation_id, product_id, destination_country, assessment_status, overall_readiness, assessed_by, assessment_date)
        values ($1, $2, $3, 'DRAFT', 'NOT_ASSESSED', $4, $5)
        returning id, product_id, destination_country, assessment_status, overall_readiness,
                  assessment_date, summary, reviewed_by, reviewed_at, created_at
        "#,
    )
    .bind(org_id)
    .bind(product_id)
    .bind(dest)
    .bind(user.user_id)
    .bind(date)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(view)))
}

pub async fn list_assessments(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<ComplianceAssessmentView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, ComplianceAssessmentView>(
        r#"
        select id, product_id, destination_country, assessment_status, overall_readiness,
               assessment_date, summary, reviewed_by, reviewed_at, created_at
        from public.compliance_assessments
        where organisation_id = $1 and product_id = $2
        order by created_at desc
        "#,
    )
    .bind(org_id)
    .bind(product_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

async fn load_assessment_items(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    org_id: Uuid,
    assessment_id: Uuid,
) -> Result<Vec<ComplianceAssessmentItemView>, AppError> {
    let items = sqlx::query_as::<_, ComplianceAssessmentItemView>(
        r#"
        select i.id, i.assessment_id, i.requirement_id, r.requirement_code, r.requirement_name,
               r.requirement_type, i.applicability_status, i.compliance_status,
               i.applicability_reason, i.missing_information, i.notes, s.source_url
        from public.compliance_assessment_items i
        inner join public.compliance_requirements r on r.id = i.requirement_id
        left join public.compliance_sources s on s.id = r.source_id
        where i.organisation_id = $1 and i.assessment_id = $2
        order by r.requirement_code asc
        "#,
    )
    .bind(org_id)
    .bind(assessment_id)
    .fetch_all(&mut **tx)
    .await?;
    Ok(items)
}

pub async fn get_assessment(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, assessment_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ComplianceAssessmentDetail>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let assessment = sqlx::query_as::<_, ComplianceAssessmentView>(
        r#"
        select id, product_id, destination_country, assessment_status, overall_readiness,
               assessment_date, summary, reviewed_by, reviewed_at, created_at
        from public.compliance_assessments
        where id = $1 and organisation_id = $2
        "#,
    )
    .bind(assessment_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("compliance assessment not found".into()))?;

    let items = load_assessment_items(&mut tx, org_id, assessment_id).await?;
    tx.commit().await?;
    Ok(Json(ComplianceAssessmentDetail { assessment, items }))
}

pub async fn evaluate_assessment(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, assessment_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<EvaluateComplianceRequest>,
) -> Result<Json<ComplianceAssessmentDetail>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let assessment_row: Option<(Uuid, NaiveDate)> = sqlx::query_as(
        "select product_id, assessment_date from public.compliance_assessments where id = $1 and organisation_id = $2",
    )
    .bind(assessment_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?;

    let (_product_id, assessment_date) = assessment_row
        .ok_or_else(|| AppError::NotFound("compliance assessment not found".into()))?;

    let reqs = sqlx::query_as::<_, DbReqRow>(
        r#"
        select id, requirement_code, effective_from, effective_to, applicability_conditions
        from public.compliance_requirements
        where requirement_code is not null
        "#,
    )
    .fetch_all(&mut *tx)
    .await?;

    let attrs = ProductAttributesInput {
        textile_fibre_pct: req.textile_fibre_pct,
        has_animal_origin_parts: req.has_animal_origin_parts,
        has_metal_trims: req.has_metal_trims,
        has_packaging: req.has_packaging,
        assessment_date,
    };

    sqlx::query(
        "delete from public.compliance_assessment_items where organisation_id = $1 and assessment_id = $2",
    )
    .bind(org_id)
    .bind(assessment_id)
    .execute(&mut *tx)
    .await?;

    let mut needs_review = false;
    let mut has_applicable = false;

    for r in reqs {
        let eval = evaluate_requirement_applicability(
            &RequirementConditionSpec {
                code: r.requirement_code,
                effective_from: r.effective_from,
                effective_to: r.effective_to,
                conditions: r.applicability_conditions,
            },
            &attrs,
        );

        if matches!(
            eval.status,
            ApplicabilityStatus::RequiresReview | ApplicabilityStatus::Unknown
        ) {
            needs_review = true;
        }
        if matches!(
            eval.status,
            ApplicabilityStatus::Applicable | ApplicabilityStatus::Conditional
        ) {
            has_applicable = true;
        }

        let comp_status = match eval.status {
            ApplicabilityStatus::NotApplicable => "NOT_APPLICABLE",
            ApplicabilityStatus::RequiresReview | ApplicabilityStatus::Unknown => {
                "INFORMATION_REQUIRED"
            }
            _ => "EVIDENCE_PENDING",
        };

        let missing_json = serde_json::to_value(&eval.missing_information)
            .map_err(|e| AppError::Internal(e.to_string()))?;

        sqlx::query(
            r#"
            insert into public.compliance_assessment_items
              (organisation_id, assessment_id, requirement_id, applicability_status, compliance_status, applicability_reason, missing_information)
            values ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(org_id)
        .bind(assessment_id)
        .bind(r.id)
        .bind(eval.status.as_str())
        .bind(comp_status)
        .bind(eval.reason)
        .bind(missing_json)
        .execute(&mut *tx)
        .await?;
    }

    let readiness = if needs_review {
        "REVIEW_REQUIRED"
    } else if has_applicable {
        "EVIDENCE_PENDING"
    } else {
        "NOT_APPLICABLE"
    };

    let assessment = sqlx::query_as::<_, ComplianceAssessmentView>(
        r#"
        update public.compliance_assessments
        set assessment_status = 'IN_PROGRESS', overall_readiness = $3, updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, product_id, destination_country, assessment_status, overall_readiness,
                  assessment_date, summary, reviewed_by, reviewed_at, created_at
        "#,
    )
    .bind(assessment_id)
    .bind(org_id)
    .bind(readiness)
    .fetch_one(&mut *tx)
    .await?;

    let items = load_assessment_items(&mut tx, org_id, assessment_id).await?;
    tx.commit().await?;
    Ok(Json(ComplianceAssessmentDetail { assessment, items }))
}

pub async fn update_assessment_item(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, assessment_id, item_id)): Path<(Uuid, Uuid, Uuid)>,
    Json(req): Json<UpdateAssessmentItemRequest>,
) -> Result<Json<ComplianceAssessmentItemView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let res = sqlx::query(
        r#"
        update public.compliance_assessment_items
        set
          compliance_status = coalesce($4, compliance_status),
          notes = coalesce($5, notes),
          updated_at = now()
        where id = $1 and assessment_id = $2 and organisation_id = $3
        "#,
    )
    .bind(item_id)
    .bind(assessment_id)
    .bind(org_id)
    .bind(req.compliance_status.as_deref())
    .bind(req.notes.as_deref().map(str::trim))
    .execute(&mut *tx)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("assessment item not found".into()));
    }

    let items = load_assessment_items(&mut tx, org_id, assessment_id).await?;
    let item = items
        .into_iter()
        .find(|i| i.id == item_id)
        .ok_or_else(|| AppError::NotFound("assessment item not found".into()))?;

    tx.commit().await?;
    Ok(Json(item))
}

pub async fn submit_for_review(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, assessment_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ComplianceAssessmentView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let view = sqlx::query_as::<_, ComplianceAssessmentView>(
        r#"
        update public.compliance_assessments
        set assessment_status = 'READY_FOR_REVIEW', updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, product_id, destination_country, assessment_status, overall_readiness,
                  assessment_date, summary, reviewed_by, reviewed_at, created_at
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
    Json(req): Json<RecordComplianceReviewRequest>,
) -> Result<Json<ComplianceAssessmentView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let view = sqlx::query_as::<_, ComplianceAssessmentView>(
        r#"
        update public.compliance_assessments
        set
          assessment_status = 'REVIEWED',
          summary = coalesce($3, summary),
          reviewed_by = $4,
          reviewed_at = now(),
          updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, product_id, destination_country, assessment_status, overall_readiness,
                  assessment_date, summary, reviewed_by, reviewed_at, created_at
        "#,
    )
    .bind(assessment_id)
    .bind(org_id)
    .bind(req.summary.as_deref().map(str::trim))
    .bind(user.user_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("assessment not found".into()))?;

    tx.commit().await?;
    Ok(Json(view))
}
