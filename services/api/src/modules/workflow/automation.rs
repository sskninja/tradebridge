use axum::{extract::State, http::HeaderMap, Json};
use chrono::Utc;
use serde::Serialize;
use uuid::Uuid;

use crate::{db::require_pool, error::AppError, AppState};

use super::validation::build_dedupe_key;

#[derive(Debug, Serialize)]
pub struct SchedulerRunSummary {
    pub reminders_generated: usize,
    pub run_date: String,
}

/// Protected scheduled reminder trigger (authenticated via X-Scheduler-Secret).
/// Runs idempotently using deterministic dedupe keys.
pub async fn run_scheduled_reminders(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<SchedulerRunSummary>, AppError> {
    let expected = std::env::var("SCHEDULER_SECRET").unwrap_or_default();
    let provided = headers
        .get("X-Scheduler-Secret")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if expected.is_empty() || provided != expected {
        return Err(AppError::Unauthorized(
            "invalid or unconfigured scheduler secret".into(),
        ));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = pool.begin().await?;
    let today = Utc::now().date_naive().to_string();
    let mut count = 0_usize;

    // 1. Issued Purchase Orders awaiting supplier acknowledgement
    let unacked_pos: Vec<(Uuid, Uuid, Option<Uuid>, String)> = sqlx::query_as(
        r#"
        select id, buyer_organisation_id, supplier_organisation_id, reference_no
        from public.trade_orders
        where status = 'ISSUED' and buyer_organisation_id is not null
        "#,
    )
    .fetch_all(&mut *tx)
    .await?;

    for (po_id, buyer_org_id, _sup_id, ref_no) in unacked_pos {
        let key = build_dedupe_key("PO_AWAITING_ACK", &po_id.to_string(), &today);
        let inserted = sqlx::query(
            r#"
            insert into public.scheduled_reminder_runs (reminder_key, entity_type, entity_id)
            values ($1, 'PURCHASE_ORDER', $2)
            on conflict (reminder_key) do nothing
            "#,
        )
        .bind(&key)
        .bind(po_id)
        .execute(&mut *tx)
        .await?;

        if inserted.rows_affected() > 0 {
            sqlx::query(
                r#"
                insert into public.notifications
                  (user_id, organisation_id, notification_type, title, message, severity, related_entity_type, related_entity_id, dedupe_key)
                select m.user_id, $1, 'PO_AWAITING_ACKNOWLEDGEMENT',
                       'Purchase Order awaiting acknowledgement',
                       $2, 'ACTION_REQUIRED', 'PURCHASE_ORDER', $3, $4
                from public.organisation_members m
                where m.organisation_id = $1 and m.status = 'ACTIVE'
                on conflict do nothing
                "#,
            )
            .bind(buyer_org_id)
            .bind(format!("Purchase Order {ref_no} is issued and awaiting supplier acknowledgement."))
            .bind(po_id)
            .bind(&key)
            .execute(&mut *tx)
            .await?;
            count += 1;
        }
    }

    // 2. Open high/critical shipment exceptions
    let open_exceptions: Vec<(Uuid, Uuid, Uuid, String)> = sqlx::query_as(
        r#"
        select id, organisation_id, shipment_id, exception_type
        from public.shipment_exceptions
        where resolution_status in ('OPEN', 'ACTION_REQUIRED')
          and severity in ('HIGH', 'CRITICAL')
        "#,
    )
    .fetch_all(&mut *tx)
    .await?;

    for (exc_id, org_id, shipment_id, exc_type) in open_exceptions {
        let key = build_dedupe_key("SHIPMENT_EXCEPTION_OPEN", &exc_id.to_string(), &today);
        let inserted = sqlx::query(
            r#"
            insert into public.scheduled_reminder_runs (reminder_key, entity_type, entity_id)
            values ($1, 'SHIPMENT_EXCEPTION', $2)
            on conflict (reminder_key) do nothing
            "#,
        )
        .bind(&key)
        .bind(exc_id)
        .execute(&mut *tx)
        .await?;

        if inserted.rows_affected() > 0 {
            sqlx::query(
                r#"
                insert into public.notifications
                  (user_id, organisation_id, notification_type, title, message, severity, related_entity_type, related_entity_id, action_url, dedupe_key)
                select m.user_id, $1, 'SHIPMENT_EXCEPTION_REMINDER',
                       'Unresolved high-severity shipment exception',
                       $2, 'CRITICAL', 'SHIPMENT', $3, $4, $5
                from public.organisation_members m
                where m.organisation_id = $1 and m.status = 'ACTIVE'
                on conflict do nothing
                "#,
            )
            .bind(org_id)
            .bind(format!("Exception '{exc_type}' remains unresolved."))
            .bind(shipment_id)
            .bind(format!("/shipments/{shipment_id}"))
            .bind(&key)
            .execute(&mut *tx)
            .await?;
            count += 1;
        }
    }

    tx.commit().await?;
    Ok(Json(SchedulerRunSummary {
        reminders_generated: count,
        run_date: today,
    }))
}
