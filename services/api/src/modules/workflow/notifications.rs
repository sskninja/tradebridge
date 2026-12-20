use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

use super::models::{NotificationPreferencesView, NotificationView};

#[derive(Debug, Deserialize)]
pub struct ListNotificationsQuery {
    pub unread_only: Option<bool>,
    pub notification_type: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct UnreadCountResponse {
    pub unread_count: i64,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePreferencesRequest {
    pub important_in_app: Option<bool>,
    pub routine_in_app: Option<bool>,
    pub email_enabled: Option<bool>,
    pub task_assignments: Option<bool>,
    pub shipment_alerts: Option<bool>,
    pub rfq_quotation_alerts: Option<bool>,
}

pub async fn list_notifications(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<ListNotificationsQuery>,
) -> Result<Json<Vec<NotificationView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let limit = q.limit.unwrap_or(30).clamp(1, 100);
    let offset = q.offset.unwrap_or(0).max(0);
    let unread_only = q.unread_only.unwrap_or(false);

    let rows = sqlx::query_as::<_, NotificationView>(
        r#"
        select id, organisation_id, user_id, notification_type, title, message, severity,
               related_entity_type, related_entity_id, action_url, read_at, created_at
        from public.notifications
        where user_id = $1
          and (not $2 or read_at is null)
          and ($3::text is null or notification_type = $3)
        order by created_at desc
        limit $4 offset $5
        "#,
    )
    .bind(user.user_id)
    .bind(unread_only)
    .bind(q.notification_type.as_deref().filter(|s| !s.is_empty()))
    .bind(limit)
    .bind(offset)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn get_unread_count(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<UnreadCountResponse>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let count: i64 = sqlx::query_scalar(
        "select count(*) from public.notifications where user_id = $1 and read_at is null",
    )
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(UnreadCountResponse {
        unread_count: count,
    }))
}

pub async fn mark_read_state(
    State(state): State<AppState>,
    user: AuthUser,
    Path(notif_id): Path<Uuid>,
    read: bool,
) -> Result<StatusCode, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let res = sqlx::query(
        r#"
        update public.notifications
        set read_at = case when $3 then coalesce(read_at, now()) else null end
        where id = $1 and user_id = $2
        "#,
    )
    .bind(notif_id)
    .bind(user.user_id)
    .bind(read)
    .execute(&mut *tx)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("notification not found".into()));
    }

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn mark_all_read(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<StatusCode, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    sqlx::query(
        "update public.notifications set read_at = now() where user_id = $1 and read_at is null",
    )
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_preferences(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<NotificationPreferencesView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let prefs = sqlx::query_as::<_, NotificationPreferencesView>(
        r#"
        insert into public.notification_preferences (user_id)
        values ($1)
        on conflict (user_id) do update set user_id = excluded.user_id
        returning user_id, important_in_app, routine_in_app, email_enabled,
                  task_assignments, shipment_alerts, rfq_quotation_alerts
        "#,
    )
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(prefs))
}

pub async fn update_preferences(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<UpdatePreferencesRequest>,
) -> Result<Json<NotificationPreferencesView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let prefs = sqlx::query_as::<_, NotificationPreferencesView>(
        r#"
        insert into public.notification_preferences
          (user_id, important_in_app, routine_in_app, email_enabled, task_assignments, shipment_alerts, rfq_quotation_alerts)
        values (
          $1,
          coalesce($2, true),
          coalesce($3, true),
          coalesce($4, false),
          coalesce($5, true),
          coalesce($6, true),
          coalesce($7, true)
        )
        on conflict (user_id) do update set
          important_in_app = coalesce($2, notification_preferences.important_in_app),
          routine_in_app = coalesce($3, notification_preferences.routine_in_app),
          email_enabled = coalesce($4, notification_preferences.email_enabled),
          task_assignments = coalesce($5, notification_preferences.task_assignments),
          shipment_alerts = coalesce($6, notification_preferences.shipment_alerts),
          rfq_quotation_alerts = coalesce($7, notification_preferences.rfq_quotation_alerts),
          updated_at = now()
        returning user_id, important_in_app, routine_in_app, email_enabled,
                  task_assignments, shipment_alerts, rfq_quotation_alerts
        "#,
    )
    .bind(user.user_id)
    .bind(req.important_in_app)
    .bind(req.routine_in_app)
    .bind(req.email_enabled)
    .bind(req.task_assignments)
    .bind(req.shipment_alerts)
    .bind(req.rfq_quotation_alerts)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(prefs))
}
