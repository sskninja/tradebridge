use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

use super::{
    models::{
        DocumentDetailResponse, DocumentExtractionView, DocumentType, DocumentVersionView,
        DocumentView,
    },
    ocr::{ExtractionOutcomeStatus, ExtractionProvider, UnconfiguredExtractionProvider},
    validation::{is_ocr_supported_mime, validate_file_metadata},
};

#[derive(Debug, Deserialize)]
pub struct ListDocumentsQuery {
    pub search: Option<String>,
    pub document_type: Option<String>,
    pub processing_status: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct CreateDocumentRequest {
    pub filename: String,
    pub display_name: Option<String>,
    pub document_type: DocumentType,
    pub product_id: Option<Uuid>,
    pub storage_path: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub checksum: Option<String>,
    pub expiry_date: Option<NaiveDate>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateDocumentRequest {
    pub display_name: Option<String>,
    pub document_type: Option<DocumentType>,
}

#[derive(Debug, Deserialize)]
pub struct AddDocumentVersionRequest {
    pub storage_path: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub checksum: Option<String>,
    pub filename: String,
}

#[derive(Debug, Serialize)]
pub struct DownloadInfoResponse {
    pub storage_bucket: String,
    pub storage_path: String,
    pub signed_url_ttl_seconds: u64,
}

#[derive(Debug, Deserialize)]
pub struct ReviewExtractionRequest {
    pub user_corrections: serde_json::Value,
    pub approved: bool,
}

async fn ensure_org_role(
    tx: &mut Transaction<'_, Postgres>,
    org_id: Uuid,
    user_id: Uuid,
    require_writer: bool,
) -> Result<(), AppError> {
    let role: Option<String> = sqlx::query_scalar(
        r#"
        select m.role
        from public.organisation_members m
        inner join public.organisations o on o.id = m.organisation_id
        where m.organisation_id = $1
          and m.user_id = $2
          and m.status = 'ACTIVE'
          and o.archived_at is null
        "#,
    )
    .bind(org_id)
    .bind(user_id)
    .fetch_optional(&mut **tx)
    .await?;

    match role.as_deref() {
        Some("OWNER") | Some("ADMIN") | Some("MEMBER") => Ok(()),
        Some("VIEWER") if !require_writer => Ok(()),
        Some(_) => Err(AppError::Forbidden("insufficient organisation role".into())),
        None => Err(AppError::Forbidden(
            "active organisation membership required".into(),
        )),
    }
}

pub async fn list_documents(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Query(q): Query<ListDocumentsQuery>,
) -> Result<Json<Vec<DocumentView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, false).await?;

    let limit = q.limit.unwrap_or(20).clamp(1, 100);
    let offset = q.offset.unwrap_or(0).max(0);
    let search_pat = q
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));

    let rows = sqlx::query_as::<_, DocumentView>(
        r#"
        select id, organisation_id, product_id, original_filename, display_name, document_type,
               mime_type, size_bytes, checksum, storage_bucket, storage_path,
               current_version_id, processing_status, expiry_date, created_at, updated_at
        from public.documents
        where organisation_id = $1
          and archived_at is null
          and ($2::text is null or document_type = $2)
          and ($3::text is null or processing_status = $3)
          and ($4::text is null or coalesce(display_name, filename) ilike $4)
        order by updated_at desc
        limit $5 offset $6
        "#,
    )
    .bind(org_id)
    .bind(q.document_type.as_deref().filter(|s| !s.is_empty()))
    .bind(q.processing_status.as_deref().filter(|s| !s.is_empty()))
    .bind(search_pat)
    .bind(limit)
    .bind(offset)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn create_document(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<CreateDocumentRequest>,
) -> Result<(StatusCode, Json<DocumentView>), AppError> {
    let org_prefix = format!("{org_id}/");
    validate_file_metadata(
        &req.filename,
        &req.storage_path,
        &req.mime_type,
        req.size_bytes,
        &org_prefix,
    )?;

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let display = req
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| req.filename.trim());

    let doc = sqlx::query_as::<_, DocumentView>(
        r#"
        insert into public.documents
          (organisation_id, product_id, filename, original_filename, display_name, document_type,
           mime_type, size_bytes, checksum, storage_bucket, storage_path, processing_status, expiry_date, uploaded_by)
        values ($1, $2, $3, $3, $4, $5, $6, $7, $8, 'trade-documents', $9, 'UPLOADED', $10, $11)
        returning id, organisation_id, product_id, original_filename, display_name, document_type,
                  mime_type, size_bytes, checksum, storage_bucket, storage_path,
                  current_version_id, processing_status, expiry_date, created_at, updated_at
        "#,
    )
    .bind(org_id)
    .bind(req.product_id)
    .bind(req.filename.trim())
    .bind(display)
    .bind(req.document_type.as_str())
    .bind(&req.mime_type)
    .bind(req.size_bytes)
    .bind(req.checksum.as_deref().map(str::trim))
    .bind(req.storage_path.trim())
    .bind(req.expiry_date)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    let version_id: Uuid = sqlx::query_scalar(
        r#"
        insert into public.document_versions
          (document_id, version_number, storage_path, checksum, file_size_bytes, mime_type, ocr_review_status, created_by)
        values ($1, 1, $2, $3, $4, $5, 'NOT_RUN', $6)
        returning id
        "#,
    )
    .bind(doc.id)
    .bind(&doc.storage_path)
    .bind(&doc.checksum)
    .bind(doc.size_bytes)
    .bind(&doc.mime_type)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    let updated_doc = sqlx::query_as::<_, DocumentView>(
        r#"
        update public.documents
        set current_version_id = $2
        where id = $1
        returning id, organisation_id, product_id, original_filename, display_name, document_type,
                  mime_type, size_bytes, checksum, storage_bucket, storage_path,
                  current_version_id, processing_status, expiry_date, created_at, updated_at
        "#,
    )
    .bind(doc.id)
    .bind(version_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(updated_doc)))
}

