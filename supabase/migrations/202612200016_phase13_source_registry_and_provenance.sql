-- Phase 13: Official Trade Data, Central Source Registry, Versioning, Import Pipeline & Provenance

-- 1. Internal Data Administrators (isolated from customer organisation memberships)
create table if not exists public.internal_admins (
  user_id uuid primary key references auth.users(id) on delete cascade,
  email text,
  role text not null default 'DATA_ADMIN' check (role in ('DATA_ADMIN', 'DATA_REVIEWER')),
  granted_at timestamptz not null default now(),
  notes text
);

alter table public.internal_admins enable row level security;

create or replace function public.is_internal_admin()
returns boolean
language sql
stable
security definer
set search_path = public
as $$
  select exists (
    select 1
    from public.internal_admins ia
    where ia.user_id = auth.uid()
  );
$$;

create policy "internal_admins_self_select"
  on public.internal_admins for select to authenticated
  using (user_id = auth.uid() or public.is_internal_admin());

-- 2. Central Official Source Registry
create table if not exists public.official_sources (
  id uuid primary key default gen_random_uuid(),
  source_name text not null,
  publishing_authority text not null,
  source_category text not null check (
    source_category in (
      'TRADE_AGREEMENT',
      'TREATY_STATUS',
      'GOVERNMENT_FAQ',
      'CUSTOMS_TARIFF',
      'TARIFF_AND_REQUIREMENTS',
      'ORIGIN_GUIDANCE',
      'GOVERNMENT_ANNOUNCEMENT',
      'COMPLIANCE_LEGISLATION',
      'OTHER'
    )
  ),
  official_url text not null,
  jurisdiction text not null,
  country_or_bloc text not null,
  dataset_identifier text,
  publication_date date,
  effective_from date,
  effective_to date,
  retrieved_at timestamptz not null default now(),
  last_verified_at timestamptz,
  version text not null default '1.0',
  source_format text not null default 'HTML' check (
    source_format in ('HTML', 'PDF', 'CSV', 'JSON', 'XML', 'API', 'OTHER')
  ),
  verification_status text not null default 'UNVERIFIED' check (
    verification_status in (
      'UNVERIFIED',
      'VERIFIED',
      'OUTDATED',
      'SUPERSEDED',
      'RETRACTED',
      'UNAVAILABLE'
    )
  ),
  superseded_by uuid references public.official_sources(id),
  owner_role text not null default 'TRADE_DATA_TEAM',
  notes text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  constraint chk_official_sources_dates check (
    effective_to is null or effective_from is null or effective_to >= effective_from
  )
);

alter table public.official_sources enable row level security;

create policy "official_sources_select_authenticated"
  on public.official_sources for select to authenticated
  using (true);

create policy "official_sources_admin_write"
  on public.official_sources for all to authenticated
  using (public.is_internal_admin())
  with check (public.is_internal_admin());

-- 3. Dataset Versions
create table if not exists public.dataset_versions (
  id uuid primary key default gen_random_uuid(),
  dataset_category text not null check (
    dataset_category in ('TARIFF', 'ORIGIN_RULE', 'COMPLIANCE', 'CLASSIFICATION')
  ),
  version_tag text not null,
  official_source_id uuid references public.official_sources(id),
  effective_from date not null,
  effective_to date,
  status text not null default 'DRAFT' check (
    status in ('DRAFT', 'PUBLISHED', 'SUPERSEDED', 'RETRACTED')
  ),
  imported_by uuid references auth.users(id),
  approved_by uuid references auth.users(id),
  approved_at timestamptz,
  notes text,
  created_at timestamptz not null default now(),
  unique (dataset_category, version_tag)
);

alter table public.dataset_versions enable row level security;

create policy "dataset_versions_select_authenticated"
  on public.dataset_versions for select to authenticated
  using (true);

create policy "dataset_versions_admin_write"
  on public.dataset_versions for all to authenticated
  using (public.is_internal_admin())
  with check (public.is_internal_admin());

