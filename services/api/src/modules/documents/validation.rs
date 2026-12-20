use crate::error::AppError;

pub const DEFAULT_MAX_DOCUMENT_BYTES: i64 = 25 * 1024 * 1024;

pub const ALLOWED_EXTENSIONS: &[&str] = &[
    "pdf", "png", "jpg", "jpeg", "webp", "gif", "avif", "bmp", "tif", "tiff", "heic", "heif",
    "mp4", "mov", "webm", "mkv", "avi", "m4v", "ogv", "3gp", "csv", "xlsx",
];

pub const ALLOWED_MIME_TYPES: &[&str] = &[
    "application/pdf",
    "image/png",
    "image/jpeg",
    "image/webp",
    "image/gif",
    "image/avif",
    "image/bmp",
    "image/tiff",
    "image/heic",
    "image/heif",
    "video/mp4",
    "video/quicktime",
    "video/webm",
    "video/x-matroska",
    "video/x-msvideo",
    "video/x-m4v",
    "video/ogg",
    "video/3gpp",
    "text/csv",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
];

pub const OCR_SUPPORTED_MIME_TYPES: &[&str] = &["application/pdf", "image/png", "image/jpeg"];

pub fn max_document_bytes() -> i64 {
    std::env::var("MAX_DOCUMENT_BYTES")
        .ok()
        .and_then(|v| v.parse::<i64>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(DEFAULT_MAX_DOCUMENT_BYTES)
}

pub fn validate_file_metadata(
    filename: &str,
    storage_path: &str,
    mime_type: &str,
    size_bytes: i64,
    org_id_prefix: &str,
) -> Result<(), AppError> {
    let trimmed = filename.trim();
    if trimmed.is_empty() || storage_path.trim().is_empty() {
        return Err(AppError::BadRequest(
            "filename and storage_path are required".into(),
        ));
    }

    if trimmed.contains("..") || trimmed.contains('/') || trimmed.contains('\\') {
        return Err(AppError::BadRequest("unsafe filename".into()));
    }

    if !storage_path.starts_with(org_id_prefix) || storage_path.contains("..") {
        return Err(AppError::Forbidden(
            "storage_path must be scoped to the organisation".into(),
        ));
    }

    let ext = trimmed
        .rsplit('.')
        .next()
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    if !ALLOWED_EXTENSIONS.contains(&ext.as_str()) {
        return Err(AppError::BadRequest(
            "unsupported file extension; allowed: pdf, png, jpg, jpeg, csv, xlsx".into(),
        ));
    }

    if !ALLOWED_MIME_TYPES.contains(&mime_type) {
        return Err(AppError::BadRequest(
            "unsupported document MIME type".into(),
        ));
    }

    let max_bytes = max_document_bytes();
    if size_bytes <= 0 || size_bytes > max_bytes {
        return Err(AppError::BadRequest(format!(
            "document size must be between 1 byte and {max_bytes} bytes"
        )));
    }

    Ok(())
}

pub fn is_ocr_supported_mime(mime_type: &str) -> bool {
    OCR_SUPPORTED_MIME_TYPES.contains(&mime_type)
}
