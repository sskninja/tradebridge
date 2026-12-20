# TradeBridge — Production Readiness Checklist

**Last Updated:** 2026-12-20

| Category | Item | Status | Evidence / Notes | Outstanding Action |
| --- | --- | --- | --- | --- |
| Security | Tenant isolation & RLS (`begin_authed_tx`) | PASS | `services/api/src/db.rs` sets `request.jwt.claims` + `set local role authenticated` on every authed transaction. | None |
| Security | JWT signature, issuer & expiry validation | PASS | `services/api/src/auth/mod.rs` + `e2e_integration.rs` `401` tests. | Verify live JWKS rotation in staging |
| Security | Internal admin isolation | PASS | `public.internal_admins` + `require_internal_admin` guard in `data_governance`. | Seed prod admin `user_id`s |
| Security | Private Storage & short-lived signed URLs | PASS | `trade-documents` bucket; backend membership check before download URL generation. | Verify bucket policies in prod |
| Security | HTTP security headers & CSP | PASS | `apps/web/next.config.ts` (`X-Frame-Options`, `nosniff`, `HSTS`, `CSP`). | Test CSP against prod Supabase domain |
| Security | API body limit (2 MiB) & 30s timeout | PASS | `services/api/src/lib.rs` (`DefaultBodyLimit::max`, `request_id_and_timeout`). | None |
| Reliability | Liveness & DB readiness endpoints | PASS | `GET /health/live`, `GET /health/ready` in `services/api/src/routes/mod.rs`. | Wire into container healthchecks |
| Reliability | PO & shipment event idempotency constraints | PASS | `supabase/migrations/202612200017_phase14_security_integrity_indexes.sql`. | Apply migration to staging/prod |
| Reliability | Automated backups & PITR | NOT VERIFIED | Documented in `docs/operations/backup-and-recovery.md`. | Verify Supabase Pro/PITR & test restore |
| Performance | Tenant-scoped composite indexes | PASS | Added in `202612200017_phase14_security_integrity_indexes.sql`. | Run `EXPLAIN ANALYZE` on staging data |
| Deployment | CI checks (`fmt`, `test`, `typecheck`, `build`) | PASS | `.github/workflows/ci.yml` configured and running on push. | Provision staging/prod hosts |
| Operations | Load & failure testing against staging | NOT VERIFIED | Router/domain failure tests pass in CI; live staging load test pending. | Execute staging load test before launch |
