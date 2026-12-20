# Current Status

**Active Phase:** Phases 0–7 Implemented (Next.js build verified; Rust `cargo test` blocked on host by Windows Application Control `os error 4551`)

## Verification Results
- **Frontend (`apps/web`):** `tsc --noEmit` and `npm.cmd run build` **passed** (13 routes compiled cleanly).
- **Backend (`services/api`):** `cargo test --manifest-path services\api\Cargo.toml --offline` failed to execute Cargo build scripts due to **Windows Application Control policy (`os error 4551`)** blocking unsigned `build_script_build.exe` in `Downloads`. Needs to be run in a Dev Drive, Linux/WSL2, or CI runner.

## Implemented Modules
- **Phase 0:** Official FTA/PIB/EU textile compliance research, source register, open questions, and architecture docs.
- **Phase 1:** Next.js App Router (`apps/web`) with `@supabase/ssr` cookie auth & middleware; Rust Axum API (`services/api`) with JWKS JWT verification, `/health`, `/api/v1/me`, and structured tracing.
- **Phase 2:** PostgreSQL migration (`202612200001_organisations.sql`) with RLS, transaction-scoped `begin_authed_tx` in Rust, `/api/v1/organisations` + members, `/login`, `/register`, `/dashboard` shell.
- **Phase 3:** PostgreSQL migration (`202612200002_products.sql`) with RLS, `/api/v1/organisations/:org_id/products` + materials + classifications, `/products` page.
- **Phase 4:** PostgreSQL migration (`202612200003_tariffs.sql`), deterministic tariff engine (`calculate_tariff`) with `DATA_UNAVAILABLE` & `FTA_NOT_YET_APPLICABLE` guards, `/api/v1/tariffs/calculate`, `/trade-intelligence` page.
- **Phase 5:** PostgreSQL migration (`202612200004_origin_compliance.sql`), Chapter 3 origin evaluation (`PENDING_HUMAN_REVIEW`), EU textile compliance checker (`Reg 1007/2011`, `REACH`, `GPSR`, `VerpackG`), `/suppliers` page.
- **Phase 6 & 7:** PostgreSQL migration (`202612200005_documents_and_projects.sql`), private document metadata + MIME/size validation + reviewable `OcrProvider`, trade projects + participants + status transitions, `/documents`, `/projects`, and `/settings` pages.
