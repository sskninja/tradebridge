# System Design

## High-Level Architecture

TradeBridge is a single-repository modular system with three core components:

```text
Browser
  ↓  (HTTPS / SSR cookies)
Next.js App Router (apps/web)
  ↓  (Authenticated REST JSON + Bearer JWT)
Rust Axum Modular Monolith (services/api)
  ↓  (SQLx PostgreSQL over TLS, transaction-scoped auth)
Supabase PostgreSQL + Auth + Private Storage (supabase/)
```

## Component Responsibilities

1. **Frontend (`apps/web`)**:
   - Next.js App Router, React Server Components by default, Client Components only for interactive forms/tables.
   - Tailwind CSS + shadcn/ui (minimal) + Lucide icons.
   - Uses `@supabase/ssr` for cookie-based Auth session management and direct authenticated Supabase Storage signed-URL uploads/downloads.
   - **No separate frontend API server** for business logic.

2. **Backend (`services/api`)**:
   - Rust (stable) + Axum + Tokio + SQLx + PostgreSQL + Serde + UUID + Chrono + Tracing + Thiserror.
   - Owns all domain APIs: organisations, products, tariff calculations, origin assessments, compliance assessments, document metadata, trade projects, and authorisation.
   - Verifies Supabase JWTs via JWKS (`SUPABASE_JWKS_URL`) on every protected request.

3. **Infrastructure (`supabase/`)**:
   - Authoritative SQL migrations in `supabase/migrations/`.
   - Supabase Auth (email/password, verification, password reset).
   - PostgreSQL with Row Level Security (RLS) on all tenant-owned tables.
   - Private Storage buckets for trade documents (no public buckets, no binary blobs in Postgres).
