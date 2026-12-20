# CLAUDE.md — TradeBridge Engineering Guide

## Core Principle
Build only what the current sprint needs. Keep the codebase small. Avoid unnecessary abstractions, dependencies, frameworks, and services.

## Non-Negotiable Rules
1. **Stack**:
   - Frontend: Next.js (App Router), React, TypeScript (strict), Tailwind CSS, shadcn/ui (only where useful), Lucide icons. Server Components by default; Client Components only for interactivity. No separate Next.js API server for business logic.
   - Backend: Rust stable, Axum, Tokio, SQLx, PostgreSQL, Serde, UUID, Chrono, Tracing, Thiserror. Modular monolith. No Diesel/SeaORM/Prisma.
   - Infra: Supabase (PostgreSQL, Auth, Private Storage, RLS). Authoritative migrations in `supabase/migrations/`.
2. **Trade Data Integrity**:
   - Never fabricate tariff rates, HS codes, origin rules, or legal statuses.
   - Tariff calculations must be deterministic (never LLM-computed).
   - Missing tariff data must return `DATA_UNAVAILABLE` (never silently substitute `0`).
   - AI may assist with extraction/research but never independently certifies origin, compliance, or customs determinations.
3. **Security**:
   - Derive user identity strictly from verified Supabase JWTs in Rust.
   - Never rely solely on RLS when using a privileged DB connection; enforce transaction-scoped authorisation (`SET LOCAL` role/claims or explicit membership + project checks).
   - Never expose `SUPABASE_SERVICE_ROLE_KEY` to frontend code.
4. **Anti-Bloat**:
   - No microservices, Kubernetes, Kafka, RabbitMQ, Redis (without proven need), vector DBs, LangChain/LlamaIndex, or duplicate API clients.
   - Every completed module must have tests. Never claim tests passed without running them.


## UI Design System (`apps/web`)
- Use `shadcn/ui` primitives in `apps/web/src/components/ui/` and application patterns in `apps/web/src/components/patterns/` (`PageHeader`, `StatusBadge`, `EmptyState`, `LoadingState`).
- Use semantic CSS variables from `apps/web/src/styles/globals.css` (`--background`, `--card`, `--foreground`, `--muted`, `--border`, `--accent`) and `.tabular-nums` for all numeric/currency columns.
- Never add gradients, glowing borders, decorative charts, or unrequested UI libraries.
- Always wrap data tables in `Table` (`overflow-x-auto`) and keep `AppShell` responsive across desktop and mobile.

## Test Commands & Component Reuse
- **Frontend Typecheck & Build:** `cd apps/web && npm run typecheck && npm run build`
- **Playwright E2E:** `cd apps/web && npm run test:e2e`
- **Rust API Tests (Linux/CI):** `cargo fmt --manifest-path services/api/Cargo.toml -- --check && cargo test --manifest-path services/api/Cargo.toml`
- Always reuse existing `components/ui/*` and `components/patterns/*` before creating any new UI component.
