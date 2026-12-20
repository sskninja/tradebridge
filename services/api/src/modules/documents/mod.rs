pub mod handlers;
pub mod models;
pub mod ocr;
pub mod validation;

use axum::{
    routing::{get, post},
    Router,
};

use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/organisations/{org_id}/documents",
            get(handlers::list_documents).post(handlers::create_document),
        )
        .route(
            "/v1/organisations/{org_id}/documents/{doc_id}",
            get(handlers::get_document)
                .patch(handlers::update_document)
                .delete(handlers::archive_document),
        )
        .route(
            "/v1/organisations/{org_id}/documents/{doc_id}/versions",
            get(handlers::list_versions).post(handlers::add_version),
        )
        .route(
            "/v1/organisations/{org_id}/documents/{doc_id}/download",
            get(handlers::get_download_info),
        )
        .route(
            "/v1/organisations/{org_id}/documents/{doc_id}/extract",
            post(handlers::run_extraction),
        )
        .route(
            "/v1/organisations/{org_id}/documents/{doc_id}/extraction",
            get(handlers::get_extraction),
        )
        .route(
            "/v1/organisations/{org_id}/documents/{doc_id}/extraction/review",
            post(handlers::review_extraction),
        )
}

#[cfg(test)]
mod tests {
    use super::validation::*;

    #[test]
    fn rejects_executables_path_traversal_and_cross_org_paths() {
        assert!(validate_file_metadata(
            "malware.exe",
            "org1/malware.exe",
            "application/x-msdownload",
            100,
            "org1/"
        )
        .is_err());

        assert!(validate_file_metadata(
            "../secret.pdf",
            "org1/secret.pdf",
            "application/pdf",
            100,
            "org1/"
        )
        .is_err());

        assert!(validate_file_metadata(
            "invoice.pdf",
            "org2/invoice.pdf",
            "application/pdf",
            100,
            "org1/"
        )
        .is_err());

        assert!(validate_file_metadata(
            "invoice.pdf",
            "org1/invoice.pdf",
            "application/pdf",
            1024,
            "org1/"
        )
        .is_ok());
    }
}
