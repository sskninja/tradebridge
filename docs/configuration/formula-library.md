# TradeBridge — Formula Library Guide

**Route:** `/configuration/formulas`  
**API:** `/v1/organisations/{org_id}/formulas`

- **Purpose:** Allows authorised organisation users to define, test, review, and publish organisation-specific calculation formulas (Landed Cost, Freight Allocation, Insurance Allocation, Buyer Margin, Organisation Pricing).
- **Safety:** Evaluated by a deterministic, allow-listed recursive-descent Rust parser (`services/api/src/modules/configuration/evaluator.rs`). No `eval`, JavaScript, or SQL execution. Rejects unknown variables, unsupported functions, division by zero, and mismatched parentheses.
- **Versioning:** Published formulas are never overwritten in place; new edits create a new `version_number` in `DRAFT` status, require `OWNER`/`ADMIN` to publish, and log every transition in `configuration_change_history`.
