use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, patch},
    Json, Router,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

pub const MAX_DOCUMENT_BYTES: i64 = 25 * 1024 * 1024;
pub const ALLOWED_MIME_TYPES: &[&str] = &[
    "application/pdf",
    "image/png",
    "image/jpeg",
    "text/csv",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DocumentCategory {
    CommercialInvoice,
    PackingList,
    PurchaseOrder,
    SupplierDeclaration,
    Certificate,
    TestReport,
    ShippingDocument,
}

impl DocumentCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CommercialInvoice => "COMMERCIAL_INVOICE",
            Self::PackingList => "PACKING_LIST",
            Self::PurchaseOrder => "PURCHASE_ORDER",
            Self::SupplierDeclaration => "SUPPLIER_DECLARATION",
            Self::Certificate => "CERTIFICATE",
            Self::TestReport => "TEST_REPORT",
            Self::ShippingDocument => "SHIPPING_DOCUMENT",
        }
    }
}

/// Small replaceable OCR abstraction. Extracted text always requires human review.
pub trait OcrProvider: Send + Sync {
    fn extract_text(&self, storage_path: &str, mime_type: &str) -> Result<String, AppError>;
}

pub struct StubOcrProvider;

impl OcrProvider for StubOcrProvider {
    fn extract_text(&self, storage_path: &str, mime_type: &str) -> Result<String, AppError> {
        Ok(format!(
            "[OCR pending adapter configuration for {storage_path} ({mime_type})]"
        ))
    }
}

#[derive(Debug, Deserialize)]
pub struct RegisterDocumentRequest {
    pub project_id: Option<Uuid>,
    pub category: DocumentCategory,
    pub filename: String,
    pub storage_path: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub expiry_date: Option<NaiveDate>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentRecord {
    pub id: Uuid,
    pub organisation_id: Uuid,
    pub project_id: Option<Uuid>,
    pub category: String,
    pub filename: String,
    pub storage_path: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub expiry_date: Option<NaiveDate>,
    pub verification_status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct ReviewOcrRequest {
    pub corrected_text: String,
    pub approved: bool,
}

pub fn validate_document_upload(req: &RegisterDocumentRequest) -> Result<(), AppError> {
    if req.filename.trim().is_empty() || req.storage_path.trim().is_empty() {
        return Err(AppError::BadRequest(
            "filename and storage_path are required".into(),
        ));
    }
    if req.size_bytes <= 0 || req.size_bytes > MAX_DOCUMENT_BYTES {
        return Err(AppError::BadRequest(
            "document size must be between 1 byte and 25 MB".into(),
        ));
    }
    if !ALLOWED_MIME_TYPES.contains(&req.mime_type.as_str()) {
        return Err(AppError::BadRequest("unsupported document MIME type".into()));
    }
    Ok(())
}

async fn list_documents(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<Vec<DocumentRecord>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, DocumentRecord>(
        r#"
        select id, organisation_id, project_id, category, filename, storage_path, mime_type, size_bytes, expiry_date, verification_status, created_at
        from public.documents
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

async fn register_document(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<RegisterDocumentRequest>,
) -> Result<(StatusCode, Json<DocumentRecord>), AppError> {
    validate_document_upload(&req)?;

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let doc = sqlx::query_as::<_, DocumentRecord>(
        r#"
        insert into public.documents (organisation_id, project_id, category, filename, storage_path, mime_type, size_bytes, expiry_date, uploaded_by)
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        returning id, organisation_id, project_id, category, filename, storage_path, mime_type, size_bytes, expiry_date, verification_status, created_at
        "#,
    )
    .bind(org_id)
    .bind(req.project_id)
    .bind(req.category.as_str())
    .bind(req.filename.trim())
    .bind(req.storage_path.trim())
    .bind(&req.mime_type)
    .bind(req.size_bytes)
    .bind(req.expiry_date)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        insert into public.document_versions (document_id, version_number, storage_path, ocr_review_status, created_by)
        values ($1, 1, $2, 'NOT_RUN', $3)
        "#,
    )
    .bind(doc.id)
    .bind(&doc.storage_path)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(doc)))
}

async fn review_ocr(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, doc_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<ReviewOcrRequest>,
) -> Result<StatusCode, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let status = if req.approved { "VERIFIED" } else { "REJECTED" };
    let updated = sqlx::query(
        r#"
        update public.document_versions dv
        set ocr_text = $3, ocr_review_status = $4
        from public.documents d
        where dv.document_id = d.id
          and d.id = $1
          and d.organisation_id = $2
        "#,
    )
    .bind(doc_id)
    .bind(org_id)
    .bind(req.corrected_text.trim())
    .bind(status)
    .execute(&mut *tx)
    .await?;

    if updated.rows_affected() == 0 {
        return Err(AppError::NotFound("document not found".into()));
    }

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/organisations/{org_id}/documents",
            get(list_documents).post(register_document),
        )
        .route(
            "/api/v1/organisations/{org_id}/documents/{doc_id}/ocr-review",
            patch(review_ocr),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_disallowed_mime_and_oversize_document() {
        let bad_mime = RegisterDocumentRequest {
            project_id: None,
            category: DocumentCategory::CommercialInvoice,
            filename: "invoice.exe".into(),
            storage_path: "org/invoice.exe".into(),
            mime_type: "application/x-msdownload".into(),
            size_bytes: 1024,
            expiry_date: None,
        };
        assert!(validate_document_upload(&bad_mime).is_err());

        let too_big = RegisterDocumentRequest {
            project_id: None,
            category: DocumentCategory::CommercialInvoice,
            filename: "huge.pdf".into(),
            storage_path: "org/huge.pdf".into(),
            mime_type: "application/pdf".into(),
            size_bytes: MAX_DOCUMENT_BYTES + 1,
            expiry_date: None,
        };
        assert!(validate_document_upload(&too_big).is_err());
    }
}
