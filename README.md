# TradeBridge

**India–EU Cross-Border Trade Workspace**

TradeBridge helps Indian exporters/manufacturers and European importers/sourcing companies prepare, understand, document, and manage international trade—starting with **Textiles, Apparel, and Home Furnishings** on the **India → Germany** corridor.

## Architecture

- **Frontend (`apps/web`)**: Next.js (App Router), React, TypeScript (strict), Tailwind CSS, `@supabase/ssr`
- **Backend (`services/api`)**: Rust (stable), Axum, Tokio, SQLx (PostgreSQL) — modular monolith owning domain logic, tariff/origin/compliance engines, and authorisation
- **Database, Auth & Storage (`supabase/`)**: Supabase PostgreSQL with Row Level Security (RLS), Supabase Auth, and private Storage buckets

## Current Status

**Phase 0 — Repository & Research Foundation** (see [docs/implementation/current-status.md](docs/implementation/current-status.md)).

### Prerequisites (Not Yet Installed in Current Environment)

To proceed to Phase 1, install:
- Node.js (LTS) & npm/pnpm
- Rust (`rustup`, `rustc`, `cargo`)
- Supabase CLI (`supabase`)
- Git

## Setup

1. Copy `.env.example` to `.env` (and frontend/backend env files as configured in Phase 1).
2. Create a Supabase project and populate `SUPABASE_URL`, `NEXT_PUBLIC_SUPABASE_URL`, `NEXT_PUBLIC_SUPABASE_PUBLISHABLE_KEY`, `SUPABASE_SERVICE_ROLE_KEY`, `SUPABASE_JWKS_URL`, and `DATABASE_URL`.
3. Never commit `.env` or expose `SUPABASE_SERVICE_ROLE_KEY` in `NEXT_PUBLIC_*` variables.
