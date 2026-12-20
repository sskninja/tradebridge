use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

use super::{
    models::{TaskPriority, TaskStatus, TaskView},
    validation::{can_transition_task, is_task_overdue},
};

#[derive(Debug, Deserialize)]
pub struct ListTasksQuery {
    pub status: Option<String>,
    pub assigned_to_me: Option<bool>,
    pub created_by_me: Option<bool>,
    pub overdue_only: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
    pub description: Option<String>,
    pub task_type: Option<String>,
    pub priority: Option<TaskPriority>,
    pub assigned_to: Option<Uuid>,
    pub due_at: Option<DateTime<Utc>>,
    pub related_entity_type: Option<String>,
    pub related_entity_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTaskRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub priority: Option<TaskPriority>,
    pub status: Option<TaskStatus>,
    pub assigned_to: Option<Uuid>,
    pub due_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct TaskWithOverdue {
    #[serde(flatten)]
    pub task: TaskView,
    pub is_overdue: bool,
}

fn enrich_task(task: TaskView) -> TaskWithOverdue {
    let status = TaskStatus::from_db(&task.status).unwrap_or(TaskStatus::Open);
    let overdue = is_task_overdue(status, task.due_at, Utc::now());
    TaskWithOverdue {
        task,
        is_overdue: overdue,
    }
}

pub async fn list_tasks(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Query(q): Query<ListTasksQuery>,
) -> Result<Json<Vec<TaskWithOverdue>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, TaskView>(
        r#"
        select id, organisation_id, project_id, title, description, task_type, priority, status,
               assigned_to, created_by, due_at, related_entity_type, related_entity_id,
               completed_at, created_at, updated_at
        from public.tasks
        where organisation_id = $1
          and archived_at is null
          and ($2::text is null or status = $2)
          and (not $3 or assigned_to = $4)
          and (not $5 or created_by = $4)
        order by created_at desc
        "#,
    )
    .bind(org_id)
    .bind(q.status.as_deref().filter(|s| !s.is_empty()))
    .bind(q.assigned_to_me.unwrap_or(false))
    .bind(user.user_id)
    .bind(q.created_by_me.unwrap_or(false))
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;

    let overdue_only = q.overdue_only.unwrap_or(false);
    let out: Vec<TaskWithOverdue> = rows
        .into_iter()
        .map(enrich_task)
        .filter(|t| !overdue_only || t.is_overdue)
        .collect();
    Ok(Json(out))
}

pub async fn create_task(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<TaskWithOverdue>), AppError> {
    if req.title.trim().is_empty() {
        return Err(AppError::BadRequest("task title is required".into()));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    if let Some(assignee) = req.assigned_to {
        let valid_member: bool = sqlx::query_scalar(
            "select exists(select 1 from public.organisation_members where organisation_id = $1 and user_id = $2 and status = 'ACTIVE')",
        )
        .bind(org_id)
        .bind(assignee)
        .fetch_one(&mut *tx)
        .await?;

        if !valid_member {
            return Err(AppError::BadRequest(
                "assignee must be an active member of this organisation".into(),
            ));
        }
    }

    let task = sqlx::query_as::<_, TaskView>(
        r#"
        insert into public.tasks
          (organisation_id, title, description, task_type, priority, status, assigned_to, created_by, due_at, related_entity_type, related_entity_id)
        values ($1, $2, $3, $4, $5, 'OPEN', $6, $7, $8, $9, $10)
        returning id, organisation_id, project_id, title, description, task_type, priority, status,
                  assigned_to, created_by, due_at, related_entity_type, related_entity_id,
                  completed_at, created_at, updated_at
        "#,
    )
    .bind(org_id)
    .bind(req.title.trim())
    .bind(req.description.as_deref().map(str::trim))
    .bind(req.task_type.as_deref().unwrap_or("GENERAL"))
    .bind(req.priority.unwrap_or(TaskPriority::Normal).as_str())
    .bind(req.assigned_to)
    .bind(user.user_id)
    .bind(req.due_at)
    .bind(req.related_entity_type.as_deref().map(str::trim))
    .bind(req.related_entity_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(enrich_task(task))))
}

pub async fn get_task(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, task_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<TaskWithOverdue>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let task = sqlx::query_as::<_, TaskView>(
        r#"
        select id, organisation_id, project_id, title, description, task_type, priority, status,
               assigned_to, created_by, due_at, related_entity_type, related_entity_id,
               completed_at, created_at, updated_at
        from public.tasks
        where id = $1 and organisation_id = $2 and archived_at is null
        "#,
    )
    .bind(task_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("task not found".into()))?;

    tx.commit().await?;
    Ok(Json(enrich_task(task)))
}

pub async fn update_task(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, task_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateTaskRequest>,
) -> Result<Json<TaskWithOverdue>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    if let Some(assignee) = req.assigned_to {
        let valid_member: bool = sqlx::query_scalar(
            "select exists(select 1 from public.organisation_members where organisation_id = $1 and user_id = $2 and status = 'ACTIVE')",
        )
        .bind(org_id)
        .bind(assignee)
        .fetch_one(&mut *tx)
        .await?;
        if !valid_member {
            return Err(AppError::BadRequest(
                "assignee must be an active member of this organisation".into(),
            ));
        }
    }

    let task = sqlx::query_as::<_, TaskView>(
        r#"
        update public.tasks
        set
          title = coalesce($3, title),
          description = coalesce($4, description),
          priority = coalesce($5, priority),
          status = coalesce($6, status),
          assigned_to = coalesce($7, assigned_to),
          due_at = coalesce($8, due_at),
          updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, organisation_id, project_id, title, description, task_type, priority, status,
                  assigned_to, created_by, due_at, related_entity_type, related_entity_id,
                  completed_at, created_at, updated_at
        "#,
    )
    .bind(task_id)
    .bind(org_id)
    .bind(req.title.as_deref().map(str::trim))
    .bind(req.description.as_deref().map(str::trim))
    .bind(req.priority.map(|p| p.as_str()))
    .bind(req.status.map(|s| s.as_str()))
    .bind(req.assigned_to)
    .bind(req.due_at)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("task not found".into()))?;

    tx.commit().await?;
    Ok(Json(enrich_task(task)))
}

pub async fn transition_task(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, task_id)): Path<(Uuid, Uuid)>,
    target: TaskStatus,
) -> Result<Json<TaskWithOverdue>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let curr_str: Option<String> = sqlx::query_scalar(
        "select status from public.tasks where id = $1 and organisation_id = $2 for update",
    )
    .bind(task_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?;

    let curr = curr_str
        .as_deref()
        .and_then(TaskStatus::from_db)
        .ok_or_else(|| AppError::NotFound("task not found".into()))?;

    if !can_transition_task(curr, target) {
        return Err(AppError::BadRequest(format!(
            "cannot transition task from {} to {}",
            curr.as_str(),
            target.as_str()
        )));
    }

    let task = sqlx::query_as::<_, TaskView>(
        r#"
        update public.tasks
        set status = $3,
            completed_at = case when $3 = 'COMPLETED' then now() when $3 = 'OPEN' then null else completed_at end,
            updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, organisation_id, project_id, title, description, task_type, priority, status,
                  assigned_to, created_by, due_at, related_entity_type, related_entity_id,
                  completed_at, created_at, updated_at
        "#,
    )
    .bind(task_id)
    .bind(org_id)
    .bind(target.as_str())
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(enrich_task(task)))
}
