-- Phase 2 Upgrade: Organisations, Active Memberships, Invitations, Last-Owner Trigger, Audit Events & RLS

-- 1. Extend organisations table
alter table public.organisations
  add column if not exists slug text,
  add column if not exists legal_name text,
  add column if not exists business_email text,
  add column if not exists website text,
  add column if not exists archived_at timestamptz;

-- Backfill slug for any existing rows
update public.organisations
set slug = lower(regexp_replace(name, '[^a-zA-Z0-9]+', '-', 'g')) || '-' || substr(id::text, 1, 8)
where slug is null;

alter table public.organisations
  alter column slug set not null;

do $$
begin
  if not exists (
    select 1 from pg_constraint where conname = 'organisations_slug_key'
  ) then
    alter table public.organisations add constraint organisations_slug_key unique (slug);
  end if;
end $$;

-- Update org_type constraint to support full Phase 2 organisation types
alter table public.organisations drop constraint if exists organisations_org_type_check;
alter table public.organisations
  add constraint organisations_org_type_check
  check (org_type in ('EXPORTER', 'IMPORTER', 'BOTH', 'MANUFACTURER', 'TRADING_COMPANY', 'LOGISTICS_PROVIDER', 'OTHER'));

-- 2. Extend organisation_members with status and joined_at
alter table public.organisation_members
  add column if not exists status text not null default 'ACTIVE' check (status in ('ACTIVE', 'SUSPENDED')),
  add column if not exists joined_at timestamptz not null default now();

-- 3. Atomic Last-Active-OWNER protection trigger (prevents concurrent removal/demotion/suspension)
create or replace function public.enforce_last_active_owner()
returns trigger
language plpgsql
security definer
set search_path = public
as $$
declare
  remaining_owners integer;
begin
  if (tg_op = 'DELETE' and old.role = 'OWNER' and old.status = 'ACTIVE')
     or (tg_op = 'UPDATE' and old.role = 'OWNER' and old.status = 'ACTIVE' and (new.role <> 'OWNER' or new.status <> 'ACTIVE')) then
    -- Lock the parent organisation row to serialize concurrent owner mutations
    perform 1 from public.organisations where id = old.organisation_id for update;

    select count(*) into remaining_owners
    from public.organisation_members
    where organisation_id = old.organisation_id
      and id <> old.id
      and role = 'OWNER'
      and status = 'ACTIVE';

    if remaining_owners < 1 then
      raise exception 'LAST_ACTIVE_OWNER: an organisation must retain at least one active OWNER';
    end if;
  end if;

  if tg_op = 'DELETE' then
    return old;
  end if;
  return new;
end;
$$;

drop trigger if exists trg_enforce_last_active_owner on public.organisation_members;
create trigger trg_enforce_last_active_owner
  before update or delete on public.organisation_members
  for each row execute procedure public.enforce_last_active_owner();

-- 4. Organisation Invitations table
create table if not exists public.organisation_invitations (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  email text not null,
  role text not null check (role in ('OWNER', 'ADMIN', 'MEMBER', 'VIEWER')),
  token_hash text not null unique,
  invited_by uuid not null references public.profiles(id),
  expires_at timestamptz not null,
  accepted_at timestamptz,
  revoked_at timestamptz,
  created_at timestamptz not null default now()
);

create index if not exists idx_org_invitations_org_id on public.organisation_invitations(organisation_id);
create unique index if not exists idx_org_invitations_active_email
  on public.organisation_invitations (organisation_id, lower(email))
  where accepted_at is null and revoked_at is null;

-- 5. Extend audit_events for Phase 2 organisation administration
alter table public.audit_events
  add column if not exists event_type text,
  add column if not exists target_user_id uuid references public.profiles(id);

-- 6. Tighten security-definer RLS helpers to require ACTIVE membership & restrict execution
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
    inner join public.organisations o on o.id = m.organisation_id
    where m.organisation_id = target_org_id
      and m.user_id = auth.uid()
      and m.status = 'ACTIVE'
      and o.archived_at is null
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
    inner join public.organisations o on o.id = m.organisation_id
    where m.organisation_id = target_org_id
      and m.user_id = auth.uid()
      and m.status = 'ACTIVE'
      and m.role = any(allowed_roles)
      and o.archived_at is null
  );
$$;

revoke all on function public.is_org_member(uuid) from public;
grant execute on function public.is_org_member(uuid) to authenticated;

revoke all on function public.has_org_role(uuid, text[]) from public;
grant execute on function public.has_org_role(uuid, text[]) to authenticated;

-- 7. RLS on organisation_invitations & organisations delete policy
alter table public.organisation_invitations enable row level security;

create policy "org_invitations_select_admin"
  on public.organisation_invitations for select to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN']));

create policy "org_invitations_insert_admin"
  on public.organisation_invitations for insert to authenticated
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN']));

create policy "org_invitations_update_admin"
  on public.organisation_invitations for update to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN']))
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN']));

create policy "organisations_delete_owner"
  on public.organisations for delete to authenticated
  using (public.has_org_role(id, array['OWNER']));

create policy "audit_events_insert_org_member"
  on public.audit_events for insert to authenticated
  with check (public.is_org_member(organisation_id) and actor_user_id = auth.uid());
