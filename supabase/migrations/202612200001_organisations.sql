-- Phase 2: Profiles, Organisations, Organisation Members & RLS

create table if not exists public.profiles (
  id uuid primary key references auth.users(id) on delete cascade,
  email text,
  full_name text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create table if not exists public.organisations (
  id uuid primary key default gen_random_uuid(),
  name text not null,
  org_type text not null check (org_type in ('EXPORTER', 'IMPORTER', 'BOTH')),
  country_code char(2) not null,
  iec_code text,
  eori_number text,
  created_by uuid not null references public.profiles(id),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create table if not exists public.organisation_members (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  user_id uuid not null references public.profiles(id) on delete cascade,
  role text not null check (role in ('OWNER', 'ADMIN', 'MEMBER', 'VIEWER')),
  created_at timestamptz not null default now(),
  unique (organisation_id, user_id)
);

create index if not exists idx_org_members_user_id on public.organisation_members(user_id);
create index if not exists idx_org_members_org_id on public.organisation_members(organisation_id);

-- Auto-create profile on Supabase Auth user signup
create or replace function public.handle_new_user()
returns trigger
language plpgsql
security definer
set search_path = public
as $$
begin
  insert into public.profiles (id, email, full_name)
  values (
    new.id,
    new.email,
    coalesce(new.raw_user_meta_data ->> 'full_name', '')
  )
  on conflict (id) do nothing;
  return new;
end;
$$;

drop trigger if exists on_auth_user_created on auth.users;
create trigger on_auth_user_created
  after insert on auth.users
  for each row execute procedure public.handle_new_user();

-- Helper function for RLS membership checks
create or replace function public.is_org_member(target_org_id uuid)
returns boolean
language sql
stable
security definer
set search_path = public
as $$
  select exists (
    select 1
    from public.organisation_members m
    where m.organisation_id = target_org_id
      and m.user_id = auth.uid()
  );
$$;

create or replace function public.has_org_role(target_org_id uuid, allowed_roles text[])
returns boolean
language sql
stable
security definer
set search_path = public
as $$
  select exists (
    select 1
    from public.organisation_members m
    where m.organisation_id = target_org_id
      and m.user_id = auth.uid()
      and m.role = any(allowed_roles)
  );
$$;

-- Enable Row Level Security
alter table public.profiles enable row level security;
alter table public.organisations enable row level security;
alter table public.organisation_members enable row level security;

-- Profiles policies
create policy "profiles_select_own"
  on public.profiles for select
  to authenticated
  using (id = auth.uid());

create policy "profiles_update_own"
  on public.profiles for update
  to authenticated
  using (id = auth.uid())
  with check (id = auth.uid());

-- Organisations policies
create policy "organisations_select_member"
  on public.organisations for select
  to authenticated
  using (public.is_org_member(id));

create policy "organisations_insert_authenticated"
  on public.organisations for insert
  to authenticated
  with check (created_by = auth.uid());

create policy "organisations_update_admin"
  on public.organisations for update
  to authenticated
  using (public.has_org_role(id, array['OWNER', 'ADMIN']))
  with check (public.has_org_role(id, array['OWNER', 'ADMIN']));

-- Organisation members policies
create policy "org_members_select_member"
  on public.organisation_members for select
  to authenticated
  using (public.is_org_member(organisation_id));

create policy "org_members_insert_admin_or_bootstrap"
  on public.organisation_members for insert
  to authenticated
  with check (
    public.has_org_role(organisation_id, array['OWNER', 'ADMIN'])
    or (
      user_id = auth.uid()
      and role = 'OWNER'
      and exists (
        select 1 from public.organisations o
        where o.id = organisation_id and o.created_by = auth.uid()
      )
    )
  );

create policy "org_members_update_admin"
  on public.organisation_members for update
  to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN']))
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN']));

create policy "org_members_delete_admin"
  on public.organisation_members for delete
  to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN']));
