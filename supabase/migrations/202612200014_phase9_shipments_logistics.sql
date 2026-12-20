-- Phase 9: Shipments, Items, Immutable Milestones, Costs, Exceptions & Shipment Documents

-- 1. Extend shipments table
alter table public.shipments
  alter column project_id drop not null,
  alter column incoterms drop not null;

alter table public.shipments
  add column if not exists organisation_id uuid references public.organisations(id) on delete cascade,
  add column if not exists purchase_order_id uuid references public.trade_orders(id) on delete set null,
  add column if not exists shipment_reference text,
  add column if not exists shipment_type text not null default 'STANDARD',
  add column if not exists transport_mode text not null default 'SEA'
    check (transport_mode in ('SEA', 'AIR', 'ROAD', 'RAIL', 'MULTIMODAL', 'OTHER')),
  add column if not exists shipment_status text not null default 'DRAFT'
    check (
      shipment_status in (
        'DRAFT', 'BOOKED', 'READY_FOR_DISPATCH', 'DISPATCHED', 'IN_TRANSIT',
        'ARRIVED_AT_DESTINATION', 'CUSTOMS_CLEARANCE', 'OUT_FOR_DELIVERY',
        'DELIVERED', 'EXCEPTION', 'CANCELLED'
      )
    ),
  add column if not exists origin_country char(2),
  add column if not exists origin_location text,
  add column if not exists destination_country char(2),
  add column if not exists destination_location text,
  add column if not exists carrier_name text,
  add column if not exists freight_forwarder_name text,
  add column if not exists tracking_reference text,
  add column if not exists booking_reference text,
  add column if not exists bill_of_lading_number text,
  add column if not exists air_waybill_number text,
  add column if not exists container_reference text,
  add column if not exists estimated_departure_at timestamptz,
  add column if not exists actual_departure_at timestamptz,
  add column if not exists estimated_arrival_at timestamptz,
  add column if not exists actual_arrival_at timestamptz,
  add column if not exists created_by uuid references public.profiles(id),
  add column if not exists created_at timestamptz not null default now(),
  add column if not exists archived_at timestamptz;

create index if not exists idx_shipments_org on public.shipments(organisation_id, updated_at desc);
create index if not exists idx_shipments_po on public.shipments(purchase_order_id);

-- 2. Shipment Items
create table if not exists public.shipment_items (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  shipment_id uuid not null references public.shipments(id) on delete cascade,
  description text not null,
  quantity_shipped numeric(14,2) not null check (quantity_shipped > 0),
  unit text not null default 'PCS',
  package_count integer,
  gross_weight numeric(12,2),
  net_weight numeric(12,2),
  notes text,
  created_at timestamptz not null default now()
);

-- 3. Immutable Shipment Events / Milestones
create table if not exists public.shipment_events (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  shipment_id uuid not null references public.shipments(id) on delete cascade,
  event_type text not null,
  event_status text,
  event_description text not null,
  location text,
  occurred_at timestamptz not null default now(),
  recorded_at timestamptz not null default now(),
  recorded_by uuid references public.profiles(id),
  source text not null default 'USER_REPORTED'
    check (source in ('USER_REPORTED', 'CARRIER_REPORTED', 'SYSTEM_GENERATED')),
  external_reference text
);

-- 4. Shipment Costs
create table if not exists public.shipment_costs (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  shipment_id uuid not null references public.shipments(id) on delete cascade,
  cost_category text not null check (
    cost_category in (
      'FREIGHT', 'INSURANCE', 'HANDLING', 'PORT_CHARGES',
      'CUSTOMS_BROKERAGE', 'INLAND_TRANSPORTATION', 'STORAGE', 'OTHER'
    )
  ),
  amount numeric(14,2) not null check (amount >= 0),
  currency char(3) not null default 'EUR',
  description text,
  recorded_date date not null default current_date,
  is_estimated boolean not null default true,
  document_id uuid references public.documents(id) on delete set null,
  created_at timestamptz not null default now()
);

-- 5. Shipment Exceptions
create table if not exists public.shipment_exceptions (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  shipment_id uuid not null references public.shipments(id) on delete cascade,
  exception_type text not null,
  description text not null,
  severity text not null default 'MEDIUM' check (severity in ('LOW', 'MEDIUM', 'HIGH', 'CRITICAL')),
  resolution_status text not null default 'OPEN'
    check (resolution_status in ('OPEN', 'UNDER_REVIEW', 'ACTION_REQUIRED', 'RESOLVED', 'CLOSED')),
  resolution_notes text,
  reported_by uuid not null references public.profiles(id),
  reported_at timestamptz not null default now(),
  resolved_at timestamptz
);

-- 6. Shipment Documents
create table if not exists public.shipment_documents (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  shipment_id uuid not null references public.shipments(id) on delete cascade,
  document_id uuid not null references public.documents(id) on delete cascade,
  document_type text,
  created_at timestamptz not null default now(),
  unique (shipment_id, document_id)
);

-- Access helper for shipments (owner org OR buyer/supplier of linked PO)
create or replace function public.can_access_shipment(target_shipment_id uuid)
returns boolean
language sql
stable
security definer
set search_path = public
as $$
  select exists (
    select 1
    from public.shipments s
    left join public.trade_orders o on o.id = s.purchase_order_id
    where s.id = target_shipment_id
      and (
        (s.organisation_id is not null and public.is_org_member(s.organisation_id))
        or (o.buyer_organisation_id is not null and public.is_org_member(o.buyer_organisation_id))
        or (o.supplier_organisation_id is not null and public.is_org_member(o.supplier_organisation_id))
      )
  );
$$;

alter table public.shipment_items enable row level security;
alter table public.shipment_events enable row level security;
alter table public.shipment_costs enable row level security;
alter table public.shipment_exceptions enable row level security;
alter table public.shipment_documents enable row level security;

create policy "shipments_select_party" on public.shipments for select to authenticated
  using (public.can_access_shipment(id));
create policy "shipments_write_org" on public.shipments for insert to authenticated
  with check (organisation_id is not null and public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));
create policy "shipments_update_org" on public.shipments for update to authenticated
  using (organisation_id is not null and public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "shipment_items_select" on public.shipment_items for select to authenticated using (public.can_access_shipment(shipment_id));
create policy "shipment_items_write" on public.shipment_items for all to authenticated using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "shipment_events_select" on public.shipment_events for select to authenticated using (public.can_access_shipment(shipment_id));
create policy "shipment_events_insert" on public.shipment_events for insert to authenticated with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "shipment_costs_select" on public.shipment_costs for select to authenticated using (public.can_access_shipment(shipment_id));
create policy "shipment_costs_write" on public.shipment_costs for all to authenticated using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "shipment_exceptions_select" on public.shipment_exceptions for select to authenticated using (public.can_access_shipment(shipment_id));
create policy "shipment_exceptions_write" on public.shipment_exceptions for all to authenticated using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "shipment_docs_select" on public.shipment_documents for select to authenticated using (public.can_access_shipment(shipment_id));
create policy "shipment_docs_write" on public.shipment_documents for all to authenticated using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));
