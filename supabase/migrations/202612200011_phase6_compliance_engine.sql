-- Phase 6: Product Compliance, Sources, Requirements, Assessments, Items, Evidence & Test Records

create table if not exists public.compliance_sources (
  id uuid primary key default gen_random_uuid(),
  source_name text not null,
  source_url text not null,
  source_type text not null check (
    source_type in ('LEGISLATION', 'AMENDMENT', 'OFFICIAL_GUIDANCE', 'OFFICIAL_DATABASE', 'NATIONAL_GUIDANCE')
  ),
  jurisdiction text not null,
  legal_reference text,
  published_at date,
  effective_from date,
  effective_to date,
  last_checked_at timestamptz,
  verification_status text not null check (
    verification_status in ('VERIFIED', 'REQUIRES_VERIFICATION', 'UNAVAILABLE')
  ),
  notes text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

-- Extend compliance_requirements from Phase 5 schema
alter table public.compliance_requirements
  alter column destination_country drop not null,
  alter column hs_scope drop not null,
  alter column title drop not null,
  alter column applicability_label drop not null,
  alter column rationale drop not null;

alter table public.compliance_requirements
  add column if not exists requirement_code text,
  add column if not exists requirement_name text,
  add column if not exists description text,
  add column if not exists requirement_category text check (
    requirement_category is null or requirement_category in (
      'TEXTILE_LABELLING', 'CHEMICAL_SAFETY', 'PRODUCT_SAFETY', 'PACKAGING', 'TRACEABILITY', 'DOCUMENTATION', 'TESTING', 'OTHER'
    )
  ),
  add column if not exists requirement_type text check (
    requirement_type is null or requirement_type in ('MANDATORY', 'CONDITIONAL', 'BUYER_SPECIFIC', 'VOLUNTARY')
  ),
  add column if not exists jurisdiction text,
  add column if not exists product_categories jsonb not null default '[]'::jsonb,
  add column if not exists applicability_conditions jsonb not null default '{}'::jsonb,
  add column if not exists required_evidence_types jsonb not null default '[]'::jsonb,
  add column if not exists source_id uuid references public.compliance_sources(id),
  add column if not exists source_location text,
  add column if not exists effective_from date,
  add column if not exists effective_to date,
  add column if not exists verification_status text not null default 'VERIFIED',
  add column if not exists last_verified_at timestamptz,
  add column if not exists updated_at timestamptz not null default now();

create unique index if not exists idx_compliance_req_code
  on public.compliance_requirements (requirement_code)
  where requirement_code is not null;

-- Extend compliance_assessments from Phase 5 schema
alter table public.compliance_assessments
  alter column requirement_id drop not null,
  alter column status drop not null;

alter table public.compliance_assessments
  add column if not exists destination_country char(2),
  add column if not exists assessment_status text not null default 'DRAFT'
    check (assessment_status in ('DRAFT', 'IN_PROGRESS', 'REQUIRES_INFORMATION', 'READY_FOR_REVIEW', 'REVIEWED', 'SUPERSEDED')),
  add column if not exists overall_readiness text not null default 'NOT_ASSESSED'
    check (overall_readiness in ('NOT_ASSESSED', 'INCOMPLETE', 'EVIDENCE_PENDING', 'REVIEW_REQUIRED', 'DOCUMENTATION_COMPLETE', 'NOT_APPLICABLE')),
  add column if not exists assessed_by uuid references public.profiles(id),
  add column if not exists reviewed_at timestamptz,
  add column if not exists assessment_date date not null default current_date,
  add column if not exists summary text,
  add column if not exists created_at timestamptz not null default now();

-- Compliance Assessment Items
create table if not exists public.compliance_assessment_items (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  assessment_id uuid not null references public.compliance_assessments(id) on delete cascade,
  requirement_id uuid not null references public.compliance_requirements(id) on delete cascade,
  applicability_status text not null check (
    applicability_status in ('APPLICABLE', 'NOT_APPLICABLE', 'CONDITIONAL', 'REQUIRES_REVIEW', 'UNKNOWN')
  ),
  compliance_status text not null default 'NOT_STARTED' check (
    compliance_status in (
      'NOT_STARTED', 'INFORMATION_REQUIRED', 'EVIDENCE_PENDING', 'EVIDENCE_SUBMITTED',
      'UNDER_REVIEW', 'REVIEWED', 'NOT_APPLICABLE', 'REQUIRES_CORRECTIVE_ACTION'
    )
  ),
  applicability_reason text,
  missing_information jsonb not null default '[]'::jsonb,
  notes text,
  reviewed_by uuid references public.profiles(id),
  reviewed_at timestamptz,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

-- Compliance Evidence
create table if not exists public.compliance_evidence (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  assessment_item_id uuid not null references public.compliance_assessment_items(id) on delete cascade,
  document_id uuid references public.documents(id) on delete set null,
  evidence_type text not null,
  evidence_reference text,
  issued_by text,
  issued_at date,
  expires_at date,
  verification_status text not null default 'SUBMITTED' check (
    verification_status in ('SUBMITTED', 'UNDER_REVIEW', 'VERIFIED_INTERNALLY', 'REJECTED', 'EXPIRED')
  ),
  notes text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

-- Product Test Records
create table if not exists public.product_test_records (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  product_id uuid not null references public.products(id) on delete cascade,
  assessment_id uuid references public.compliance_assessments(id) on delete set null,
  test_name text not null,
  test_standard text,
  testing_laboratory text,
  laboratory_accreditation_reference text,
  test_date date,
  test_result text,
  result_summary text,
  document_id uuid references public.documents(id) on delete set null,
  expires_at date,
  verification_status text not null default 'SUBMITTED' check (
    verification_status in ('SUBMITTED', 'UNDER_REVIEW', 'VERIFIED_INTERNALLY', 'REJECTED', 'EXPIRED')
  ),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

-- RLS
alter table public.compliance_sources enable row level security;
alter table public.compliance_assessment_items enable row level security;
alter table public.compliance_evidence enable row level security;
alter table public.product_test_records enable row level security;

create policy "compliance_sources_select_auth" on public.compliance_sources for select to authenticated using (true);

create policy "comp_items_select_member" on public.compliance_assessment_items for select to authenticated using (public.is_org_member(organisation_id));
create policy "comp_items_insert_writer" on public.compliance_assessment_items for insert to authenticated with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));
create policy "comp_items_update_writer" on public.compliance_assessment_items for update to authenticated using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "comp_evidence_select_member" on public.compliance_evidence for select to authenticated using (public.is_org_member(organisation_id));
create policy "comp_evidence_insert_writer" on public.compliance_evidence for insert to authenticated with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));
create policy "comp_evidence_update_writer" on public.compliance_evidence for update to authenticated using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "test_records_select_member" on public.product_test_records for select to authenticated using (public.is_org_member(organisation_id));
create policy "test_records_insert_writer" on public.product_test_records for insert to authenticated with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));
create policy "test_records_update_writer" on public.product_test_records for update to authenticated using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