pub async fn get_document(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, doc_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<DocumentDetailResponse>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, false).await?;

    let document = sqlx::query_as::<_, DocumentView>(
        r#"
        select id, organisation_id, product_id, original_filename, display_name, document_type,
               mime_type, size_bytes, checksum, storage_bucket, storage_path,
               current_version_id, processing_status, expiry_date, created_at, updated_at
        from public.documents
        where id = $1 and organisation_id = $2 and archived_at is null
        "#,
    )
    .bind(doc_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("document not found".into()))?;

    let versions = sqlx::query_as::<_, DocumentVersionView>(
        r#"
        select id, document_id, version_number, storage_path, checksum, file_size_bytes, mime_type, created_by, created_at
        from public.document_versions
        where document_id = $1
        order by version_number desc
        "#,
    )
    .bind(doc_id)
    .fetch_all(&mut *tx)
    .await?;

    let latest_extraction = sqlx::query_as::<_, DocumentExtractionView>(
        r#"
        select id, document_id, version_id, provider_name, extraction_status,
               extracted_fields, user_corrections, review_status, reviewed_by, reviewed_at,
               error_message, created_at
        from public.document_extractions
        where document_id = $1 and organisation_id = $2
        order by created_at desc
        limit 1
        "#,
    )
    .bind(doc_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(DocumentDetailResponse {
        document,
        versions,
        latest_extraction,
        malware_scan_note: "Files have not been malware-scanned.",
    }))
}

pub async fn update_document(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, doc_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateDocumentRequest>,
) -> Result<Json<DocumentView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let doc = sqlx::query_as::<_, DocumentView>(
        r#"
        update public.documents
        set
          display_name = coalesce($3, display_name),
          document_type = coalesce($4, document_type),
          updated_at = now()
        where id = $1 and organisation_id = $2 and archived_at is null
        returning id, organisation_id, product_id, original_filename, display_name, document_type,
                  mime_type, size_bytes, checksum, storage_bucket, storage_path,
                  current_version_id, processing_status, expiry_date, created_at, updated_at
        "#,
    )
    .bind(doc_id)
    .bind(org_id)
    .bind(
        req.display_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
    )
    .bind(req.document_type.map(|t| t.as_str()))
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("document not found".into()))?;

    tx.commit().await?;
    Ok(Json(doc))
}

pub async fn archive_document(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, doc_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let res = sqlx::query(
        "update public.documents set archived_at = now(), updated_at = now() where id = $1 and organisation_id = $2",
    )
    .bind(doc_id)
    .bind(org_id)
    .execute(&mut *tx)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("document not found".into()));
    }

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_versions(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, doc_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<DocumentVersionView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, false).await?;

    let exists: bool = sqlx::query_scalar(
        "select exists(select 1 from public.documents where id = $1 and organisation_id = $2)",
    )
    .bind(doc_id)
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    if !exists {
        return Err(AppError::NotFound("document not found".into()));
    }

    let versions = sqlx::query_as::<_, DocumentVersionView>(
        r#"
        select id, document_id, version_number, storage_path, checksum, file_size_bytes, mime_type, created_by, created_at
        from public.document_versions
        where document_id = $1
        order by version_number desc
        "#,
    )
    .bind(doc_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(versions))
}

pub async fn add_version(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, doc_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<AddDocumentVersionRequest>,
) -> Result<(StatusCode, Json<DocumentVersionView>), AppError> {
    let org_prefix = format!("{org_id}/");
    validate_file_metadata(
        &req.filename,
        &req.storage_path,
        &req.mime_type,
        req.size_bytes,
        &org_prefix,
    )?;

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let next_ver: i32 = sqlx::query_scalar(
        "select coalesce(max(version_number), 0) + 1 from public.document_versions where document_id = $1",
    )
    .bind(doc_id)
    .fetch_one(&mut *tx)
    .await?;

    let version = sqlx::query_as::<_, DocumentVersionView>(
        r#"
        insert into public.document_versions
          (document_id, version_number, storage_path, checksum, file_size_bytes, mime_type, ocr_review_status, created_by)
        values ($1, $2, $3, $4, $5, $6, 'NOT_RUN', $7)
        returning id, document_id, version_number, storage_path, checksum, file_size_bytes, mime_type, created_by, created_at
        "#,
    )
    .bind(doc_id)
    .bind(next_ver)
    .bind(req.storage_path.trim())
    .bind(req.checksum.as_deref().map(str::trim))
    .bind(req.size_bytes)
    .bind(&req.mime_type)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        update public.documents
        set current_version_id = $3, storage_path = $4, size_bytes = $5, checksum = $6, mime_type = $7, updated_at = now()
        where id = $1 and organisation_id = $2
        "#,
    )
    .bind(doc_id)
    .bind(org_id)
    .bind(version.id)
    .bind(&version.storage_path)
    .bind(req.size_bytes)
    .bind(&version.checksum)
    .bind(&req.mime_type)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(version)))
}

