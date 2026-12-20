# TradeBridge — Beta Validation Metrics & Success Criteria

> [!IMPORTANT]
> Record **actual** customer activity only. Never count internal test accounts or demonstration records toward beta validation targets.

## Target Validation Metrics (Initial Cohort)

| Metric | Initial Target | Actual (Current) |
| --- | --- | --- |
| Customer discovery interviews | 15 | 0 (Outreach not yet started) |
| Beta organisations onboarded | 8–15 | 0 |
| Active supplier–buyer pairs | 2–3 | 0 |
| Products onboarded | 20+ | 0 |
| Real RFQs created | 5+ | 0 |
| Quotations submitted | 10+ | 0 |
| Complete trading workflows (Project → Delivery) | 2+ | 0 |
| Weekly active organisations | 5+ | 0 |

## Tracked Funnel (via existing PostgreSQL tables + `/reports`)
- **Activation:** Users registered → Organisations created → Products created → Projects created → RFQs issued → Quotations submitted.
- **Workflow Completion:** Project → RFQ → Quotation → Acceptance → PO → Shipment → Delivery.
