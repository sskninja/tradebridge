use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, patch, post},
    Json, Router,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProjectStatus {
    Draft,
    Preparation,
    AwaitingInformation,
    Documentation,
    ReadyForReview,
    InProgress,
    Completed,
    Cancelled,
}

impl ProjectStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Preparation => "PREPARATION",
            Self::AwaitingInformation => "AWAITING_INFORMATION",
            Self::Documentation => "DOCUMENTATION",
            Self::ReadyForReview => "READY_FOR_REVIEW",
            Self::InProgress => "IN_PROGRESS",
            Self::Completed => "COMPLETED",
            Self::Cancelled => "CANCELLED",
        }
    }

    pub fn can_transition_to(self, next: Self) -> bool {
        if self == next {
            return true;
        }
        match self {
            Self::Completed | Self::Cancelled => false,
            _ => true,
        }
    }
}

#[derive(Debug, Serialize, FromRow)]
pub struct TradeProject {
    pub id: Uuid,
    pub owner_organisation_id: Uuid,
    pub title: String,
    pub trade_direction: String,
    pub destination_country: String,
    pub status: String,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProjectRequest {
    pub title: String,
    pub trade_direction: String,
    pub destination_country: String,
}

#[derive(Debug, Deserialize)]
pub struct InviteParticipantRequest {
    pub organisation_id: Uuid,
    pub role: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProjectStatusRequest {
    pub status: ProjectStatus,
}

async fn list_projects(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<Vec<TradeProject>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, TradeProject>(
        r#"
        select p.id, p.owner_organisation_id, p.title, p.trade_direction, p.destination_country, p.status, p.created_by, p.created_at
        from public.trade_projects p
        where p.owner_organisation_id = $1
           or exists (
             select 1 from public.trade_participants tp
             where tp.project_id = p.id and tp.organisation_id = $1 and tp.invitation_status = 'ACCEPTED'
           )
        order by p.created_at desc
        "#,
    )
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

async fn create_project(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<CreateProjectRequest>,
) -> Result<(StatusCode, Json<TradeProject>), AppError> {
    if req.title.trim().is_empty() {
        return Err(AppError::BadRequest("project title is required".into()));
    }
    if req.trade_direction != "IN_TO_EU" && req.trade_direction != "EU_TO_IN" {
        return Err(AppError::BadRequest(
            "trade_direction must be IN_TO_EU or EU_TO_IN".into(),
        ));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let project = sqlx::query_as::<_, TradeProject>(
        r#"
        insert into public.trade_projects (owner_organisation_id, title, trade_direction, destination_country, status, created_by)
        values ($1, $2, $3, $4, 'DRAFT', $5)
        returning id, owner_organisation_id, title, trade_direction, destination_country, status, created_by, created_at
        "#,
    )
    .bind(org_id)
    .bind(req.title.trim())
    .bind(&req.trade_direction)
    .bind(req.destination_country.trim().to_ascii_uppercase())
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(project)))
}

async fn invite_participant(
    State(state): State<AppState>,
    user: AuthUser,
    Path((_org_id, project_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<InviteParticipantRequest>,
) -> Result<StatusCode, AppError> {
    if req.role != "EXPORTER" && req.role != "IMPORTER" {
        return Err(AppError::BadRequest(
            "participant role must be EXPORTER or IMPORTER".into(),
        ));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    sqlx::query(
        r#"
        insert into public.trade_participants (project_id, organisation_id, role, invitation_status)
        values ($1, $2, $3, 'PENDING')
        on conflict (project_id, organisation_id) do nothing
        "#,
    )
    .bind(project_id)
    .bind(req.organisation_id)
    .bind(&req.role)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(StatusCode::CREATED)
}

async fn update_project_status(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, project_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateProjectStatusRequest>,
) -> Result<Json<TradeProject>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let updated = sqlx::query_as::<_, TradeProject>(
        r#"
        update public.trade_projects
        set status = $3, updated_at = now()
        where id = $1 and owner_organisation_id = $2
        returning id, owner_organisation_id, title, trade_direction, destination_country, status, created_by, created_at
        "#,
    )
    .bind(project_id)
    .bind(org_id)
    .bind(req.status.as_str())
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("project not found".into()))?;

    tx.commit().await?;
    Ok(Json(updated))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/organisations/{org_id}/projects",
            get(list_projects).post(create_project),
        )
        .route(
            "/api/v1/organisations/{org_id}/projects/{project_id}/participants",
            post(invite_participant),
        )
        .route(
            "/api/v1/organisations/{org_id}/projects/{project_id}/status",
            patch(update_project_status),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_project_statuses_cannot_transition() {
        assert!(!ProjectStatus::Completed.can_transition_to(ProjectStatus::InProgress));
        assert!(!ProjectStatus::Cancelled.can_transition_to(ProjectStatus::Draft));
        assert!(ProjectStatus::Draft.can_transition_to(ProjectStatus::Preparation));
    }
}
