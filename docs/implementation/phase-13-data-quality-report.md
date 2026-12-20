# Phase 13 — Official Trade Data, Data Quality & Source Management Report

**Date:** 2026-12-20  
**Status:** Complete

## 1. Existing Architecture Audit
See [phase-13-data-audit.md](file:///c:/Users/saura/Downloads/eu_dock/docs/implementation/phase-13-data-audit.md). Identified fragmented source tables (`source_documents`, `tariff_sources`, `compliance_sources`), missing dataset versioning, missing controlled CSV/JSON import preview/commit, and missing internal admin isolation.

## 2. Official Sources Investigated & Integrated
See [official-data-sources.md](file:///c:/Users/saura/Downloads/eu_dock/docs/research/official-data-sources.md).
- **Integrated into `public.official_sources`:**
  - EC DG Trade EU-India FTA Published Texts & Annexes (`VERIFIED`)
  - EU Council Treaty Record ID `2026023` (`VERIFIED`)
  - PIB India-EU FTA FAQ (`VERIFIED` as explanatory only)
  - EU TARIC (`UNVERIFIED` pending per-CN10 lookup)
  - EU Access2Markets (`VERIFIED`)
  - EU Rules of Origin Quick Guide (`VERIFIED` as explanatory only)
  - DGFT API Announcement `PRID=2307462` (`UNVERIFIED` — API onboarding/auth not assumed public)
  - EUR-Lex Reg (EU) 1007/2011, ECHA REACH 1907/2006, EUR-Lex GPSR 2023/988, EUR-Lex PPWR 2025/40 (`VERIFIED`).

## 3. Data Structures, Versioning & Provenance Added
- Migration `supabase/migrations/202612200016_phase13_source_registry_and_provenance.sql`:
  - `public.internal_admins` + `public.is_internal_admin()`
  - `public.official_sources` (separating `publication_date`, `effective_from`/`effective_to`, `retrieved_at`, `last_verified_at`, plus `superseded_by`)
  - `public.dataset_versions`, `public.data_import_jobs`, `public.data_import_errors`, `public.source_check_logs`, `public.trade_data_audit_log`
  - Added `official_source_id`, `dataset_version_id`, and `superseded_by` to `tariff_records`, `origin_rules`, `compliance_requirements`, and provenance links to assessments.
- See [data-provenance.md](file:///c:/Users/saura/Downloads/eu_dock/docs/architecture/data-provenance.md) and [data-validation-rules.md](file:///c:/Users/saura/Downloads/eu_dock/docs/research/data-validation-rules.md).

## 4. Initial Dataset Coverage & Limitations
- Seeded 12 representative textile/apparel CN8 headings (`61091000`, `61099020`, `62052000`, `62063000`, `62034231`, `62046231`, `63022100`, `63023100`, `63026000`, `52081216`, `62141000`, `61102091`) under `EU-IN-TEXTILES-2026.1-SEED`, explicitly flagged `REQUIRES_SOURCE_VERIFICATION` until per-line TARIC MFN and Annex 2-A preferential rates are verified.
- No preferential rates were fabricated or coerced to `0%`.

## 5. Import Pipeline, Internal Admin & UX
- Rust module `services/api/src/modules/data_governance/` (`validation.rs`, `mod.rs`) implements CSV/JSON preview-before-commit, duplicate/conflict/date/code validation, and `internal_admins`-gated endpoints (`/v1/internal/data-admin/...`).
- Frontend adds `/data-governance` (`apps/web/src/app/(workspace)/data-governance/page.tsx`) and `<SourceProvenancePanel />` on `/trade-intelligence`.

## 6. Verification & Known Gaps
- Frontend `tsc --noEmit` and `next build` verified cleanly.
- Rust `cargo test` runs on GitHub Actions CI (`ubuntu-latest`); local Windows execution in `Downloads` is blocked by Windows Smart App Control (`os error 4551`).
- Live TARIC/Annex 2-A per-CN8 duty rates and DGFT API credentials remain pending external verification.
