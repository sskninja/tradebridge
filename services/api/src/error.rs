use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    #[error("forbidden: {0}")]
    Forbidden(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("bad request: {0}")]
    BadRequest(String),
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("internal error: {0}")]
    Internal(String),
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, msg.clone()),
            AppError::Forbidden(msg) => (StatusCode::FORBIDDEN, msg.clone()),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.clone()),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            AppError::Database(err) => {
                tracing::error!(error = %err, "database error");
                if let sqlx::Error::Database(db_err) = err {
                    match db_err.code().as_deref() {
                        Some("23505") => (
                            StatusCode::CONFLICT,
                            "A record with this identifier already exists.".to_string(),
                        ),
                        Some("23503") => (
                            StatusCode::BAD_REQUEST,
                            "Referenced record does not exist.".to_string(),
                        ),
                        Some("23514") | Some("22P02") => (
                            StatusCode::BAD_REQUEST,
                            "Invalid input value or format.".to_string(),
                        ),
                        Some("42501") => (
                            StatusCode::FORBIDDEN,
                            "You do not have permission to perform this action.".to_string(),
                        ),
                        _ => (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "Database operation failed. Please try again.".to_string(),
                        ),
                    }
                } else {
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "Database operation failed. Please try again.".to_string(),
                    )
                }
            }
            AppError::Internal(msg) => {
                tracing::error!(error = %msg, "internal error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Unexpected server error. Please try again.".to_string(),
                )
            }
        };

        (status, Json(ErrorBody { error: message })).into_response()
    }
}
