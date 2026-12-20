# TradeBridge

**India–EU Cross-Border Trade Workspace**

TradeBridge helps Indian exporters/manufacturers and European importers/sourcing companies prepare, understand, document, and manage international trade—starting with **Textiles, Apparel, and Home Furnishings** on the **India → Germany** corridor.

## Architecture

- **Frontend (`apps/web`)**: Next.js (App Router), React, TypeScript (strict), Tailwind CSS (with light/dark theme), `@supabase/ssr`
- **Backend (`services/api`)**: Rust (stable), Axum, Tokio, SQLx (PostgreSQL) — modular monolith owning domain logic, tariff/origin/compliance engines, and authorisation
- **Database, Auth & Storage (`supabase/`)**: Supabase PostgreSQL with Row Level Security (RLS), Supabase Auth, and private Storage bucket (`trade-documents`)

## Current Status

**Phases 0–12 Complete** (see [docs/implementation/current-status.md](docs/implementation/current-status.md) and [docs/implementation/phase-12-integration-report.md](docs/implementation/phase-12-integration-report.md)).

## Setup & Verification

1. Copy `.env.example` to `.env` and `apps/web/.env.local` with your Supabase project credentials (`NEXT_PUBLIC_SUPABASE_URL`, `NEXT_PUBLIC_SUPABASE_PUBLISHABLE_KEY`, `SUPABASE_SERVICE_ROLE_KEY`, `SUPABASE_JWKS_URL`, `DATABASE_URL`).
2. Never commit `.env` or expose `SUPABASE_SERVICE_ROLE_KEY` in `NEXT_PUBLIC_*` variables.
3. Apply migrations in `supabase/migrations/` (`supabase db push`).
4. Frontend:
   ```bash
   cd apps/web
   npm install
   npm run typecheck
   npm run build
   npm run start
   ```
5. Backend (Linux/macOS/CI):
   ```bash
   cargo test --manifest-path services/api/Cargo.toml
   cargo run --manifest-path services/api/Cargo.toml
   ```