-- 4. Controlled Data Import Jobs & Row Validation Errors
create table if not exists public.data_import_jobs (
  id uuid primary key default gen_random_uuid(),
  dataset_category text not null check (
    dataset_category in ('TARIFF', 'ORIGIN_RULE', 'COMPLIANCE', 'CLASSIFICATION')
  ),
  source_format text not null check (source_format in ('CSV', 'JSON')),
  official_source_id uuid references public.official_sources(id),
  dataset_version_id uuid references public.dataset_versions(id),
  filename text,
  status text not null default 'PREVIEWED' check (
    status in ('PREVIEWED', 'COMMITTED', 'REJECTED', 'FAILED')
  ),
  total_rows integer not null default 0,
  valid_rows integer not null default 0,
  invalid_rows integer not null default 0,
  duplicate_rows integer not null default 0,
  conflict_rows integer not null default 0,
  preview_payload jsonb not null default '[]'::jsonb,
  created_by uuid references auth.users(id),
  committed_by uuid references auth.users(id),
  committed_at timestamptz,
  created_at timestamptz not null default now()
);

create table if not exists public.data_import_errors (
  id uuid primary key default gen_random_uuid(),
  import_job_id uuid not null references public.data_import_jobs(id) on delete cascade,
  row_number integer not null,
  field_name text,
  error_code text not null,
  error_message text not null,
  raw_row jsonb,
  created_at timestamptz not null default now()
);

alter table public.data_import_jobs enable row level security;
alter table public.data_import_errors enable row level security;

create policy "data_import_jobs_admin_only"
  on public.data_import_jobs for all to authenticated
  using (public.is_internal_admin())
  with check (public.is_internal_admin());

create policy "data_import_errors_admin_only"
  on public.data_import_errors for all to authenticated
  using (public.is_internal_admin())
  with check (public.is_internal_admin());

-- 5. Source Monitoring & Change-Detection Logs
create table if not exists public.source_check_logs (
  id uuid primary key default gen_random_uuid(),
  official_source_id uuid not null references public.official_sources(id) on delete cascade,
  checked_at timestamptz not null default now(),
  checked_by uuid references auth.users(id),
  check_mode text not null default 'MANUAL' check (check_mode in ('MANUAL', 'SCHEDULED')),
  availability_status text not null check (
    availability_status in ('UNCHANGED', 'CHANGED_NEEDS_REVIEW', 'UNAVAILABLE', 'ERROR')
  ),
  content_fingerprint text,
  notes text
);

alter table public.source_check_logs enable row level security;

create policy "source_check_logs_admin_only"
  on public.source_check_logs for all to authenticated
  using (public.is_internal_admin())
  with check (public.is_internal_admin());

-- 6. Trade Data Audit Log
create table if not exists public.trade_data_audit_log (
  id uuid primary key default gen_random_uuid(),
  entity_type text not null,
  entity_id uuid not null,
  action text not null,
  actor_user_id uuid references auth.users(id),
  previous_state jsonb,
  new_state jsonb,
  created_at timestamptz not null default now()
);

alter table public.trade_data_audit_log enable row level security;

create policy "trade_data_audit_log_admin_only"
  on public.trade_data_audit_log for all to authenticated
  using (public.is_internal_admin())
  with check (public.is_internal_admin());

-- 7. Extend existing trade data & assessment tables with unified provenance columns
alter table public.tariff_records
  add column if not exists official_source_id uuid references public.official_sources(id),
  add column if not exists dataset_version_id uuid references public.dataset_versions(id),
  add column if not exists superseded_by uuid references public.tariff_records(id);

alter table public.origin_rules
  add column if not exists official_source_id uuid references public.official_sources(id),
  add column if not exists dataset_version_id uuid references public.dataset_versions(id),
  add column if not exists superseded_by uuid references public.origin_rules(id);

alter table public.compliance_requirements
  add column if not exists official_source_id uuid references public.official_sources(id),
  add column if not exists dataset_version_id uuid references public.dataset_versions(id),
  add column if not exists superseded_by uuid references public.compliance_requirements(id);

alter table public.product_classifications
  add column if not exists official_source_id uuid references public.official_sources(id),
  add column if not exists mapping_status text not null default 'SUGGESTED_MAPPING'
    check (mapping_status in ('SUGGESTED_MAPPING', 'VERIFIED_MAPPING', 'REQUIRES_REVIEW'));

alter table public.landed_cost_calculations
  add column if not exists dataset_version_id uuid references public.dataset_versions(id),
  add column if not exists official_source_id uuid references public.official_sources(id);

