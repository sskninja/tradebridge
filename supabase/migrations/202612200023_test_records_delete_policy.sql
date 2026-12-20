-- Allow organisation writers (OWNER, ADMIN, MEMBER) to delete test records

drop policy if exists "test_records_delete_writer" on public.product_test_records;
create policy "test_records_delete_writer"
  on public.product_test_records for delete to authenticated
  using (public.has_org_role(organisation_id, array['OWNER', 'ADMIN', 'MEMBER']));