-- Seed verified EU compliance sources & core requirements
insert into public.compliance_sources (id, source_name, source_url, source_type, jurisdiction, legal_reference, effective_from, verification_status)
values
  ('44444444-4444-4444-8444-444444444401', 'Regulation (EU) No 1007/2011 — Textile Fibre Names & Labelling', 'https://eur-lex.europa.eu/eli/reg/2011/1007/oj', 'LEGISLATION', 'EU', 'Regulation (EU) No 1007/2011', '2012-05-08', 'VERIFIED'),
  ('44444444-4444-4444-8444-444444444402', 'Regulation (EC) No 1907/2006 — REACH', 'https://echa.europa.eu/regulations/reach/understanding-reach', 'LEGISLATION', 'EU', 'Regulation (EC) No 1907/2006 (Annex XVII)', '2007-06-01', 'VERIFIED'),
  ('44444444-4444-4444-8444-444444444403', 'Regulation (EU) 2023/988 — General Product Safety Regulation (GPSR)', 'https://eur-lex.europa.eu/eli/reg/2023/988/oj', 'LEGISLATION', 'EU', 'Regulation (EU) 2023/988', '2024-12-13', 'VERIFIED'),
  ('44444444-4444-4444-8444-444444444404', 'Regulation (EU) 2025/40 — Packaging and Packaging Waste (PPWR)', 'https://eur-lex.europa.eu/eli/reg/2025/40/oj', 'LEGISLATION', 'EU', 'Regulation (EU) 2025/40', '2025-02-11', 'VERIFIED')
on conflict (id) do nothing;

