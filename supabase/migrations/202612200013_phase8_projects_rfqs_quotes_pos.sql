-- Phase 8: Trade Projects, Project Products, RFQs, Quotations, Quote Comparison & Purchase Orders

-- 1. Extend trade_projects
alter table public.trade_projects
  drop constraint if exists trade_projects_status_check;

alter table public.trade_projects
  alter column destination_country drop not null;

alter table public.trade_projects
  add column if not exists project_reference text,
  add column if not exists project_type text not null default 'SOURCING'
    check (project_type in ('EXPORT', 'IMPORT', 'SOURCING', 'OTHER')),
  add column if not exists description text,
  add column if not exists source_country char(2),
  add column if not exists currency char(3) not null default 'EUR',
  add column if not exists target_delivery_date date,
  add column if not exists archived_at timestamptz,
  add constraint trade_projects_status_check check (
    status in (
      'DRAFT', 'OPEN', 'QUOTATIONS_RECEIVED', 'UNDER_REVIEW', 'AWARDED',
      'ORDER_CREATED', 'IN_PROGRESS', 'COMPLETED', 'CANCELLED',
      'PREPARATION', 'AWAITING_INFORMATION', 'DOCUMENTATION', 'READY_FOR_REVIEW'
    )
  );

create unique index if not exists idx_trade_projects_org_ref
  on public.trade_projects (owner_organisation_id, project_reference)
  where project_reference is not null;