pub async fn get_download_info(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, doc_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<DownloadInfoResponse>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, false).await?;

    let row: Option<(String, String)> = sqlx::query_as(
        "select storage_bucket, storage_path from public.documents where id = $1 and organisation_id = $2 and archived_at is null",
    )
    .bind(doc_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?;

    let (storage_bucket, storage_path) =
        row.ok_or_else(|| AppError::NotFound("document not found".into()))?;

    tx.commit().await?;
    Ok(Json(DownloadInfoResponse {
        storage_bucket,
        storage_path,
        signed_url_ttl_seconds: 60,
    }))
}

pub async fn run_extraction(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, doc_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<DocumentExtractionView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let doc_row: Option<(String, String, String, Option<Uuid>)> = sqlx::query_as(
        "select document_type, storage_path, mime_type, current_version_id from public.documents where id = $1 and organisation_id = $2 and archived_at is null",
    )
    .bind(doc_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?;

    let (doc_type, storage_path, mime_type, current_version_id) =
        doc_row.ok_or_else(|| AppError::NotFound("document not found".into()))?;

    if !is_ocr_supported_mime(&mime_type) {
        return Err(AppError::BadRequest(
            "OCR extraction is only supported for PDF, PNG, and JPEG files".into(),
        ));
    }

    let version_id = current_version_id
        .ok_or_else(|| AppError::BadRequest("document has no active version".into()))?;

    let provider = UnconfiguredExtractionProvider;
    let outcome = provider.extract(&doc_type, &storage_path, &mime_type)?;

    let doc_status = match outcome.status {
        ExtractionOutcomeStatus::NotConfigured => "EXTRACTION_NOT_CONFIGURED",
        ExtractionOutcomeStatus::Completed => "EXTRACTED_PENDING_REVIEW",
        ExtractionOutcomeStatus::Failed => "FAILED",
    };

    sqlx::query(
        "update public.documents set processing_status = $2, updated_at = now() where id = $1",
    )
    .bind(doc_id)
    .bind(doc_status)
    .execute(&mut *tx)
    .await?;

    let extraction = sqlx::query_as::<_, DocumentExtractionView>(
        r#"
        insert into public.document_extractions
          (organisation_id, document_id, version_id, provider_name, extraction_status, extracted_fields, error_message)
        values ($1, $2, $3, $4, $5, $6, $7)
        returning id, document_id, version_id, provider_name, extraction_status,
                  extracted_fields, user_corrections, review_status, reviewed_by, reviewed_at,
                  error_message, created_at
        "#,
    )
    .bind(org_id)
    .bind(doc_id)
    .bind(version_id)
    .bind(outcome.provider_name)
    .bind(outcome.status.as_str())
    .bind(outcome.extracted_fields)
    .bind(outcome.error_message)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(extraction))
}

pub async fn get_extraction(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, doc_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<DocumentExtractionView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, false).await?;

    let row = sqlx::query_as::<_, DocumentExtractionView>(
        r#"
        select id, document_id, version_id, provider_name, extraction_status,
               extracted_fields, user_corrections, review_status, reviewed_by, reviewed_at,
               error_message, created_at
        from public.document_extractions
        where document_id = $1 and organisation_id = $2
        order by created_at desc
        limit 1
        "#,
    )
    .bind(doc_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("no extraction record found".into()))?;

    tx.commit().await?;
    Ok(Json(row))
}

pub async fn review_extraction(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, doc_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<ReviewExtractionRequest>,
) -> Result<Json<DocumentExtractionView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let review_status = if req.approved { "ACCEPTED" } else { "REJECTED" };

    let row = sqlx::query_as::<_, DocumentExtractionView>(
        r#"
        update public.document_extractions
        set user_corrections = $3, review_status = $4, reviewed_by = $5, reviewed_at = now(), updated_at = now()
        where id = (
          select id from public.document_extractions
          where document_id = $1 and organisation_id = $2
          order by created_at desc
          limit 1
        )
        returning id, document_id, version_id, provider_name, extraction_status,
                  extracted_fields, user_corrections, review_status, reviewed_by, reviewed_at,
                  error_message, created_at
        "#,
    )
    .bind(doc_id)
    .bind(org_id)
    .bind(req.user_corrections)
    .bind(review_status)
    .bind(user.user_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("no extraction record found".into()))?;

    sqlx::query("update public.documents set processing_status = 'REVIEWED', updated_at = now() where id = $1")
        .bind(doc_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;
    Ok(Json(row))
}
