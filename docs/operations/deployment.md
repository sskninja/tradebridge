# TradeBridge — Deployment Architecture & Environment Separation

**Last Updated:** 2026-12-20

---

## 1. Architecture Overview
- **Frontend (`apps/web`):** Next.js 15 App Router (Node.js 22 / Vercel or containerized Node host).
- **Backend (`services/api`):** Rust Axum binary (`cargo build --release`) deployed on a Linux container host (e.g., Fly.io, Railway, Render, or Cloud Run) with `/health/live` and `/health/ready` probes.
- **Database, Auth & Storage:** Supabase PostgreSQL (with RLS), Supabase Auth (JWKS), and private Storage bucket `trade-documents`.

## 2. Environment Separation
Maintain **separate** Supabase projects, `DATABASE_URL`, `SUPABASE_SERVICE_ROLE_KEY`, `SCHEDULER_SECRET`, and `CORS_ALLOWED_ORIGINS` for:
1. `local` (`http://localhost:3000`, `http://localhost:8080`)
2. `staging` (dedicated staging Supabase project + staging API/Web URLs)
3. `production` (dedicated production Supabase project + HTTPS origins only)

## 3. Manual Pre-Production Steps
1. Create staging and production Supabase projects and apply all 17 migrations (`supabase db push`).
2. Create private Storage bucket `trade-documents` in each environment.
3. Configure `CORS_ALLOWED_ORIGINS` on the Rust API to the exact frontend origin(s) (never `*`).
4. Set `EXPOSE_DEV_INVITE_LINK=false` and a strong random `SCHEDULER_SECRET` in staging/production.
5. Seed `public.internal_admins` with only authorised TradeBridge data administrators.
6. Verify Supabase Auth email confirmation and password reset redirect URLs.
