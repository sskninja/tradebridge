# Phase 14 — Production Readiness & Security Audit

**Date:** 2026-12-20  
**Scope:** Complete audit of `apps/web` (Next.js), `services/api` (Rust Axum), `supabase/migrations` (PostgreSQL + RLS + Storage), `.github/workflows/ci.yml`, and `.env.example`.

---

## Audit Findings

| ID | Severity | Module | Issue Description | Potential Impact | Recommended Fix | Status |
| --- | --- | --- | --- | --- | --- | --- |
| AUD-01 | High | `apps/web/next.config.ts` | Missing HTTP security headers (`X-Frame-Options`, `X-Content-Type-Options`, `Referrer-Policy`, `Permissions-Policy`, `Strict-Transport-Security`, `Content-Security-Policy`). | Clickjacking, MIME sniffing, or unintended framing/script injection. | Add `headers()` in `next.config.ts` with strict security headers and Supabase-compatible CSP. | Resolved in Phase 14 |
| AUD-02 | High | `services/api/src/lib.rs` | No global request body size limit (`DefaultBodyLimit`) or HTTP request timeout (`TimeoutLayer`). | Large payloads or slowloris/hung requests can exhaust memory or worker connections. | Add `DefaultBodyLimit::max(2 * 1024 * 1024)` (2 MiB) and 30s request timeout middleware. | Resolved in Phase 14 |
| AUD-03 | Medium | `services/api/src/routes/mod.rs` | Single `/health` endpoint without separate liveness (`/health/live`) and DB-aware readiness (`/health/ready`) probes. | Load balancers cannot distinguish process liveness from database connectivity. | Add `/health/live` (`200 OK`) and `/health/ready` (`SELECT 1` DB check returning `503` if DB unavailable, without leaking DB details). | Resolved in Phase 14 |
| AUD-04 | Medium | `supabase/migrations/` | Repeated PO creation or shipment milestone requests lack explicit idempotency/dedup indexes on high-volume tenant tables. | Duplicate records on client retry; slower tenant queries as volume grows. | Add Phase 14 migration `202612200017_phase14_security_integrity_indexes.sql` with `idempotency_key` unique constraints and tenant-scoped indexes. | Resolved in Phase 14 |
| AUD-05 | Medium | `.github/workflows/ci.yml` | CI runs `cargo test` and `npm run build` but lacks `cargo fmt --check` and migration/env checks. | Unformatted Rust code or accidental `.env` secret exposure could slip into `main`. | Add `cargo fmt --check` and `npm audit --audit-level=high` (advisory) to CI. | Resolved in Phase 14 |
| AUD-06 | Low | `docs/operations/` | Missing operational runbooks for backup/recovery, data protection, deployment, and production-readiness sign-off. | Unclear RPO/RTO, deletion/retention rules, and manual deployment prerequisites. | Create `backup-and-recovery.md`, `data-protection.md`, `deployment.md`, and `production-readiness-checklist.md`. | Resolved in Phase 14 |

---

## Verified Existing Controls (Confirmed During Audit)

- **RLS + Privileged Pool Protection (`services/api/src/db.rs`):** Every authenticated query runs inside `begin_authed_tx`, which sets `request.jwt.claims` and `set local role authenticated`, preventing accidental RLS bypass.
- **Error Sanitization (`services/api/src/error.rs`):** `AppError::Database` and `AppError::Internal` log full details server-side via `tracing::error!` and return generic `"internal database error"` / `"internal server error"` JSON to clients.
- **JWT Verification (`services/api/src/auth/mod.rs`):** Validates signature against Supabase JWKS, issuer, and expiration (`exp`), rejecting missing or invalid tokens with `401 Unauthorized`.
- **Internal Admin Separation (`202612200016` + `data_governance`):** `public.internal_admins` is strictly isolated from customer organisation memberships.
- **Frontend Secrets:** No `SUPABASE_SERVICE_ROLE_KEY` or private secrets are referenced in `NEXT_PUBLIC_*` variables.
