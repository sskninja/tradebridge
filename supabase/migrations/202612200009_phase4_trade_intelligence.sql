-- Phase 4: Trade Intelligence, Tariff Sources, Trade Agreements, Schedules, Measures & Landed Cost Calculations

create table if not exists public.tariff_sources (
  id uuid primary key default gen_random_uuid(),
  source_name text not null,
  source_url text not null,
  jurisdiction text,
  source_type text,
  last_checked_at timestamptz,
  notes text,
  created_at timestamptz not null default now()
);

create table if not exists public.trade_agreements (
  id uuid primary key default gen_random_uuid(),
  agreement_name text not null,
  exporting_country char(2) not null,
  importing_country_or_region text not null,
  legal_status text not null check (
    legal_status in (
      'NEGOTIATED',
      'SIGNED',
      'RATIFICATION_PENDING',
      'RATIFIED',
      'PROVISIONALLY_APPLIED',
      'IN_FORCE',
      'SUSPENDED',
      'TERMINATED'
    )
  ),
  signed_at date,
  entered_into_force_at date,
  provisionally_applied_at date,
  source_id uuid references public.tariff_sources(id),
  last_verified_at timestamptz,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create table if not exists public.tariff_schedules (
  id uuid primary key default gen_random_uuid(),
  agreement_id uuid references public.trade_agreements(id),
  jurisdiction text not null,
  schedule_name text not null,
  schedule_version text,
  effective_from date,
  effective_to date,
  source_id uuid not null references public.tariff_sources(id),
  verification_status text not null check (
    verification_status in ('VERIFIED', 'ESTIMATED', 'REQUIRES_SOURCE_VERIFICATION', 'UNVERIFIED')
  ),
  created_at timestamptz not null default now()
);

-- Extend existing tariff_records from Phase 4 schema
alter table public.tariff_records
  alter column corridor drop not null,
  alter column cn_code drop not null,
  alter column mfn_rate_bps drop not null,
  alter column staging_category drop not null,
  alter column effective_from drop not null,
  alter column source_document_id drop not null;

alter table public.tariff_records
  add column if not exists tariff_schedule_id uuid references public.tariff_schedules(id),
  add column if not exists classification_system text check (
    classification_system is null or classification_system in ('HS', 'ITC_HS', 'EU_CN', 'EU_TARIC')
  ),
  add column if not exists classification_code text,
  add column if not exists origin_country char(2),
  add column if not exists destination_country text,
  add column if not exists rate_type text check (
    rate_type is null or rate_type in ('AD_VALOREM', 'SPECIFIC', 'COMPOUND', 'MIXED', 'PREFERENTIAL', 'MFN')
  ),
  add column if not exists rate_value numeric,
  add column if not exists rate_unit text,
  add column if not exists currency_code char(3),
  add column if not exists valid_from date,
  add column if not exists valid_to date,
  add column if not exists source_id uuid references public.tariff_sources(id),
  add column if not exists verification_status text not null default 'REQUIRES_SOURCE_VERIFICATION'
    check (verification_status in ('CONFIRMED', 'ESTIMATED', 'REQUIRES_SOURCE_VERIFICATION', 'DATA_UNAVAILABLE')),
  add column if not exists notes text,
  add column if not exists updated_at timestamptz not null default now();

create index if not exists idx_tariff_records_v2_lookup
  on public.tariff_records (classification_system, classification_code, origin_country, destination_country);

create table if not exists public.tariff_measures (
  id uuid primary key default gen_random_uuid(),
  tariff_record_id uuid not null references public.tariff_records(id) on delete cascade,
  measure_type text not null,
  description text not null,
  conditions jsonb not null default '{}'::jsonb,
  source_id uuid references public.tariff_sources(id),
  created_at timestamptz not null default now()
);

create table if not exists public.landed_cost_calculations (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  product_id uuid not null references public.products(id) on delete cascade,
  created_by uuid not null references public.profiles(id),
  origin_country char(2) not null,
  destination_country char(2) not null,
  product_value numeric(14,2) not null check (product_value >= 0),
  currency_code char(3) not null,
  freight_cost numeric(14,2) not null default 0 check (freight_cost >= 0),
  insurance_cost numeric(14,2) not null default 0 check (insurance_cost >= 0),
  other_costs numeric(14,2) not null default 0 check (other_costs >= 0),
  duty_amount numeric(14,2),
  import_vat_amount numeric(14,2),
  estimated_landed_cost numeric(14,2),
  calculation_status text not null,
  assumptions jsonb not null default '{}'::jsonb,
  created_at timestamptz not null default now()
);

create index if not exists idx_landed_cost_org_id on public.landed_cost_calculations(organisation_id, created_at desc);

-- RLS
alter table public.tariff_sources enable row level security;
alter table public.trade_agreements enable row level security;
alter table public.tariff_schedules enable row level security;
alter table public.tariff_measures enable row level security;
alter table public.landed_cost_calculations enable row level security;

create policy "tariff_sources_select_auth" on public.tariff_sources for select to authenticated using (true);
create policy "trade_agreements_select_auth" on public.trade_agreements for select to authenticated using (true);
create policy "tariff_schedules_select_auth" on public.tariff_schedules for select to authenticated using (true);
create policy "tariff_measures_select_auth" on public.tariff_measures for select to authenticated using (true);

create policy "landed_cost_select_member"
  on public.landed_cost_calculations for select to authenticated
  using (public.is_org_member(organisation_id));

create policy "landed_cost_insert_writer"
  on public.landed_cost_calculations for insert to authenticated
  with check (
    public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER'])
    and created_by = auth.uid()
    and exists (
      select 1 from public.products p
      where p.id = product_id and p.organisation_id = landed_cost_calculations.organisation_id
    )
  );

-- Seed verified official tariff sources & agreement legal status (zero fabricated tariff rates)
insert into public.tariff_sources (id, source_name, source_url, jurisdiction, source_type, last_checked_at, notes)
values
  (
    '22222222-2222-4222-8222-222222222201',
    'European Commission — EU-India FTA Texts & Annexes',
    'https://policy.trade.ec.europa.eu/eu-trade-relationships-country-and-region/countries-and-regions/india/eu-india-agreements/text-agreements_en',
    'EU',
    'OFFICIAL_TREATY_TEXT',
    '2026-12-20T00:00:00Z',
    'Chapter 2 and Annex 2-A tariff commitments.'
  ),
  (
    '22222222-2222-4222-8222-222222222202',
    'Council of the European Union — Treaty Record 2026023',
    'https://www.consilium.europa.eu/en/documents/treaties-agreements/agreement/?docLanguage=en&id=2026023',
    'EU',
    'TREATY_STATUS',
    '2026-12-20T00:00:00Z',
    'Council authorized signature & provisional application on 2026-12-09; signed 2026-12-16.'
  ),
  (
    '22222222-2222-4222-8222-222222222203',
    'EU TARIC — Integrated Tariff of the European Union',
    'https://taxation-customs.ec.europa.eu/online-services/online-services-and-databases-customs/eu-customs-tariff-taric_en',
    'EU',
    'CUSTOMS_TARIFF',
    '2026-12-20T00:00:00Z',
    'Authoritative EU CN8 / TARIC10 MFN duty rates and measures.'
  ),
  (
    '22222222-2222-4222-8222-222222222204',
    'PIB India-EU FTA FAQ (ID 161115)',
    'https://www.pib.gov.in/FaqDetails.aspx?id=161115&NoteId=161115&ModuleId=4&reg=48&lang=2',
    'IN',
    'GOVERNMENT_FAQ',
    '2026-12-20T00:00:00Z',
    'Headline textile & apparel tariff elimination summary.'
  )
on conflict (id) do nothing;

insert into public.trade_agreements (
  id, agreement_name, exporting_country, importing_country_or_region,
  legal_status, signed_at, source_id, last_verified_at
)
values (
  '33333333-3333-4333-8333-333333333301',
  'EU-India Free Trade Agreement',
  'IN',
  'EU',
  'SIGNED',
  '2026-12-16',
  '22222222-2222-4222-8222-222222222202',
  '2026-12-20T00:00:00Z'
)
on conflict (id) do nothing;
