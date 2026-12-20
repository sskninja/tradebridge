-- Phase 3 Upgrade: Product Master (Products, Materials, Specifications, Classifications, Product Documents)

-- 1. Extend products table
alter table public.products
  add column if not exists product_category text,
  add column if not exists product_status text not null default 'ACTIVE'
    check (product_status in ('ACTIVE', 'DRAFT', 'ARCHIVED')),
  add column if not exists country_of_manufacture char(2),
  add column if not exists country_of_origin_claimed char(2),
  add column if not exists brand_name text,
  add column if not exists model_number text,
  add column if not exists archived_at timestamptz;

-- Allow drafts without country_of_origin
alter table public.products
  alter column country_of_origin drop not null;

update public.products
set country_of_manufacture = country_of_origin
where country_of_manufacture is null and country_of_origin is not null;

create unique index if not exists idx_products_org_sku_unique
  on public.products (organisation_id, sku)
  where sku is not null;

create index if not exists idx_products_org_status on public.products(organisation_id, product_status);
create index if not exists idx_products_org_category on public.products(organisation_id, product_category);

-- 2. Extend product_materials
alter table public.product_materials
  add column if not exists material_category text,
  add column if not exists supplier_name text,
  add column if not exists notes text,
  add column if not exists updated_at timestamptz not null default now();

alter table public.product_materials drop constraint if exists product_materials_percentage_check;
alter table public.product_materials
  alter column percentage drop not null,
  add constraint product_materials_percentage_check check (percentage is null or (percentage >= 0 and percentage <= 100));

-- 3. Create product_specifications
create table if not exists public.product_specifications (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  product_id uuid not null references public.products(id) on delete cascade,
  specification_name text not null,
  specification_value text not null,
  unit text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create index if not exists idx_product_specs_product_id on public.product_specifications(product_id);
alter table public.product_specifications enable row level security;

create policy "product_specs_select_member"
  on public.product_specifications for select to authenticated
  using (public.is_org_member(organisation_id));

create policy "product_specs_insert_writer"
  on public.product_specifications for insert to authenticated
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "product_specs_update_writer"
  on public.product_specifications for update to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']))
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "product_specs_delete_writer"
  on public.product_specifications for delete to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

-- 4. Extend product_classifications
alter table public.product_classifications
  add column if not exists jurisdiction text not null default 'EU',
  add column if not exists classification_system text not null default 'EU_CN'
    check (classification_system in ('HS', 'ITC_HS', 'EU_CN', 'EU_TARIC')),
  add column if not exists classification_code text,
  add column if not exists classification_description text,
  add column if not exists classification_status text not null default 'USER_ENTERED'
    check (classification_status in ('USER_ENTERED', 'SUGGESTED', 'UNDER_REVIEW', 'VERIFIED', 'REJECTED')),
  add column if not exists source_reference text,
  add column if not exists updated_at timestamptz not null default now();

create policy "product_classifications_delete_writer"
  on public.product_classifications for delete to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

-- Add update/delete policies for product_materials
create policy "product_materials_update_writer"
  on public.product_materials for update to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']))
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "product_materials_delete_writer"
  on public.product_materials for delete to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

-- 5. Create product_documents join table
create table if not exists public.product_documents (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  product_id uuid not null references public.products(id) on delete cascade,
  document_id uuid not null references public.documents(id) on delete cascade,
  document_type text,
  created_at timestamptz not null default now(),
  unique (product_id, document_id)
);

create index if not exists idx_product_docs_product_id on public.product_documents(product_id);
alter table public.product_documents enable row level security;

create policy "product_docs_select_member"
  on public.product_documents for select to authenticated
  using (public.is_org_member(organisation_id));

create policy "product_docs_insert_writer"
  on public.product_documents for insert to authenticated
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "product_docs_delete_writer"
  on public.product_documents for delete to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));
