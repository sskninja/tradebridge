-- Phase 5: Rules of Origin, Processing Steps, Supplier Declarations, Assessments, Evidence & Results

-- 1. Extend origin_rules
alter table public.origin_rules
  add column if not exists agreement_id uuid references public.trade_agreements(id),
  add column if not exists classification_system text not null default 'HS'
    check (classification_system in ('HS', 'ITC_HS', 'EU_CN', 'EU_TARIC')),
  add column if not exists classification_code text,
  add column if not exists product_description text,
  add column if not exists conditions jsonb not null default '{}'::jsonb,
  add column if not exists exceptions jsonb not null default '{}'::jsonb,
  add column if not exists source_id uuid references public.tariff_sources(id),
  add column if not exists source_location text,
  add column if not exists effective_from date,
  add column if not exists effective_to date,
  add column if not exists verification_status text not null default 'REQUIRES_VERIFICATION'
    check (verification_status in ('VERIFIED', 'REQUIRES_VERIFICATION', 'UNAVAILABLE')),
  add column if not exists last_verified_at timestamptz,
  add column if not exists updated_at timestamptz not null default now();

create index if not exists idx_origin_rules_lookup
  on public.origin_rules (agreement_id, classification_system, classification_code);

-- 2. Create product_processing_steps
create table if not exists public.product_processing_steps (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  product_id uuid not null references public.products(id) on delete cascade,
  process_name text not null,
  process_description text,
  performed_in_country char(2),
  performed_by text,
  processing_date date,
  supporting_notes text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create index if not exists idx_processing_steps_product on public.product_processing_steps(product_id);
alter table public.product_processing_steps enable row level security;

create policy "processing_steps_select_member"
  on public.product_processing_steps for select to authenticated
  using (public.is_org_member(organisation_id));

create policy "processing_steps_insert_writer"
  on public.product_processing_steps for insert to authenticated
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "processing_steps_update_writer"
  on public.product_processing_steps for update to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']))
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "processing_steps_delete_writer"
  on public.product_processing_steps for delete to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

-- 3. Extend supplier_declarations
alter table public.supplier_declarations
  alter column supplier_id drop not null,
  alter column material_description drop not null,
  alter column origin_country drop not null,
  alter column valid_from drop not null;

alter table public.supplier_declarations
  add column if not exists supplier_name text,
  add column if not exists supplier_country char(2),
  add column if not exists supplier_reference text,
  add column if not exists declaration_type text not null default 'MATERIAL_ORIGIN_STATEMENT',
  add column if not exists declaration_period_start date,
  add column if not exists declaration_period_end date,
  add column if not exists document_id uuid references public.documents(id) on delete set null,
  add column if not exists verification_status text not null default 'RECEIVED'
    check (verification_status in ('REQUESTED', 'RECEIVED', 'REVIEWED', 'REQUIRES_CLARIFICATION', 'REJECTED')),
  add column if not exists received_at timestamptz,
  add column if not exists notes text,
  add column if not exists updated_at timestamptz not null default now();

create policy "supplier_decl_update_writer"
  on public.supplier_declarations for update to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']))
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

-- 4. Extend origin_assessments
alter table public.origin_assessments
  alter column inputs_json set default '{}'::jsonb;

alter table public.origin_assessments
  add column if not exists agreement_id uuid references public.trade_agreements(id),
  add column if not exists origin_country char(2),
  add column if not exists destination_country char(2),
  add column if not exists assessment_status text not null default 'DRAFT'
    check (assessment_status in ('DRAFT', 'INCOMPLETE', 'PRELIMINARY_ASSESSMENT', 'REQUIRES_REVIEW', 'REVIEWED', 'REJECTED', 'SUPERSEDED')),
  add column if not exists tariff_eligibility_status text not null default 'NOT_ASSESSED'
    check (tariff_eligibility_status in ('NOT_ASSESSED', 'PREFERENTIAL_RATE_AVAILABLE', 'FUTURE_PREFERENTIAL_RATE', 'PREFERENTIAL_RATE_NOT_AVAILABLE', 'DATA_UNAVAILABLE')),
  add column if not exists origin_eligibility_status text not null default 'NOT_ASSESSED'
    check (origin_eligibility_status in ('NOT_ASSESSED', 'POTENTIALLY_QUALIFYING', 'DOES_NOT_QUALIFY', 'INSUFFICIENT_INFORMATION', 'REQUIRES_HUMAN_REVIEW', 'NOT_APPLICABLE')),
  add column if not exists missing_information jsonb not null default '[]'::jsonb,
  add column if not exists assessment_summary text,
  add column if not exists assessed_by uuid references public.profiles(id),
  add column if not exists updated_at timestamptz not null default now();

-- 5. Create origin_assessment_evidence
create table if not exists public.origin_assessment_evidence (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  assessment_id uuid not null references public.origin_assessments(id) on delete cascade,
  evidence_type text not null,
  related_document_id uuid references public.documents(id) on delete set null,
  related_material_id uuid references public.product_materials(id) on delete set null,
  related_processing_step_id uuid references public.product_processing_steps(id) on delete set null,
  description text,
  verification_status text not null default 'UNVERIFIED'
    check (verification_status in ('UNVERIFIED', 'VERIFIED', 'REQUIRES_CLARIFICATION', 'REJECTED')),
  created_at timestamptz not null default now()
);

alter table public.origin_assessment_evidence enable row level security;

create policy "origin_evidence_select_member"
  on public.origin_assessment_evidence for select to authenticated
  using (public.is_org_member(organisation_id));

create policy "origin_evidence_insert_writer"
  on public.origin_assessment_evidence for insert to authenticated
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

-- 6. Create origin_assessment_results (append-only per assessment evaluation)
create table if not exists public.origin_assessment_results (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  assessment_id uuid not null references public.origin_assessments(id) on delete cascade,
  rule_component text not null,
  result_status text not null,
  explanation text not null,
  supporting_data jsonb not null default '{}'::jsonb,
  created_at timestamptz not null default now()
);

alter table public.origin_assessment_results enable row level security;

create policy "origin_results_select_member"
  on public.origin_assessment_results for select to authenticated
  using (public.is_org_member(organisation_id));

create policy "origin_results_insert_writer"
  on public.origin_assessment_results for insert to authenticated
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));
