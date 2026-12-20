# TradeBridge — Backup and Recovery Strategy

**Last Updated:** 2026-12-20

> [!IMPORTANT]
> Automated daily backups and Point-in-Time Recovery (PITR) on Supabase depend on the active Supabase billing plan. Do **not** assume backups or PITR are enabled without verifying the Supabase Dashboard (`Settings -> Database -> Backups`).

---

## 1. Database Backup Configuration
- **Authoritative Migration History:** `supabase/migrations/` (17 sequential SQL files, `0001`–`0017`). Schema can be reconstructed cleanly via `supabase db push`.
- **Supabase Plan Verification Required:**
  - Free tier: No automated daily backups or PITR; manual `pg_dump` exports are required before schema changes or onboarding customers.
  - Pro / Enterprise tier: Daily logical backups and optional PITR must be verified in the Supabase Dashboard.
- **Logical Export Command (Manual Pre-Release Snapshot):**
  ```bash
  pg_dump "$DATABASE_URL" --format=custom --no-owner --no-acl -f tradebridge_backup_$(date +%Y%m%d).dump
  ```

## 2. Storage Backup Considerations (`trade-documents`)
- Supabase Storage objects in the private `trade-documents` bucket are **not** included in `pg_dump`.
- Commercial documents (invoices, packing lists, test reports, declarations) require periodic object-level replication or export to cold archive storage before production onboarding.

## 3. Recovery Objectives (Target vs. Current)
- **Target RPO:** <= 24 hours (daily backup) or <= 5 minutes (with PITR enabled on Pro+).
- **Target RTO:** <= 2 hours (restore database + re-point API `DATABASE_URL`).
- **Current Limitation:** Live restore testing against a staging Supabase project has not been executed in this local workspace.
