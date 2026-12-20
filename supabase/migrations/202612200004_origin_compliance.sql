-- Phase 5: Suppliers, Rules of Origin & Textile Compliance

create table if not exists public.suppliers (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  name text not null,
  country_code char(2) not null,
  tax_or_iec_id text,
  created_at timestamptz not null default now()
);

create table if not exists public.supplier_declarations (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  supplier_id uuid not null references public.suppliers(id) on delete cascade,
  material_description text not null,
  origin_country char(2) not null,
  valid_from date not null,
  valid_to date,
  verified boolean not null default false,
  created_at timestamptz not null default now()
);

create table if not exists public.origin_rules (
  id uuid primary key default gen_random_uuid(),
  agreement_code text not null,
  hs_chapter_or_heading text not null,
  rule_type text not null,
  rule_text text not null,
  tolerance_pct numeric(5,2) not null default 10.00,
  source_document_id uuid references public.source_documents(id),
  created_at timestamptz not null default now()
);

create table if not exists public.origin_assessments (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  product_id uuid not null references public.products(id) on delete cascade,
  origin_rule_id uuid references public.origin_rules(id),
  assessment_version integer not null default 1,
  inputs_json jsonb not null,
  satisfied_conditions jsonb not null default '[]'::jsonb,
  unsatisfied_conditions jsonb not null default '[]'::jsonb,
  missing_evidence jsonb not null default '[]'::jsonb,
  review_status text not null check (review_status in ('PENDING_HUMAN_REVIEW', 'APPROVED', 'REJECTED')) default 'PENDING_HUMAN_REVIEW',
  reviewed_by uuid references public.profiles(id),
  reviewed_at timestamptz,
  created_at timestamptz not null default now()
);

create table if not exists public.compliance_requirements (
  id uuid primary key default gen_random_uuid(),
  destination_country char(2) not null,
  hs_scope text not null,
  title text not null,
  applicability_label text not null check (
    applicability_label in ('MANDATORY', 'CONDITIONAL', 'BUYER_SPECIFIC', 'RECOMMENDED', 'REQUIRES_VERIFICATION')
  ),
  rationale text not null,
  source_document_id uuid references public.source_documents(id),
  created_at timestamptz not null default now()
);

create table if not exists public.compliance_assessments (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  product_id uuid not null references public.products(id) on delete cascade,
  requirement_id uuid not null references public.compliance_requirements(id) on delete cascade,
  status text not null check (status in ('PENDING', 'EVIDENCE_ATTACHED', 'VERIFIED', 'NOT_APPLICABLE')) default 'PENDING',
  notes text,
  reviewed_by uuid references public.profiles(id),
  updated_at timestamptz not null default now()
);

alter table public.suppliers enable row level security;
alter table public.supplier_declarations enable row level security;
alter table public.origin_rules enable row level security;
alter table public.origin_assessments enable row level security;
alter table public.compliance_requirements enable row level security;
alter table public.compliance_assessments enable row level security;

create policy "suppliers_select_member" on public.suppliers for select to authenticated using (public.is_org_member(organisation_id));
create policy "suppliers_write_member" on public.suppliers for insert to authenticated with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "supplier_decl_select_member" on public.supplier_declarations for select to authenticated using (public.is_org_member(organisation_id));
create policy "supplier_decl_write_member" on public.supplier_declarations for insert to authenticated with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "origin_rules_select_auth" on public.origin_rules for select to authenticated using (true);

create policy "origin_assessments_select_member" on public.origin_assessments for select to authenticated using (public.is_org_member(organisation_id));
create policy "origin_assessments_write_member" on public.origin_assessments for insert to authenticated with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));
create policy "origin_assessments_update_member" on public.origin_assessments for update to authenticated using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "compliance_req_select_auth" on public.compliance_requirements for select to authenticated using (true);

create policy "compliance_assess_select_member" on public.compliance_assessments for select to authenticated using (public.is_org_member(organisation_id));
create policy "compliance_assess_write_member" on public.compliance_assessments for insert to authenticated with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));
create policy "compliance_assess_update_member" on public.compliance_assessments for update to authenticated using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));
