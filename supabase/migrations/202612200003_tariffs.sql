-- Phase 4: Source Documents, Versioned FTA Legal Status & Tariff Schedules

create table if not exists public.source_documents (
  id uuid primary key default gen_random_uuid(),
  title text not null,
  authority text not null,
  url text not null,
  publication_date date,
  retrieved_at timestamptz not null default now(),
  verification_status text not null check (verification_status in ('VERIFIED', 'PARTIALLY_VERIFIED', 'PENDING_RETRIEVAL'))
);

create table if not exists public.fta_status_versions (
  id uuid primary key default gen_random_uuid(),
  agreement_code text not null,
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
  effective_from date not null,
  effective_to date,
  source_document_id uuid references public.source_documents(id),
  notes text,
  created_at timestamptz not null default now()
);

create table if not exists public.tariff_records (
  id uuid primary key default gen_random_uuid(),
  corridor text not null,
  cn_code text not null,
  itc_hs_code text,
  mfn_rate_bps integer not null check (mfn_rate_bps >= 0),
  fta_rate_bps integer check (fta_rate_bps >= 0),
  staging_category text not null,
  effective_from date not null,
  effective_to date,
  quota_note text,
  exclusion_note text,
  source_document_id uuid not null references public.source_documents(id),
  created_at timestamptz not null default now()
);

create table if not exists public.tariff_staging_rules (
  id uuid primary key default gen_random_uuid(),
  agreement_code text not null,
  staging_category text not null,
  year_offset integer not null check (year_offset >= 0),
  reduction_pct numeric(5,2) not null check (reduction_pct >= 0 and reduction_pct <= 100),
  source_document_id uuid not null references public.source_documents(id),
  unique (agreement_code, staging_category, year_offset)
);

create index if not exists idx_tariff_records_lookup on public.tariff_records(corridor, cn_code, effective_from);
create index if not exists idx_fta_status_lookup on public.fta_status_versions(agreement_code, effective_from);

alter table public.source_documents enable row level security;
alter table public.fta_status_versions enable row level security;
alter table public.tariff_records enable row level security;
alter table public.tariff_staging_rules enable row level security;

create policy "source_documents_select_authenticated"
  on public.source_documents for select to authenticated using (true);

create policy "fta_status_select_authenticated"
  on public.fta_status_versions for select to authenticated using (true);

create policy "tariff_records_select_authenticated"
  on public.tariff_records for select to authenticated using (true);

create policy "tariff_staging_select_authenticated"
  on public.tariff_staging_rules for select to authenticated using (true);