alter table public.origin_assessments
  add column if not exists dataset_version_id uuid references public.dataset_versions(id),
  add column if not exists official_source_id uuid references public.official_sources(id);

alter table public.compliance_assessments
  add column if not exists dataset_version_id uuid references public.dataset_versions(id),
  add column if not exists official_source_id uuid references public.official_sources(id);

-- 8. Seed Official Sources (verified URLs & explicit verification status)
insert into public.official_sources (
  id, source_name, publishing_authority, source_category, official_url,
  jurisdiction, country_or_bloc, dataset_identifier, publication_date,
  source_format, verification_status, notes
)
values
  (
    '22222222-2222-4222-8222-222222222201',
    'EU-India Free Trade Agreement — Published Texts and Annexes',
    'European Commission (DG Trade)',
    'TRADE_AGREEMENT',
    'https://policy.trade.ec.europa.eu/eu-trade-relationships-country-and-region/countries-and-regions/india/eu-india-agreements/text-agreements_en',
    'EU',
    'EU-IN',
    'EU-INDIA-FTA-TEXT',
    '2026-12-16',
    'HTML',
    'VERIFIED',
    'Authoritative published text for Chapters 2-6, 9, 12 and Annexes 2-A, 3-A..3-E.'
  ),
  (
    '22222222-2222-4222-8222-222222222202',
    'India-EU Free Trade Agreement — PIB FAQ',
    'Press Information Bureau (PIB), Government of India',
    'GOVERNMENT_FAQ',
    'https://www.pib.gov.in/FaqDetails.aspx?id=161115&NoteId=161115&ModuleId=4&reg=48&lang=2',
    'IN',
    'IN',
    'PIB-FAQ-161115',
    '2026-12-16',
    'HTML',
    'VERIFIED',
    'Explanatory government FAQ; never overrides legally authoritative FTA text.'
  ),
  (
    '22222222-2222-4222-8222-222222222203',
    'EU Council Treaty / Agreement Record (ID 2026023)',
    'Council of the European Union',
    'TREATY_STATUS',
    'https://www.consilium.europa.eu/en/documents/treaties-agreements/agreement/?docLanguage=en&id=2026023',
    'EU',
    'EU-IN',
    'CONS-2026023',
    '2026-12-16',
    'HTML',
    'VERIFIED',
    'Authoritative treaty status record. Signature does not automatically imply provisional application or entry into force.'
  ),
  (
    '22222222-2222-4222-8222-222222222204',
    'EU TARIC — Integrated Tariff of the European Union',
    'European Commission (DG TAXUD)',
    'CUSTOMS_TARIFF',
    'https://taxation-customs.ec.europa.eu/online-services/online-services-and-databases-customs/eu-customs-tariff-taric_en',
    'EU',
    'EU',
    'EU-TARIC',
    null,
    'HTML',
    'UNVERIFIED',
    'Requires per-CN10 lookup for third-country MFN, preferential duties, quotas, suspensions, and anti-dumping measures.'
  ),
  (
    '22222222-2222-4222-8222-222222222205',
    'EU Access2Markets Portal',
    'European Commission (DG Trade)',
    'TARIFF_AND_REQUIREMENTS',
    'https://trade.ec.europa.eu/access-to-markets/en/home',
    'EU',
    'EU',
    'EU-ACCESS2MARKETS',
    null,
    'HTML',
    'VERIFIED',
    'Official EU portal for product-specific import tariffs and requirements.'
  ),
  (
    '22222222-2222-4222-8222-222222222206',
    'Quick Guide: Working with Rules of Origin',
    'European Commission (DG Trade)',
    'ORIGIN_GUIDANCE',
    'https://trade.ec.europa.eu/access-to-markets/en/content/quick-guide-working-rules-origin',
    'EU',
    'EU',
    'EU-ROO-GUIDE',
    null,
    'HTML',
    'VERIFIED',
    'Explanatory guidance; Annex 3-A and 3-B legal text takes precedence.'
  ),
  (
    '22222222-2222-4222-8222-222222222207',
    'DGFT API Announcement (PIB PRID 2307462)',
    'Press Information Bureau / DGFT, Government of India',
    'GOVERNMENT_ANNOUNCEMENT',
    'https://www.pib.gov.in/PressReleasePage.aspx?PRID=2307462&lang=1&reg=48',
    'IN',
    'IN',
    'DGFT-PRID-2307462',
    null,
    'HTML',
    'UNVERIFIED',
    'API availability, onboarding, and authentication requirements must be verified before integration.'
  ),
  (
    '22222222-2222-4222-8222-222222222208',
    'Regulation (EU) No 1007/2011 — Textile Fibre Names and Labelling',
    'EUR-Lex / European Parliament and Council',
    'COMPLIANCE_LEGISLATION',
    'https://eur-lex.europa.eu/eli/reg/2011/1007/oj',
    'EU',
    'EU',
    'ELI-REG-2011-1007',
    '2011-09-27',
    'HTML',
    'VERIFIED',
    'Mandatory fibre composition and labelling rules for textile products placed on the EU market.'
  ),
  (
    '22222222-2222-4222-8222-222222222209',
    'Regulation (EC) No 1907/2006 — REACH',
    'European Chemicals Agency (ECHA) / EUR-Lex',
    'COMPLIANCE_LEGISLATION',
    'https://echa.europa.eu/regulations/reach/understanding-reach',
    'EU',
    'EU',
    'ECHA-REACH-1907-2006',
    '2006-12-18',
    'HTML',
    'VERIFIED',
    'Chemical restrictions including Annex XVII Entry 43 (azo dyes) and Entry 27 (nickel in metal trims).'
  ),
  (
    '22222222-2222-4222-8222-222222222210',
    'Regulation (EU) 2023/988 — General Product Safety Regulation (GPSR)',
    'EUR-Lex / European Parliament and Council',
    'COMPLIANCE_LEGISLATION',
    'https://eur-lex.europa.eu/eli/reg/2023/988/oj',
    'EU',
    'EU',
    'ELI-REG-2023-988',
    '2023-05-10',
    'HTML',
    'VERIFIED',
    'Consumer product safety, EU Responsible Person, and batch traceability requirements.'
  ),
  (
    '22222222-2222-4222-8222-222222222211',
    'Regulation (EU) 2025/40 — Packaging and Packaging Waste Regulation (PPWR)',
    'EUR-Lex / European Parliament and Council',
    'COMPLIANCE_LEGISLATION',
    'https://eur-lex.europa.eu/eli/reg/2025/40/oj',
    'EU',
    'EU',
    'ELI-REG-2025-40',
    '2025-01-22',
    'HTML',
    'VERIFIED',
    'EU-wide packaging obligations; complements national EPR regimes such as Germany VerpackG.'
  )
