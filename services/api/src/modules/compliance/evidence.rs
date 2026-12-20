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

use super::models::ComplianceEvidenceView;

#[derive(Debug, Deserialize)]
pub struct CreateComplianceEvidenceRequest {
    pub document_id: Option<Uuid>,
    pub evidence_type: String,
    pub evidence_reference: Option<String>,
    pub issued_by: Option<String>,
    pub issued_at: Option<NaiveDate>,
    pub expires_at: Option<NaiveDate>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateComplianceEvidenceRequest {
    pub verification_status: Option<String>,
    pub notes: Option<String>,
}

pub async fn attach_evidence(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, _assessment_id, item_id)): Path<(Uuid, Uuid, Uuid)>,
    Json(req): Json<CreateComplianceEvidenceRequest>,
) -> Result<(StatusCode, Json<ComplianceEvidenceView>), AppError> {
    if req.evidence_type.trim().is_empty() {
        return Err(AppError::BadRequest("evidence_type is required".into()));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, ComplianceEvidenceView>(
        r#"
        insert into public.compliance_evidence
          (organisation_id, assessment_item_id, document_id, evidence_type, evidence_reference, issued_by, issued_at, expires_at, verification_status, notes)
        values ($1, $2, $3, $4, $5, $6, $7, $8, 'SUBMITTED', $9)
        returning id, assessment_item_id, document_id, evidence_type, evidence_reference, issued_by, issued_at, expires_at, verification_status, notes, created_at
        "#,
    )
    .bind(org_id)
    .bind(item_id)
    .bind(req.document_id)
    .bind(req.evidence_type.trim())
    .bind(req.evidence_reference.as_deref().map(str::trim))
    .bind(req.issued_by.as_deref().map(str::trim))
    .bind(req.issued_at)
    .bind(req.expires_at)
    .bind(req.notes.as_deref().map(str::trim))
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn list_evidence(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, _assessment_id, item_id)): Path<(Uuid, Uuid, Uuid)>,
) -> Result<Json<Vec<ComplianceEvidenceView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, ComplianceEvidenceView>(
        r#"
        select id, assessment_item_id, document_id, evidence_type, evidence_reference, issued_by, issued_at, expires_at, verification_status, notes, created_at
        from public.compliance_evidence
        where organisation_id = $1 and assessment_item_id = $2
        order by created_at desc
        "#,
    )
    .bind(org_id)
    .bind(item_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn update_evidence(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, evidence_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateComplianceEvidenceRequest>,
) -> Result<Json<ComplianceEvidenceView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, ComplianceEvidenceView>(
        r#"
        update public.compliance_evidence
        set
          verification_status = coalesce($3, verification_status),
          notes = coalesce($4, notes),
          updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, assessment_item_id, document_id, evidence_type, evidence_reference, issued_by, issued_at, expires_at, verification_status, notes, created_at
        "#,
    )
    .bind(evidence_id)
    .bind(org_id)
    .bind(req.verification_status.as_deref())
    .bind(req.notes.as_deref().map(str::trim))
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("compliance evidence not found".into()))?;

    tx.commit().await?;
    Ok(Json(row))
}
