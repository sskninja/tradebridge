-- Phase 10: Notifications, Tasks, Notification Preferences & Idempotent Automation

-- 1. Extend notifications
alter table public.notifications
  add column if not exists notification_type text not null default 'INFO',
  add column if not exists message text not null default '',
  add column if not exists severity text not null default 'INFO'
    check (severity in ('INFO', 'ACTION_REQUIRED', 'WARNING', 'CRITICAL')),
  add column if not exists related_entity_type text,
  add column if not exists related_entity_id uuid,
  add column if not exists action_url text,
  add column if not exists expires_at timestamptz,
  add column if not exists dedupe_key text;

create unique index if not exists idx_notifications_user_dedupe
  on public.notifications (user_id, dedupe_key)
  where dedupe_key is not null;

create index if not exists idx_notifications_user_unread
  on public.notifications (user_id, read_at, created_at desc);

create policy "notifications_update_own"
  on public.notifications for update to authenticated
  using (user_id = auth.uid())
  with check (user_id = auth.uid());

-- 2. Extend tasks
alter table public.tasks
  alter column project_id drop not null;

alter table public.tasks
  drop constraint if exists tasks_status_check;

alter table public.tasks
  add column if not exists description text,
  add column if not exists task_type text not null default 'GENERAL',
  add column if not exists priority text not null default 'NORMAL'
    check (priority in ('LOW', 'NORMAL', 'HIGH', 'URGENT')),
  add column if not exists created_by uuid references public.profiles(id),
  add column if not exists due_at timestamptz,
  add column if not exists related_entity_type text,
  add column if not exists related_entity_id uuid,
  add column if not exists updated_at timestamptz not null default now(),
  add column if not exists completed_at timestamptz,
  add column if not exists archived_at timestamptz,
  add column if not exists dedupe_key text,
  add constraint tasks_status_check check (
    status in ('OPEN', 'IN_PROGRESS', 'BLOCKED', 'COMPLETED', 'CANCELLED')
  );

create unique index if not exists idx_tasks_org_dedupe
  on public.tasks (organisation_id, dedupe_key)
  where dedupe_key is not null;

create policy "tasks_insert_writer"
  on public.tasks for insert to authenticated
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "tasks_update_writer"
  on public.tasks for update to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']))
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

-- 3. Notification preferences (per-user)
create table if not exists public.notification_preferences (
  user_id uuid primary key references public.profiles(id) on delete cascade,
  important_in_app boolean not null default true,
  routine_in_app boolean not null default true,
  email_enabled boolean not null default false,
  task_assignments boolean not null default true,
  shipment_alerts boolean not null default true,
  rfq_quotation_alerts boolean not null default true,
  updated_at timestamptz not null default now()
);

alter table public.notification_preferences enable row level security;

create policy "notif_prefs_select_own" on public.notification_preferences for select to authenticated using (user_id = auth.uid());
create policy "notif_prefs_upsert_own" on public.notification_preferences for all to authenticated using (user_id = auth.uid()) with check (user_id = auth.uid());

-- 4. Scheduled reminder deduplication log
create table if not exists public.scheduled_reminder_runs (
  id uuid primary key default gen_random_uuid(),
  reminder_key text not null unique,
  entity_type text not null,
  entity_id uuid not null,
  generated_at timestamptz not null default now()
);
