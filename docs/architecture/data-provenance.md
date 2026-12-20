# TradeBridge — Data Versioning & Provenance Architecture

**Last Updated:** 2026-12-20

---

## 1. Core Principles

1. **No Silent Overwrites:** Historical tariff schedules, origin rules, and compliance requirements are never mutated in place when a new legal version takes effect. Instead, a new `dataset_versions` record and new versioned row are inserted, and the prior row's `effective_to` / `superseded_by` is updated.
2. **Traceable Calculations:** Every landed-cost calculation (`landed_cost_calculations`), origin assessment (`origin_assessments`), and compliance assessment (`compliance_assessments`) retains its input snapshot, calculation breakdown, `dataset_version_id`, and `official_source_id`.
3. **Explicit Confidence States:** Results distinguish `VERIFIED` / `CONFIRMED`, `ESTIMATED`, `REQUIRES_SOURCE_VERIFICATION`, and `DATA_UNAVAILABLE`.

---

## 2. Schema Entities (Phase 13)

- `public.official_sources`: Central registry of authoritative & explanatory sources (name, authority, category, URL, jurisdiction, country/bloc, dataset identifier, publication/effective/retrieval/verification dates, verification status `UNVERIFIED | VERIFIED | OUTDATED | SUPERSEDED | RETRACTED | UNAVAILABLE`, `superseded_by`).
- `public.dataset_versions`: Immutable versioned snapshots for `TARIFF`, `ORIGIN_RULE`, `COMPLIANCE`, and `CLASSIFICATION` datasets (`version_tag`, `official_source_id`, `effective_from`, `effective_to`, `status`, `imported_by`).
- `public.data_import_jobs` & `public.data_import_errors`: Preview-before-commit CSV/JSON ingestion with row-level validation errors, duplicate/conflict detection, and transaction rollback on commit failure.
- `public.source_check_logs`: Lightweight manual/scheduled source availability & change-detection log (`UNCHANGED`, `CHANGED_NEEDS_REVIEW`, `UNAVAILABLE`, `ERROR`) that flags affected datasets for human review without auto-publishing changes.
- `public.trade_data_audit_log`: Immutable audit trail of source/dataset/record approvals and supersessions.
- `public.internal_admins`: Explicit allowlist of internal TradeBridge data administrators, strictly isolated from customer organisation memberships.
