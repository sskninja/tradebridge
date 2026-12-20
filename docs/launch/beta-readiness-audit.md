# Phase 15 — Beta Launch Readiness Audit

**Date:** 2026-12-20  
**Scope:** Honest assessment of TradeBridge (`apps/web`, `services/api`, `supabase/migrations`, `docs/`) prior to onboarding external beta businesses.

---

## Readiness Classification Summary

| Area | Status | Evidence / Notes | Action Before Onboarding Real Businesses |
| --- | --- | --- | --- |
| Multi-tenant auth, RLS & org isolation | **READY** | Supabase Auth + JWKS verification + `begin_authed_tx` (`request.jwt.claims` + `set local role authenticated`), `internal_admins` separation, `401`/`403` tests. | None in code. |
| Product Master, RFQs, Quotes, POs & Shipments | **READY** | End-to-end Buyer & Supplier workflows unified in `/projects/[id]`, PO idempotency & shipment milestone deduplication constraints (`0017`). | Test with 2–3 beta buyer/supplier pairs. |
| Private Document Vault (`trade-documents`) | **READY WITH LIMITATIONS** | Private Supabase Storage bucket, signed URLs, MIME/size checks. Malware scanning is not integrated (interface-only). | Disclose beta scope; do not claim automated malware scanning. |
| Tariff, Origin & Compliance Engines | **READY WITH LIMITATIONS** | Deterministic safeguards prevent `0%` rate fabrication and require human review. Initial 12 CN8 headings are flagged `REQUIRES_SOURCE_VERIFICATION` pending live TARIC/Annex 2-A lookup. | Clearly communicate that rates/assessments are preliminary and not customs rulings. |
| Public Website & Progressive Onboarding | **READY** | Upgraded in Phase 15 with Exporter/Importer workflows, explicit disclaimers, and progressive onboarding paths. | Keep marketing claims factual. |
| Beta Feedback & Activation Metrics | **READY** | In-app `/feedback` submission (`beta_feedback` table) + privacy-conscious activation/workflow metrics in `analytics`. | Monitor daily during beta. |
| Hosting, Staging/Prod DB & Backups | **NOT READY / BLOCKED (Manual Infra)** | Local Windows Rust execution blocked by Smart App Control (`os error 4551`); production Rust API host, Supabase Pro PITR backup verification, and staging load test require manual dashboard provisioning. | Provision staging/prod hosts, apply 17 migrations, verify backups, and run staging smoke test before inviting external beta users. |
