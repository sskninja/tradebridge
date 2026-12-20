# TradeBridge — Business Rules Guide

**Route:** `/configuration/business-rules`  
**API:** `/v1/organisations/{org_id}/business-rules`

- **Purpose:** Organisation-specific operational policies (e.g., manager approval thresholds, lead-time alerts, document gates, landed-cost targets).
- **Distinction:** Business Rules are internal company preferences—never official legal or customs rules.
- **Testing:** Each rule can be tested against a sample JSON record (`POST .../business-rules/{id}/test`) and toggled enabled/disabled without affecting historical records.
