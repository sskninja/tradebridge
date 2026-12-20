use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

#[derive(Debug, Serialize, FromRow)]
pub struct BetaFeedbackRow {
    pub id: Uuid,
    pub organisation_id: Uuid,
    pub user_id: Uuid,
    pub module_name: String,
    pub category: String,
    pub severity: String,
    pub description: String,
    pub reproduction_steps: Option<String>,
    pub resolution_status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct SubmitFeedbackRequest {
    pub module_name: String,
    pub category: String,
    pub severity: Option<String>,
    pub description: String,
    pub reproduction_steps: Option<String>,
}

pub fn validate_feedback_input(req: &SubmitFeedbackRequest) -> Result<(), AppError> {
    if req.module_name.trim().is_empty() || req.description.trim().is_empty() {
        return Err(AppError::BadRequest(
            "module_name and description are required".into(),
        ));
    }
    if req.description.len() > 4000 {
        return Err(AppError::BadRequest(
            "description must be <= 4000 characters".into(),
        ));
    }
    let valid_cat = matches!(
        req.category.as_str(),
        "CRITICAL_BLOCKER"
            | "INCORRECT_TRADE_INFO"
            | "WORKFLOW_CONFUSION"
            | "MISSING_FEATURE"
            | "PERFORMANCE_ISSUE"
            | "GENERAL_SUGGESTION"
    );
    if !valid_cat {
        return Err(AppError::BadRequest("invalid feedback category".into()));
    }
    Ok(())
}

pub async fn list_feedback(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<Vec<BetaFeedbackRow>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, BetaFeedbackRow>(
        r#"
        select id, organisation_id, user_id, module_name, category, severity,
               description, reproduction_steps, resolution_status, created_at
        from public.beta_feedback
        where organisation_id = $1
        order by created_at desc
        limit 50
        "#,
    )
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn submit_feedback(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<SubmitFeedbackRequest>,
) -> Result<(StatusCode, Json<BetaFeedbackRow>), AppError> {
    validate_feedback_input(&req)?;

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let severity = req.severity.as_deref().unwrap_or("MEDIUM");
    let row = sqlx::query_as::<_, BetaFeedbackRow>(
        r#"
        insert into public.beta_feedback (
          organisation_id, user_id, module_name, category, severity, description, reproduction_steps
        )
        values ($1, $2, $3, $4, $5, $6, $7)
        returning id, organisation_id, user_id, module_name, category, severity,
                  description, reproduction_steps, resolution_status, created_at
        "#,
    )
    .bind(org_id)
    .bind(user.user_id)
    .bind(req.module_name.trim())
    .bind(req.category.trim())
    .bind(severity)
    .bind(req.description.trim())
    .bind(req.reproduction_steps.as_deref())
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}
