-- Add product_id link to public.documents and RLS policies for private trade-documents Storage bucket

alter table public.documents
  add column if not exists product_id uuid references public.products(id) on delete set null;

create index if not exists idx_documents_product_id
  on public.documents (product_id)
  where product_id is not null;

-- Storage RLS for private `trade-documents` bucket (first path segment is organisation_id)
drop policy if exists "trade_documents_storage_select" on storage.objects;
create policy "trade_documents_storage_select"
  on storage.objects for select to authenticated
  using (
    bucket_id = 'trade-documents'
    and public.is_org_member(((storage.foldername(name))[1])::uuid)
  );

drop policy if exists "trade_documents_storage_insert" on storage.objects;
create policy "trade_documents_storage_insert"
  on storage.objects for insert to authenticated
  with check (
    bucket_id = 'trade-documents'
    and public.has_org_role(((storage.foldername(name))[1])::uuid, array['OWNER', 'ADMIN', 'MEMBER'])
  );

drop policy if exists "trade_documents_storage_update" on storage.objects;
create policy "trade_documents_storage_update"
  on storage.objects for update to authenticated
  using (
    bucket_id = 'trade-documents'
    and public.has_org_role(((storage.foldername(name))[1])::uuid, array['OWNER', 'ADMIN', 'MEMBER'])
  );

drop policy if exists "trade_documents_storage_delete" on storage.objects;
create policy "trade_documents_storage_delete"
  on storage.objects for delete to authenticated
  using (
    bucket_id = 'trade-documents'
    and public.has_org_role(((storage.foldername(name))[1])::uuid, array['OWNER', 'ADMIN'])
  );
