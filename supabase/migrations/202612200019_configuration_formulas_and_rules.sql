-- Configuration Module: Formula Library, Business Rules & Change History (Tenant-Isolated)

-- 1. Formula Definitions (Versioned, never overwritten once published)
create table if not exists public.formula_definitions (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  formula_key text not null,
  name text not null,
  description text,
  category text not null check (
    category in (
      'LANDED_COST',
      'FREIGHT_ALLOCATION',
      'INSURANCE_ALLOCATION',
      'CUSTOMS_DUTY',
      'IMPORT_COST_ALLOCATION',
      'QUOTATION_COMPARISON',
      'BUYER_MARGIN',
      'CURRENCY_CONVERSION',
      'ORG_PRICING'
    )
  ),
  input_variables jsonb not null default '[]'::jsonb,
  output_unit text not null default 'EUR',
  expression text not null,
  default_values jsonb not null default '{}'::jsonb,
  version_number integer not null default 1 check (version_number >= 1),
  parent_version_id uuid references public.formula_definitions(id),
  status text not null default 'DRAFT' check (
    status in ('DRAFT', 'IN_REVIEW', 'PUBLISHED', 'ARCHIVED')
  ),
  effective_from date,
  created_by uuid references auth.users(id),
  updated_by uuid references auth.users(id),
  published_by uuid references auth.users(id),
  published_at timestamptz,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (organisation_id, formula_key, version_number)
);

create index if not exists idx_formula_defs_org
  on public.formula_definitions (organisation_id, formula_key, version_number desc);

alter table public.formula_definitions enable row level security;

create policy "formula_defs_select_member"
  on public.formula_definitions for select to authenticated
  using (public.is_org_member(organisation_id));

create policy "formula_defs_insert_writer"
  on public.formula_definitions for insert to authenticated
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "formula_defs_update_writer"
  on public.formula_definitions for update to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']))
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

-- 2. Business Rules (Organisation-specific operational policies)
create table if not exists public.business_rules (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  rule_key text not null,
  name text not null,
  description text,
  category text not null check (
    category in (
      'APPROVAL_THRESHOLD',
      'LEAD_TIME_FLAG',
      'DOCUMENT_GATE',
      'QUOTATION_ALERT',
      'LANDED_COST_TARGET',
      'SUPPLIER_EVALUATION',
      'OTHER'
    )
  ),
  trigger_event text not null,
  condition_field text not null,
  condition_operator text not null check (
    condition_operator in ('GT', 'GTE', 'LT', 'LTE', 'EQ', 'NEQ')
  ),
  condition_value text not null,
  action_type text not null,
  priority integer not null default 100,
  enabled boolean not null default true,
  version_number integer not null default 1 check (version_number >= 1),
  effective_from date,
  created_by uuid references auth.users(id),
  updated_by uuid references auth.users(id),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (organisation_id, rule_key, version_number)
);

create index if not exists idx_business_rules_org
  on public.business_rules (organisation_id, enabled, priority asc);

alter table public.business_rules enable row level security;

create policy "business_rules_select_member"
  on public.business_rules for select to authenticated
  using (public.is_org_member(organisation_id));

create policy "business_rules_insert_writer"
  on public.business_rules for insert to authenticated
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "business_rules_update_writer"
  on public.business_rules for update to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']))
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

-- 3. Unified Configuration Change History
create table if not exists public.configuration_change_history (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  config_type text not null check (config_type in ('FORMULA', 'BUSINESS_RULE')),
  config_id uuid not null,
  config_key text not null,
  previous_version integer,
  new_version integer not null,
  changed_fields jsonb not null default '{}'::jsonb,
  approval_status text not null default 'DRAFT',
  reason text,
  effective_from date,
  actor_user_id uuid references auth.users(id),
  created_at timestamptz not null default now()
);

create index if not exists idx_config_history_org
  on public.configuration_change_history (organisation_id, created_at desc);

alter table public.configuration_change_history enable row level security;

create policy "config_history_select_member"
  on public.configuration_change_history for select to authenticated
  using (public.is_org_member(organisation_id));

create policy "config_history_insert_member"
  on public.configuration_change_history for insert to authenticated
  with check (public.is_org_member(organisation_id));
