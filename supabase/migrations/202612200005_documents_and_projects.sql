-- Phase 6 & 7: Private Documents, Versioning, Trade Projects, Orders, Shipments, Tasks & Audit

create table if not exists public.trade_projects (
  id uuid primary key default gen_random_uuid(),
  owner_organisation_id uuid not null references public.organisations(id) on delete cascade,
  title text not null,
  trade_direction text not null check (trade_direction in ('IN_TO_EU', 'EU_TO_IN')),
  destination_country char(2) not null,
  status text not null check (
    status in (
      'DRAFT',
      'PREPARATION',
      'AWAITING_INFORMATION',
      'DOCUMENTATION',
      'READY_FOR_REVIEW',
      'IN_PROGRESS',
      'COMPLETED',
      'CANCELLED'
    )
  ) default 'DRAFT',
  created_by uuid not null references public.profiles(id),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create table if not exists public.trade_participants (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references public.trade_projects(id) on delete cascade,
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  role text not null check (role in ('EXPORTER', 'IMPORTER')),
  invitation_status text not null check (invitation_status in ('PENDING', 'ACCEPTED', 'DECLINED')) default 'PENDING',
  invited_at timestamptz not null default now(),
  accepted_at timestamptz,
  unique (project_id, organisation_id)
);

create table if not exists public.documents (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  project_id uuid references public.trade_projects(id) on delete set null,
  category text not null check (
    category in (
      'COMMERCIAL_INVOICE',
      'PACKING_LIST',
      'PURCHASE_ORDER',
      'SUPPLIER_DECLARATION',
      'CERTIFICATE',
      'TEST_REPORT',
      'SHIPPING_DOCUMENT'
    )
  ),
  filename text not null,
  storage_path text not null,
  mime_type text not null,
  size_bytes bigint not null check (size_bytes > 0 and size_bytes <= 26214400),
  expiry_date date,
  verification_status text not null check (verification_status in ('UNVERIFIED', 'VERIFIED', 'REJECTED')) default 'UNVERIFIED',
  uploaded_by uuid not null references public.profiles(id),
  created_at timestamptz not null default now()
);

create table if not exists public.document_versions (
  id uuid primary key default gen_random_uuid(),
  document_id uuid not null references public.documents(id) on delete cascade,
  version_number integer not null check (version_number >= 1),
  storage_path text not null,
  ocr_text text,
  ocr_review_status text not null check (ocr_review_status in ('NOT_RUN', 'PENDING_REVIEW', 'VERIFIED', 'REJECTED')) default 'NOT_RUN',
  created_by uuid not null references public.profiles(id),
  created_at timestamptz not null default now(),
  unique (document_id, version_number)
);

create table if not exists public.trade_orders (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references public.trade_projects(id) on delete cascade,
  order_type text not null check (order_type in ('QUOTATION', 'PURCHASE_ORDER')),
  reference_no text not null,
  currency char(3) not null,
  total_amount numeric(14,2) not null check (total_amount >= 0),
  status text not null default 'DRAFT',
  created_by uuid not null references public.profiles(id),
  created_at timestamptz not null default now()
);

create table if not exists public.shipments (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references public.trade_projects(id) on delete cascade,
  incoterms text not null,
  etd date,
  eta date,
  milestone_status text not null default 'PLANNED',
  updated_at timestamptz not null default now()
);

create table if not exists public.tasks (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references public.trade_projects(id) on delete cascade,
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  title text not null,
  assigned_to uuid references public.profiles(id),
  due_date date,
  status text not null check (status in ('OPEN', 'IN_PROGRESS', 'DONE')) default 'OPEN',
  created_at timestamptz not null default now()
);

create table if not exists public.notifications (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references public.profiles(id) on delete cascade,
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  title text not null,
  read_at timestamptz,
  created_at timestamptz not null default now()
);

create table if not exists public.audit_events (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  actor_user_id uuid not null references public.profiles(id),
  entity_type text not null,
  entity_id uuid not null,
  action text not null,
  metadata_json jsonb not null default '{}'::jsonb,
  created_at timestamptz not null default now()
);

create or replace function public.can_access_project(target_project_id uuid)
returns boolean
language sql
stable
security definer
set search_path = public
as $$
  select exists (
    select 1
    from public.trade_projects p
    where p.id = target_project_id
      and (
        public.is_org_member(p.owner_organisation_id)
        or exists (
          select 1
          from public.trade_participants tp
          where tp.project_id = p.id
            and tp.invitation_status = 'ACCEPTED'
            and public.is_org_member(tp.organisation_id)
        )
      )
  );
$$;

alter table public.trade_projects enable row level security;
alter table public.trade_participants enable row level security;
alter table public.documents enable row level security;
alter table public.document_versions enable row level security;
alter table public.trade_orders enable row level security;
alter table public.shipments enable row level security;
alter table public.tasks enable row level security;
alter table public.notifications enable row level security;
alter table public.audit_events enable row level security;

create policy "projects_select_participant" on public.trade_projects for select to authenticated using (public.can_access_project(id));
create policy "projects_insert_owner_org" on public.trade_projects for insert to authenticated with check (public.has_org_role(owner_organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));
create policy "projects_update_owner_org" on public.trade_projects for update to authenticated using (public.has_org_role(owner_organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "participants_select" on public.trade_participants for select to authenticated using (public.can_access_project(project_id) or public.is_org_member(organisation_id));
create policy "participants_insert" on public.trade_participants for insert to authenticated with check (
  exists (select 1 from public.trade_projects p where p.id = project_id and public.has_org_role(p.owner_organisation_id, array['OWNER', 'ADMIN', 'MEMBER']))
);
create policy "participants_update_invitee" on public.trade_participants for update to authenticated using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN']));

create policy "documents_select_org_or_project" on public.documents for select to authenticated using (
  public.is_org_member(organisation_id) or (project_id is not null and public.can_access_project(project_id))
);
create policy "documents_insert_org" on public.documents for insert to authenticated with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "doc_versions_select" on public.document_versions for select to authenticated using (
  exists (select 1 from public.documents d where d.id = document_id and (public.is_org_member(d.organisation_id) or (d.project_id is not null and public.can_access_project(d.project_id))))
);

create policy "orders_select_project" on public.trade_orders for select to authenticated using (public.can_access_project(project_id));
create policy "shipments_select_project" on public.shipments for select to authenticated using (public.can_access_project(project_id));
create policy "tasks_select_org_or_project" on public.tasks for select to authenticated using (public.is_org_member(organisation_id) or public.can_access_project(project_id));
create policy "notifications_select_own" on public.notifications for select to authenticated using (user_id = auth.uid());
create policy "audit_events_select_org" on public.audit_events for select to authenticated using (public.is_org_member(organisation_id));
