-- Phase 14: Security, Idempotency Constraints & Tenant-Scoped Performance Indexes

-- 1. Prevent duplicate Purchase Orders for the same quotation/reference
create unique index if not exists idx_purchase_orders_unique_ref
  on public.purchase_orders (buyer_organisation_id, reference_no);

-- 2. Prevent duplicate shipment milestone events at the exact same timestamp/type
create unique index if not exists idx_shipment_events_dedup
  on public.shipment_events (shipment_id, event_type, event_time)
  where event_time is not null;

-- 3. Tenant-scoped composite indexes for high-frequency queries
create index if not exists idx_products_org_status
  on public.products (organisation_id, created_at desc);

create index if not exists idx_documents_org_project
  on public.documents (organisation_id, project_id, created_at desc);

create index if not exists idx_trade_projects_owner_status
  on public.trade_projects (owner_organisation_id, status, created_at desc);

create index if not exists idx_shipments_org_project_status
  on public.shipments (organisation_id, project_id, status);

create index if not exists idx_tasks_org_status
  on public.tasks (organisation_id, status, due_at);

create index if not exists idx_notifications_user_unread
  on public.notifications (user_id, is_read, created_at desc);
