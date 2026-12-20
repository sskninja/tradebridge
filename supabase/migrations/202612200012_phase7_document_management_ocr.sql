-- Phase 7: Document Management, Immutable Versioning & Reviewable OCR Extractions

-- 1. Extend documents table
alter table public.documents
  drop constraint if exists documents_category_check;

alter table public.documents
  alter column category drop not null;

alter table public.documents
  add column if not exists original_filename text,
  add column if not exists display_name text,
  add column if not exists document_type text not null default 'OTHER'
    check (
      document_type in (
        'COMMERCIAL_INVOICE',
        'PROFORMA_INVOICE',
        'PACKING_LIST',
        'PURCHASE_ORDER',
        'BILL_OF_LADING',
        'AIR_WAYBILL',
        'CERTIFICATE_OF_ORIGIN',
        'SUPPLIER_DECLARATION',
        'PRODUCT_SPECIFICATION',
        'TEST_REPORT',
        'CUSTOMS_DECLARATION',
        'OTHER'
      )
    ),
  add column if not exists checksum text,
  add column if not exists storage_bucket text not null default 'trade-documents',
  add column if not exists current_version_id uuid,
  add column if not exists processing_status text not null default 'UPLOADED'
    check (
      processing_status in (
        'UPLOADED',
        'EXTRACTION_NOT_CONFIGURED',
        'EXTRACTION_PENDING',
        'EXTRACTED_PENDING_REVIEW',
        'REVIEWED',
        'FAILED'
      )
    ),
  add column if not exists updated_at timestamptz not null default now(),
  add column if not exists archived_at timestamptz;

update public.documents
set original_filename = filename,
    display_name = filename
where original_filename is null;

create index if not exists idx_documents_org_type on public.documents(organisation_id, document_type);
create index if not exists idx_documents_org_status on public.documents(organisation_id, processing_status);

-- 2. Extend document_versions for immutable versioning
alter table public.document_versions
  add column if not exists checksum text,
  add column if not exists file_size_bytes bigint,
  add column if not exists mime_type text;

create policy "documents_update_writer"
  on public.documents for update to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']))
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "doc_versions_insert_writer"
  on public.document_versions for insert to authenticated
  with check (
    exists (
      select 1 from public.documents d
      where d.id = document_id
        and public.has_org_role(d.organisation_id, array['OWNER', 'ADMIN', 'MEMBER'])
    )
  );

-- 3. Create document_extractions
create table if not exists public.document_extractions (
  id uuid primary key default gen_random_uuid(),
  organisation_id uuid not null references public.organisations(id) on delete cascade,
  document_id uuid not null references public.documents(id) on delete cascade,
  version_id uuid not null references public.document_versions(id) on delete cascade,
  provider_name text not null,
  extraction_status text not null check (
    extraction_status in ('NOT_CONFIGURED', 'PENDING', 'COMPLETED', 'FAILED')
  ),
  extracted_fields jsonb not null default '{}'::jsonb,
  user_corrections jsonb not null default '{}'::jsonb,
  review_status text not null default 'PENDING_REVIEW'
    check (review_status in ('PENDING_REVIEW', 'ACCEPTED', 'REJECTED')),
  reviewed_by uuid references public.profiles(id),
  reviewed_at timestamptz,
  error_message text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create index if not exists idx_doc_extractions_doc on public.document_extractions(document_id, created_at desc);
alter table public.document_extractions enable row level security;

create policy "doc_extractions_select_member"
  on public.document_extractions for select to authenticated
  using (public.is_org_member(organisation_id));

create policy "doc_extractions_insert_writer"
  on public.document_extractions for insert to authenticated
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));

create policy "doc_extractions_update_writer"
  on public.document_extractions for update to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']))
  with check (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));
