-- Fix INSERT ... RETURNING on public.organisations under RLS and backfill missing profiles

-- 1. Backfill any auth.users missing from public.profiles
insert into public.profiles (id, email)
select id, email from auth.users
on conflict (id) do nothing;

-- 2. Allow authenticated users to upsert their own profile row if needed
drop policy if exists "profiles_insert_own" on public.profiles;
create policy "profiles_insert_own"
  on public.profiles for insert
  to authenticated
  with check (id = auth.uid());

-- 3. Allow creator to see newly inserted organisation in INSERT ... RETURNING
drop policy if exists "organisations_select_member" on public.organisations;
create policy "organisations_select_member"
  on public.organisations for select
  to authenticated
  using (public.is_org_member(id) or created_by = auth.uid());