insert into public.compliance_requirements (
  id, requirement_code, requirement_name, description, requirement_category, requirement_type,
  jurisdiction, product_categories, applicability_conditions, required_evidence_types,
  source_id, source_location, effective_from, verification_status
)
values
  (
    '55555555-5555-4555-8555-555555555501',
    'EU_1007_2011_FIBRE_LABELLING',
    'Textile Fibre Composition & Member-State Language Labelling',
    'Products containing >= 80% textile fibres by weight must bear durable, legible fibre composition labels using Annex I names in the official language(s) of the destination EU Member State.',
    'TEXTILE_LABELLING', 'MANDATORY', 'EU', '["Apparel", "Home Textiles", "Textiles"]'::jsonb,
    '{"min_textile_fibre_pct": 80}'::jsonb, '["FIBRE_SPECIFICATION", "LABEL_ARTWORK"]'::jsonb,
    '44444444-4444-4444-8444-444444444401', 'Art. 2, 5, 9, 14-16', '2012-05-08', 'VERIFIED'
  ),
  (
    '55555555-5555-4555-8555-555555555502',
    'EU_1007_2011_ANIMAL_ORIGIN',
    'Non-Textile Parts of Animal Origin Disclosure',
    'Textile products containing non-textile parts of animal origin (e.g. leather patches, horn buttons) must state: Contains non-textile parts of animal origin.',
    'TEXTILE_LABELLING', 'CONDITIONAL', 'EU', '["Apparel", "Home Textiles", "Textiles"]'::jsonb,
    '{"requires_animal_origin_parts": true}'::jsonb, '["LABEL_ARTWORK"]'::jsonb,
    '44444444-4444-4444-8444-444444444401', 'Art. 12', '2012-05-08', 'VERIFIED'
  ),
  (
    '55555555-5555-4555-8555-555555555503',
    'EU_REACH_ANNEX_XVII_TEXTILES',
    'REACH Annex XVII Chemical Restrictions (Azo Dyes, CMR, Formaldehyde)',
    'Articles placed on the EU market must comply with applicable REACH Annex XVII substance restrictions (e.g. Entry 43 azo dyes, Entry 72 CMR substances).',
    'CHEMICAL_SAFETY', 'MANDATORY', 'EU', '["Apparel", "Home Textiles", "Textiles"]'::jsonb,
    '{}'::jsonb, '["LAB_TEST_REPORT", "SUPPLIER_CHEMICAL_DECLARATION"]'::jsonb,
    '44444444-4444-4444-8444-444444444402', 'Annex XVII (Entries 43, 72)', '2007-06-01', 'VERIFIED'
  ),
  (
    '55555555-5555-4555-8555-555555555504',
    'EU_REACH_NICKEL_ENTRY_27',
    'REACH Nickel Release for Skin-Contact Metal Trims',
    'Metal buttons, rivets, zippers, or snaps in direct and prolonged skin contact must meet REACH Annex XVII Entry 27 nickel release limits.',
    'CHEMICAL_SAFETY', 'CONDITIONAL', 'EU', '["Apparel", "Textiles"]'::jsonb,
    '{"requires_metal_trims": true}'::jsonb, '["EN_1811_TEST_REPORT"]'::jsonb,
    '44444444-4444-4444-8444-444444444402', 'Annex XVII, Entry 27', '2007-06-01', 'VERIFIED'
  ),
  (
    '55555555-5555-4555-8555-555555555505',
    'EU_GPSR_2023_988',
    'GPSR Consumer Product Safety & EU Responsible Person Traceability',
    'Consumer products placed on the EU market require internal risk documentation, batch/serial traceability, and EU Responsible Person postal and electronic contact details.',
    'PRODUCT_SAFETY', 'MANDATORY', 'EU', '["Apparel", "Home Textiles", "Consumer Goods"]'::jsonb,
    '{}'::jsonb, '["TECHNICAL_FILE", "TRACEABILITY_LABEL"]'::jsonb,
    '44444444-4444-4444-8444-444444444403', 'Art. 9, 11, 16, 19', '2024-12-13', 'VERIFIED'
  ),
  (
    '55555555-5555-4555-8555-555555555506',
    'EU_PPWR_2025_40_PACKAGING',
    'Packaging & Packaging Waste (PPWR) / National EPR Obligations',
    'Packaging placed on the EU market is subject to Regulation (EU) 2025/40 (with phased application dates) and national EPR registration (e.g. German VerpackG / LUCID).',
    'PACKAGING', 'CONDITIONAL', 'EU', '["Packaging", "Apparel", "Home Textiles"]'::jsonb,
    '{"has_packaging": true}'::jsonb, '["PACKAGING_SPEC", "EPR_REGISTRATION"]'::jsonb,
    '44444444-4444-4444-8444-444444444404', 'Regulation (EU) 2025/40', '2025-02-11', 'VERIFIED'
  )
on conflict (id) do nothing;
