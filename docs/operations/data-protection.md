# TradeBridge — Privacy & Customer Data Protection

**Last Updated:** 2026-12-20

> [!NOTE]
> This document describes technical controls and operational processes. It does **not** constitute a legal certification of GDPR or regulatory compliance.

---

## 1. Data Inventory & Sensitivity
- **User & Auth Data:** Email, `user_id`, membership role (`OWNER`, `ADMIN`, `MEMBER`, `VIEWER`) managed by Supabase Auth + `organisation_members`.
- **Commercial Data:** Products, supplier declarations, RFQs, quotations, Purchase Orders, shipments, and landed-cost calculations.
- **Private Documents:** Stored in private Supabase Storage bucket `trade-documents`, scoped by `organisation_id`, accessed only via short-lived signed URLs after backend membership verification.

## 2. Retention & Deletion Policy
- **Commercial & Audit Records:** Issued/completed Purchase Orders, shipment milestones, origin/compliance assessments, and `trade_data_audit_log` entries must **not** be hard-deleted automatically, as they serve as commercial and customs audit evidence.
- **Organisation Export:** Organisation Owners/Admins can export CSV reports (`/reports`) and download their documents via authorised signed URLs.
- **Account / Organisation Closure Procedure:**
  1. Verify requestor identity and `OWNER` role.
  2. Export requested commercial records and documents.
  3. Revoke active memberships and invitations.
  4. Delete eligible non-retained storage objects in `trade-documents` and anonymize user PII where legally permissible while preserving immutable commercial transaction references.