-- 2. Project Products & Requirements
create table if not exists public.trade_project_products (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  project_id uuid not null references public.trade_projects(id) on delete cascade,
  product_id uuid references public.products(id) on delete set null,
  description text not null,
  quantity numeric(14,2) not null check (quantity > 0),
  unit text not null default 'PCS',
  target_unit_price numeric(14,2),
  currency char(3) not null default 'EUR',
  material_requirements text,
  specifications text,
  packaging_requirements text,
  origin_requirement char(2),
  required_delivery_date date,
  buyer_notes text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

alter table public.trade_project_products enable row level security;

create policy "project_products_select"
  on public.trade_project_products for select to authenticated
  using (public.can_access_project(project_id));

create policy "project_products_write_owner"
  on public.trade_project_products for all to authenticated
  using (
    exists (
      select 1 from public.trade_projects p
      where p.id = project_id and public.has_org_role(p.owner_organisation_id, array['OWNER', 'ADMIN', 'MEMBER'])
    )
  )
  with check (
    exists (
      select 1 from public.trade_projects p
      where p.id = project_id and public.has_org_role(p.owner_organisation_id, array['OWNER', 'ADMIN', 'MEMBER'])
    )
  );

-- 3. RFQs
create table if not exists public.rfqs (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references public.trade_projects(id) on delete cascade,
  buyer_organisation_id uuid not null references public.organisations(id) on delete cascade,
  supplier_organisation_id uuid not null references public.organisations(id) on delete cascade,
  rfq_reference text not null,
  issue_date date,
  response_deadline date,
  currency char(3) not null default 'EUR',
  delivery_destination text,
  incoterms_version text default 'Incoterms 2020',
  incoterm text,
  payment_terms text,
  required_documents jsonb not null default '[]'::jsonb,
  additional_instructions text,
  status text not null default 'DRAFT'
    check (status in ('DRAFT', 'SENT', 'VIEWED', 'RESPONDED', 'EXPIRED', 'CANCELLED')),
  created_by uuid not null references public.profiles(id),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (buyer_organisation_id, rfq_reference)
);

alter table public.rfqs enable row level security;

create policy "rfqs_select_buyer_or_supplier"
  on public.rfqs for select to authenticated
  using (
    public.is_org_member(buyer_organisation_id)
    or (status <> 'DRAFT' and public.is_org_member(supplier_organisation_id))
  );

create policy "rfqs_write_buyer"
  on public.rfqs for all to authenticated
  using (public.has_org_role(buyer_organisation_id, array['OWNER', 'ADMIN', 'MEMBER']))
  with check (public.has_org_role(buyer_organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

-- 4. Quotations & Quotation Lines (strictly isolated between buyer and submitting supplier)
create table if not exists public.quotations (
  id uuid primary key default gen_random_uuid(),
  rfq_id uuid not null references public.rfqs(id) on delete cascade,
  project_id uuid not null references public.trade_projects(id) on delete cascade,
  buyer_organisation_id uuid not null references public.organisations(id) on delete cascade,
  supplier_organisation_id uuid not null references public.organisations(id) on delete cascade,
  quotation_reference text not null,
  version_number integer not null default 1,
  quotation_date date not null default current_date,
  valid_until date,
  currency char(3) not null default 'EUR',
  payment_terms text,
  incoterm text,
  lead_time_days integer,
  moq integer,
  shipping_estimate numeric(14,2),
  total_amount numeric(14,2) not null default 0,
  additional_notes text,
  status text not null default 'DRAFT'
    check (status in ('DRAFT', 'SUBMITTED', 'UNDER_REVIEW', 'ACCEPTED', 'REJECTED', 'WITHDRAWN', 'EXPIRED')),
  created_by uuid not null references public.profiles(id),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create table if not exists public.quotation_lines (
  id uuid primary key default gen_random_uuid(),
  quotation_id uuid not null references public.quotations(id) on delete cascade,
  project_product_id uuid references public.trade_project_products(id) on delete set null,
  description text not null,
  quantity numeric(14,2) not null check (quantity > 0),
  unit_price numeric(14,2) not null check (unit_price >= 0),
  total_line_value numeric(14,2) not null check (total_line_value >= 0),
  currency char(3) not null default 'EUR',
  estimated_production_days integer,
  supplier_notes text
);

alter table public.quotations enable row level security;
alter table public.quotation_lines enable row level security;

create policy "quotations_select_buyer_or_own_supplier"
  on public.quotations for select to authenticated
  using (
    public.is_org_member(supplier_organisation_id)
    or (status <> 'DRAFT' and public.is_org_member(buyer_organisation_id))
  );

create policy "quotations_insert_supplier"
  on public.quotations for insert to authenticated
  with check (public.has_org_role(supplier_organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "quotations_update_supplier_or_buyer_review"
  on public.quotations for update to authenticated
  using (
    public.has_org_role(supplier_organisation_id, array['OWNER', 'ADMIN', 'MEMBER'])
    or public.has_org_role(buyer_organisation_id, array['OWNER', 'ADMIN', 'MEMBER'])
  );

create policy "quotation_lines_select"
  on public.quotation_lines for select to authenticated
  using (
    exists (
      select 1 from public.quotations q
      where q.id = quotation_id
        and (public.is_org_member(q.supplier_organisation_id) or (q.status <> 'DRAFT' and public.is_org_member(q.buyer_organisation_id)))
    )
  );

create policy "quotation_lines_insert_supplier"
  on public.quotation_lines for insert to authenticated
  with check (
    exists (
      select 1 from public.quotations q
      where q.id = quotation_id and public.has_org_role(q.supplier_organisation_id, array['OWNER', 'ADMIN', 'MEMBER'])
    )
  );

-- 5. Extend trade_orders for Purchase Orders
alter table public.trade_orders
  add column if not exists buyer_organisation_id uuid references public.organisations(id),
  add column if not exists supplier_organisation_id uuid references public.organisations(id),
  add column if not exists quotation_id uuid references public.quotations(id),
  add column if not exists incoterm text,
  add column if not exists delivery_destination text,
  add column if not exists payment_terms text,
  add column if not exists promised_delivery_date date,
  add column if not exists snapshot_json jsonb not null default '{}'::jsonb,
  add column if not exists issued_at timestamptz,
  add column if not exists acknowledged_at timestamptz,
  add column if not exists updated_at timestamptz not null default now();

create policy "orders_insert_buyer"
  on public.trade_orders for insert to authenticated
  with check (
    buyer_organisation_id is not null
    and public.has_org_role(buyer_organisation_id, array['OWNER', 'ADMIN', 'MEMBER'])
  );

create policy "orders_update_buyer_or_ack_supplier"
  on public.trade_orders for update to authenticated
  using (
    (buyer_organisation_id is not null and public.has_org_role(buyer_organisation_id, array['OWNER', 'ADMIN', 'MEMBER']))
    or (supplier_organisation_id is not null and public.has_org_role(supplier_organisation_id, array['OWNER', 'ADMIN', 'MEMBER']))
  );
