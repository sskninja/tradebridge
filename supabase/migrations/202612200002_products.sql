-- Phase 3: Products, Materials & Classifications

create table if not exists public.products (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  sku text,
  name text not null,
  description text not null default '',
  intended_use text not null default '',
  country_of_origin char(2) not null,
  created_by uuid not null references public.profiles(id),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create table if not exists public.product_materials (
  id uuid primary key default gen_random_uuid(),
  product_id uuid not null references public.products(id) on delete cascade,
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  material_name text not null,
  percentage numeric(5,2) not null check (percentage > 0 and percentage <= 100),
  origin_country char(2),
  created_at timestamptz not null default now()
);

create table if not exists public.product_classifications (
  id uuid primary key default gen_random_uuid(),
  product_id uuid not null references public.products(id) on delete cascade,
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  itc_hs_code text,
  eu_cn_code text,
  status text not null check (status in ('CANDIDATE', 'REVIEWED', 'CONFIRMED')) default 'CANDIDATE',
  notes text,
  reviewed_by uuid references public.profiles(id),
  reviewed_at timestamptz,
  created_at timestamptz not null default now()
);

create index if not exists idx_products_org_id on public.products(organisation_id);
create index if not exists idx_product_materials_product_id on public.product_materials(product_id);
create index if not exists idx_product_classifications_product_id on public.product_classifications(product_id);

alter table public.products enable row level security;
alter table public.product_materials enable row level security;
alter table public.product_classifications enable row level security;

-- Products RLS
create policy "products_select_member"
  on public.products for select to authenticated
  using (public.is_org_member(organisation_id));

create policy "products_insert_writer"
  on public.products for insert to authenticated
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "products_update_writer"
  on public.products for update to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']))
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

-- Product Materials RLS
create policy "product_materials_select_member"
  on public.product_materials for select to authenticated
  using (public.is_org_member(organisation_id));

create policy "product_materials_insert_writer"
  on public.product_materials for insert to authenticated
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

-- Product Classifications RLS
create policy "product_classifications_select_member"
  on public.product_classifications for select to authenticated
  using (public.is_org_member(organisation_id));

create policy "product_classifications_insert_writer"
  on public.product_classifications for insert to authenticated
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "product_classifications_update_writer"
  on public.product_classifications for update to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']))
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));
