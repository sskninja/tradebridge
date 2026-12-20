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

use super::{
    models::{AssessmentEvidenceView, SupplierDeclaration},
    validation::validate_country,
};

#[derive(Debug, Deserialize)]
pub struct CreateSupplierDeclarationRequest {
    pub supplier_name: String,
    pub supplier_country: String,
    pub supplier_reference: Option<String>,
    pub declaration_type: Option<String>,
    pub declaration_period_start: Option<NaiveDate>,
    pub declaration_period_end: Option<NaiveDate>,
    pub document_id: Option<Uuid>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSupplierDeclarationRequest {
    pub verification_status: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AttachEvidenceRequest {
    pub evidence_type: String,
    pub related_document_id: Option<Uuid>,
    pub related_material_id: Option<Uuid>,
    pub related_processing_step_id: Option<Uuid>,
    pub description: Option<String>,
}

pub async fn create_supplier_declaration(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<CreateSupplierDeclarationRequest>,
) -> Result<(StatusCode, Json<SupplierDeclaration>), AppError> {
    if req.supplier_name.trim().is_empty() {
        return Err(AppError::BadRequest("supplier_name is required".into()));
    }
    let country = validate_country(&req.supplier_country, "supplier_country")?;

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let decl = sqlx::query_as::<_, SupplierDeclaration>(
        r#"
        insert into public.supplier_declarations
          (organisation_id, supplier_name, supplier_country, supplier_reference, declaration_type,
           declaration_period_start, declaration_period_end, document_id, verification_status, received_at, notes)
        values ($1, $2, $3, $4, $5, $6, $7, $8, 'RECEIVED', now(), $9)
        returning id, supplier_name, supplier_country, supplier_reference, declaration_type,
                  declaration_period_start, declaration_period_end, verification_status, notes, created_at
        "#,
    )
    .bind(org_id)
    .bind(req.supplier_name.trim())
    .bind(country)
    .bind(req.supplier_reference.as_deref().map(str::trim))
    .bind(
        req.declaration_type
            .as_deref()
            .unwrap_or("MATERIAL_ORIGIN_STATEMENT"),
    )
    .bind(req.declaration_period_start)
    .bind(req.declaration_period_end)
    .bind(req.document_id)
    .bind(req.notes.as_deref().map(str::trim))
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(decl)))
}

pub async fn list_supplier_declarations(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<Vec<SupplierDeclaration>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, SupplierDeclaration>(
        r#"
        select id, supplier_name, supplier_country, supplier_reference, declaration_type,
               declaration_period_start, declaration_period_end, verification_status, notes, created_at
        from public.supplier_declarations
        where organisation_id = $1
        order by created_at desc
        "#,
    )
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn update_supplier_declaration(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, decl_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateSupplierDeclarationRequest>,
) -> Result<Json<SupplierDeclaration>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, SupplierDeclaration>(
        r#"
        update public.supplier_declarations
        set
          verification_status = coalesce($3, verification_status),
          notes = coalesce($4, notes),
          updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, supplier_name, supplier_country, supplier_reference, declaration_type,
                  declaration_period_start, declaration_period_end, verification_status, notes, created_at
        "#,
    )
    .bind(decl_id)
    .bind(org_id)
    .bind(req.verification_status.as_deref())
    .bind(req.notes.as_deref().map(str::trim))
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("supplier declaration not found".into()))?;

    tx.commit().await?;
    Ok(Json(row))
}

pub async fn attach_evidence(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, assessment_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<AttachEvidenceRequest>,
) -> Result<(StatusCode, Json<AssessmentEvidenceView>), AppError> {
    if req.evidence_type.trim().is_empty() {
        return Err(AppError::BadRequest("evidence_type is required".into()));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, AssessmentEvidenceView>(
        r#"
        insert into public.origin_assessment_evidence
          (organisation_id, assessment_id, evidence_type, related_document_id, related_material_id, related_processing_step_id, description)
        values ($1, $2, $3, $4, $5, $6, $7)
        returning id, assessment_id, evidence_type, related_document_id, related_material_id, related_processing_step_id, description, verification_status, created_at
        "#,
    )
    .bind(org_id)
    .bind(assessment_id)
    .bind(req.evidence_type.trim())
    .bind(req.related_document_id)
    .bind(req.related_material_id)
    .bind(req.related_processing_step_id)
    .bind(req.description.as_deref().map(str::trim))
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn list_evidence(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, assessment_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<AssessmentEvidenceView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, AssessmentEvidenceView>(
        r#"
        select id, assessment_id, evidence_type, related_document_id, related_material_id,
               related_processing_step_id, description, verification_status, created_at
        from public.origin_assessment_evidence
        where organisation_id = $1 and assessment_id = $2
        order by created_at desc
        "#,
    )
    .bind(org_id)
    .bind(assessment_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}
