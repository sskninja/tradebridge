use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use serde::Serialize;

use crate::{auth::AuthUser, AppState};

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
    version: &'static str,
}

#[derive(Serialize)]
struct ReadinessResponse {
    status: &'static str,
    database: &'static str,
}

#[derive(Serialize)]
struct MeResponse {
    user_id: uuid::Uuid,
    email: Option<String>,
    role: Option<String>,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "tradebridge-api",
        version: env!("CARGO_PKG_VERSION"),
    })
}

async fn readiness(State(state): State<AppState>) -> (StatusCode, Json<ReadinessResponse>) {
    let Some(pool) = &state.db else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ReadinessResponse {
                status: "unavailable",
                database: "not_configured",
            }),
        );
    };

    match sqlx::query_scalar::<_, i32>("select 1")
        .fetch_one(pool)
        .await
    {
        Ok(_) => (
            StatusCode::OK,
            Json(ReadinessResponse {
                status: "ready",
                database: "ok",
            }),
        ),
        Err(err) => {
            tracing::error!(error = %err, "readiness database check failed");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(ReadinessResponse {
                    status: "unavailable",
                    database: "error",
                }),
            )
        }
    }
}

async fn me(user: AuthUser) -> Json<MeResponse> {
    Json(MeResponse {
        user_id: user.user_id,
        email: user.email,
        role: user.role,
    })
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/health/live", get(health))
        .route("/health/ready", get(readiness))
        .route("/api/v1/me", get(me))
        .merge(crate::modules::organisations::router())
        .merge(crate::modules::products::router())
        .merge(crate::modules::tariffs::router())
        .merge(crate::modules::trade_intelligence::router())
        .merge(crate::modules::origin::router())
        .merge(crate::modules::compliance::router())
        .merge(crate::modules::documents::router())
        .merge(crate::modules::projects::router())
        .merge(crate::modules::shipments::router())
        .merge(crate::modules::workflow::router())
        .merge(crate::modules::analytics::router())
        .merge(crate::modules::data_governance::router())
        .merge(crate::modules::configuration::router())
}
