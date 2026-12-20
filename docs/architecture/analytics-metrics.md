# Analytics Metrics & Export Definitions

## Metric Definitions (Source of Truth: PostgreSQL Live Tables)
- **Active Trade Projects:** `trade_projects` where `owner_organisation_id = org_id`, `archived_at IS NULL`, `status NOT IN ('COMPLETED', 'CANCELLED')`.
- **Open RFQs:** `rfqs` where `buyer_organisation_id = org_id` and `status IN ('SENT', 'VIEWED')`.
- **PO Totals by Currency:** `trade_orders` where `status <> 'CANCELLED'`, grouped strictly by `currency` (never summed across currencies).
- **Supplier Analytics:** Aggregated strictly from `rfqs`, `quotations` (excluding `DRAFT`), and `trade_orders` owned by the requesting buyer organisation, preserving supplier confidentiality.
- **CSV Export Security:** All exported cells are sanitized via `sanitize_csv_cell` (prefixing leading `=`, `+`, `-`, `@`, `\t` with `'`) to prevent spreadsheet formula injection.
