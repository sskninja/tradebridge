-- Phase 14: Security, Idempotency Constraints & Tenant-Scoped Performance Indexes

-- 1. Prevent duplicate Purchase Orders for the same buyer & reference
create unique index if not exists idx_trade_orders_unique_po_ref
  on public.trade_orders (buyer_organisation_id, reference_no)
  where order_type = 'PURCHASE_ORDER' and buyer_organisation_id is not null;

-- 2. Prevent duplicate shipment milestone events at the exact same timestamp/type
create unique index if not exists idx_shipment_events_dedup
  on public.shipment_events (shipment_id, event_type, occurred_at);

-- 3. Tenant-scoped composite indexes for high-frequency queries
create index if not exists idx_products_org_created
  on public.products (organisation_id, created_at desc);

create index if not exists idx_documents_org_project
  on public.documents (organisation_id, project_id, created_at desc);

create index if not exists idx_trade_projects_owner_status
  on public.trade_projects (owner_organisation_id, status, created_at desc);

create index if not exists idx_shipments_org_project_status
  on public.shipments (organisation_id, project_id, shipment_status);

create index if not exists idx_tasks_org_status
  on public.tasks (organisation_id, status, due_at);
