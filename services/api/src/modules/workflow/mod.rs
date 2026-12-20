pub mod automation;
pub mod feedback;
pub mod models;
pub mod notifications;
pub mod tasks;
pub mod validation;

use axum::{
    extract::{Path, State},
    routing::{get, post},
    Router,
};
use uuid::Uuid;

use crate::{auth::AuthUser, AppState};

use self::models::TaskStatus;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/notifications", get(notifications::list_notifications))
        .route(
            "/v1/notifications/unread-count",
            get(notifications::get_unread_count),
        )
        .route(
            "/v1/notifications/read-all",
            post(notifications::mark_all_read),
        )
        .route(
            "/v1/notifications/{id}/read",
            post(
                |s: State<AppState>, u: AuthUser, p: Path<Uuid>| async move {
                    notifications::mark_read_state(s, u, p, true).await
                },
            ),
        )
        .route(
            "/v1/notifications/{id}/unread",
            post(
                |s: State<AppState>, u: AuthUser, p: Path<Uuid>| async move {
                    notifications::mark_read_state(s, u, p, false).await
                },
            ),
        )
        .route(
            "/v1/notification-preferences",
            get(notifications::get_preferences).patch(notifications::update_preferences),
        )
        .route(
            "/v1/organisations/{org_id}/tasks",
            get(tasks::list_tasks).post(tasks::create_task),
        )
        .route(
            "/v1/organisations/{org_id}/tasks/{task_id}",
            get(tasks::get_task).patch(tasks::update_task),
        )
        .route(
            "/v1/organisations/{org_id}/tasks/{task_id}/complete",
            post(
                |s: State<AppState>, u: AuthUser, p: Path<(Uuid, Uuid)>| async move {
                    tasks::transition_task(s, u, p, TaskStatus::Completed).await
                },
            ),
        )
        .route(
            "/v1/organisations/{org_id}/tasks/{task_id}/reopen",
            post(
                |s: State<AppState>, u: AuthUser, p: Path<(Uuid, Uuid)>| async move {
                    tasks::transition_task(s, u, p, TaskStatus::Open).await
                },
            ),
        )
        .route(
            "/v1/organisations/{org_id}/tasks/{task_id}/cancel",
            post(
                |s: State<AppState>, u: AuthUser, p: Path<(Uuid, Uuid)>| async move {
                    tasks::transition_task(s, u, p, TaskStatus::Cancelled).await
                },
            ),
        )
        .route(
            "/v1/internal/scheduler/run",
            post(automation::run_scheduled_reminders),
        )
        .route(
            "/v1/organisations/{org_id}/feedback",
            get(feedback::list_feedback).post(feedback::submit_feedback),
        )
}