on conflict (id) do nothing;

-- 9. Seed initial dataset version for representative textile headings (explicitly flagged pending TARIC/Annex 2-A rate verification)
insert into public.dataset_versions (
  id, dataset_category, version_tag, official_source_id, effective_from, status, notes
)
values (
  '33333333-3333-4333-8333-333333333301',
  'TARIFF',
  'EU-IN-TEXTILES-2026.1-SEED',
  '22222222-2222-4222-8222-222222222204',
  '2026-12-16',
  'PUBLISHED',
  'Initial 12 representative textile/apparel CN8 headings flagged REQUIRES_SOURCE_VERIFICATION until per-line TARIC MFN and Annex 2-A preferential rates are verified.'
)
on conflict (id) do nothing;

insert into public.tariff_records (
  corridor, cn_code, itc_hs_code, classification_system, classification_code,
  origin_country, destination_country, rate_type, staging_category,
  effective_from, valid_from, verification_status,
  official_source_id, dataset_version_id, notes
)
values
  ('IN->DE', '61091000', '61091000', 'EU_CN', '61091000', 'IN', 'DE', 'MFN', 'PENDING_ANNEX_2A', '2026-12-16', '2026-12-16', 'REQUIRES_SOURCE_VERIFICATION', '22222222-2222-4222-8222-222222222204', '33333333-3333-4333-8333-333333333301', 'Cotton T-shirts, knitted or crocheted (rate pending TARIC verification)'),
  ('IN->DE', '61099020', '61099000', 'EU_CN', '61099020', 'IN', 'DE', 'MFN', 'PENDING_ANNEX_2A', '2026-12-16', '2026-12-16', 'REQUIRES_SOURCE_VERIFICATION', '22222222-2222-4222-8222-222222222204', '33333333-3333-4333-8333-333333333301', 'Man-made fibre T-shirts, knitted or crocheted'),
  ('IN->DE', '62052000', '62052000', 'EU_CN', '62052000', 'IN', 'DE', 'MFN', 'PENDING_ANNEX_2A', '2026-12-16', '2026-12-16', 'REQUIRES_SOURCE_VERIFICATION', '22222222-2222-4222-8222-222222222204', '33333333-3333-4333-8333-333333333301', 'Men''s or boys'' woven cotton shirts'),
  ('IN->DE', '62063000', '62063000', 'EU_CN', '62063000', 'IN', 'DE', 'MFN', 'PENDING_ANNEX_2A', '2026-12-16', '2026-12-16', 'REQUIRES_SOURCE_VERIFICATION', '22222222-2222-4222-8222-222222222204', '33333333-3333-4333-8333-333333333301', 'Women''s or girls'' woven cotton blouses and shirts'),
  ('IN->DE', '62034231', '62034200', 'EU_CN', '62034231', 'IN', 'DE', 'MFN', 'PENDING_ANNEX_2A', '2026-12-16', '2026-12-16', 'REQUIRES_SOURCE_VERIFICATION', '22222222-2222-4222-8222-222222222204', '33333333-3333-4333-8333-333333333301', 'Men''s or boys'' cotton denim trousers'),
  ('IN->DE', '62046231', '62046200', 'EU_CN', '62046231', 'IN', 'DE', 'MFN', 'PENDING_ANNEX_2A', '2026-12-16', '2026-12-16', 'REQUIRES_SOURCE_VERIFICATION', '22222222-2222-4222-8222-222222222204', '33333333-3333-4333-8333-333333333301', 'Women''s or girls'' cotton denim trousers'),
  ('IN->DE', '63022100', '63022100', 'EU_CN', '63022100', 'IN', 'DE', 'MFN', 'PENDING_ANNEX_2A', '2026-12-16', '2026-12-16', 'REQUIRES_SOURCE_VERIFICATION', '22222222-2222-4222-8222-222222222204', '33333333-3333-4333-8333-333333333301', 'Printed cotton bed linen'),
  ('IN->DE', '63023100', '63023100', 'EU_CN', '63023100', 'IN', 'DE', 'MFN', 'PENDING_ANNEX_2A', '2026-12-16', '2026-12-16', 'REQUIRES_SOURCE_VERIFICATION', '22222222-2222-4222-8222-222222222204', '33333333-3333-4333-8333-333333333301', 'Other cotton bed linen'),
  ('IN->DE', '63026000', '63026000', 'EU_CN', '63026000', 'IN', 'DE', 'MFN', 'PENDING_ANNEX_2A', '2026-12-16', '2026-12-16', 'REQUIRES_SOURCE_VERIFICATION', '22222222-2222-4222-8222-222222222204', '33333333-3333-4333-8333-333333333301', 'Cotton terry towelling toilet and kitchen linen'),
  ('IN->DE', '52081216', '52081200', 'EU_CN', '52081216', 'IN', 'DE', 'MFN', 'PENDING_ANNEX_2A', '2026-12-16', '2026-12-16', 'REQUIRES_SOURCE_VERIFICATION', '22222222-2222-4222-8222-222222222204', '33333333-3333-4333-8333-333333333301', 'Unbleached plain weave cotton fabric (>=85% cotton)'),
  ('IN->DE', '62141000', '62141000', 'EU_CN', '62141000', 'IN', 'DE', 'MFN', 'PENDING_ANNEX_2A', '2026-12-16', '2026-12-16', 'REQUIRES_SOURCE_VERIFICATION', '22222222-2222-4222-8222-222222222204', '33333333-3333-4333-8333-333333333301', 'Shawls, scarves, mufflers of silk or silk waste'),
  ('IN->DE', '61102091', '61102000', 'EU_CN', '61102091', 'IN', 'DE', 'MFN', 'PENDING_ANNEX_2A', '2026-12-16', '2026-12-16', 'REQUIRES_SOURCE_VERIFICATION', '22222222-2222-4222-8222-222222222204', '33333333-3333-4333-8333-333333333301', 'Men''s or boys'' cotton pullovers/sweaters, knitted')
on conflict do nothing;
