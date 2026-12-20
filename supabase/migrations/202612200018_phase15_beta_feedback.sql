-- Phase 15: Lightweight In-App Beta Feedback

create table if not exists public.beta_feedback (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  user_id uuid not null references auth.users(id) on delete cascade,
  module_name text not null,
  category text not null check (
    category in (
      'CRITICAL_BLOCKER',
      'INCORRECT_TRADE_INFO',
      'WORKFLOW_CONFUSION',
      'MISSING_FEATURE',
      'PERFORMANCE_ISSUE',
      'GENERAL_SUGGESTION'
    )
  ),
  severity text not null default 'MEDIUM' check (
    severity in ('LOW', 'MEDIUM', 'HIGH', 'CRITICAL')
  ),
  description text not null,
  reproduction_steps text,
  resolution_status text not null default 'OPEN' check (
    resolution_status in ('OPEN', 'IN_REVIEW', 'RESOLVED', 'WONT_FIX')
  ),
  created_at timestamptz not null default now()
);

create index if not exists idx_beta_feedback_org
  on public.beta_feedback (organisation_id, created_at desc);

alter table public.beta_feedback enable row level security;

create policy "beta_feedback_select_member_or_admin"
  on public.beta_feedback for select to authenticated
  using (public.is_org_member(organisation_id) or public.is_internal_admin());

create policy "beta_feedback_insert_member"
  on public.beta_feedback for insert to authenticated
  with check (public.is_org_member(organisation_id) and user_id = auth.uid());
