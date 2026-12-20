use chrono::{DateTime, Utc};

use super::models::TaskStatus;

pub fn can_transition_task(current: TaskStatus, next: TaskStatus) -> bool {
    if current == next {
        return true;
    }
    match (current, next) {
        (TaskStatus::Open | TaskStatus::InProgress | TaskStatus::Blocked, _) => true,
        (TaskStatus::Completed, TaskStatus::Open) => true, // reopen
        (TaskStatus::Cancelled, TaskStatus::Open) => true, // reopen
        _ => false,
    }
}

pub fn is_task_overdue(
    status: TaskStatus,
    due_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> bool {
    if matches!(status, TaskStatus::Completed | TaskStatus::Cancelled) {
        return false;
    }
    due_at.map(|d| d < now).unwrap_or(false)
}

pub fn build_dedupe_key(kind: &str, entity_id: &str, window: &str) -> String {
    format!("{}:{}:{}", kind.trim(), entity_id.trim(), window.trim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn task_transitions_and_reopen_work() {
        assert!(can_transition_task(TaskStatus::Open, TaskStatus::Completed));
        assert!(can_transition_task(TaskStatus::Completed, TaskStatus::Open));
        assert!(!can_transition_task(
            TaskStatus::Completed,
            TaskStatus::Cancelled
        ));
    }

    #[test]
    fn overdue_detection_ignores_completed_and_cancelled() {
        let now = Utc::now();
        let past = Some(now - Duration::hours(2));
        assert!(is_task_overdue(TaskStatus::Open, past, now));
        assert!(!is_task_overdue(TaskStatus::Completed, past, now));
        assert!(!is_task_overdue(TaskStatus::Cancelled, past, now));
    }

    #[test]
    fn dedupe_key_is_deterministic() {
        let k1 = build_dedupe_key("PO_ACK_REMINDER", "123", "2026-12-20");
        let k2 = build_dedupe_key("PO_ACK_REMINDER", "123", "2026-12-20");
        assert_eq!(k1, k2);
    }
}
