# Phase 13 — Existing Trade Data Architecture Audit

**Date:** 2026-12-20  
**Scope:** Audit of Supabase migrations (`0001`–`0015`), Rust backend modules (`services/api`), and research docs (`docs/research/`) prior to Phase 13 implementation.

---

## 1. Existing Data Structures

| Table | Migration | Purpose | Gaps / Risks |
| --- | --- | --- | --- |
| `public.source_documents` | `0003` | Stores FTA text/FAQ/Council treaty links (`title`, `authority`, `url`, `publication_date`, `retrieved_at`, `verification_status`). | Lacks `effective_from`, `effective_to`, `version`, `superseded_by`, `dataset_identifier`, `source_format`, and `owner_role`. |
| `public.tariff_sources` | `0009` | Separate source table for tariff schedules/measures. | Duplicates `source_documents`; lacks `verification_status`, `effective_from`, `publication_date`, and supersession links. |
| `public.compliance_sources` | `0011` | Separate source table for EU compliance legislation. | Duplicates `source_documents` & `tariff_sources`; no unified monitoring or change-detection log. |
| `public.fta_status_versions` & `public.trade_agreements` | `0003`, `0009` | Tracks FTA legal status (`SIGNED`, `IN_FORCE`, etc.) with effective dates. | Two parallel agreement status tables exist; both must stay synchronized and never infer `IN_FORCE` from `SIGNED`. |
| `public.tariff_records` | `0003`, `0009` | Stores corridor/CN/ITC-HS/TARIC tariff rates (`mfn_rate_bps`, `fta_rate_bps`, `rate_type`, `verification_status`). | Lacks `dataset_version_id`, `official_source_id`, `superseded_by`, and explicit `UNSUPPORTED_DUTY_TYPE` / import batch provenance. |
| `public.origin_rules` | `0004`, `0010` | Stores Chapter 3 / Annex 3-B origin rules. | Lacks `dataset_version_id`, `official_source_id`, `superseded_by`, and structured cumulation/tolerance verification flags. |
| `public.compliance_requirements` | `0004`, `0011` | Stores EU textile/chemical/safety/packaging rules. | Lacks `dataset_version_id`, `official_source_id`, and supersession history. |
| `public.product_classifications` | `0002`, `0008` | Stores `itc_hs_code` and `eu_cn_code` with `CANDIDATE`/`CONFIRMED`/`REJECTED`. | Lacks explicit `suggested_mapping` vs `verified_mapping` provenance and `official_source_id`. |

---

## 2. Existing Official Sources & Coverage Gaps

### Present in `202612200006_seed_official_sources.sql` & `docs/research/`:
- European Commission DG Trade — EU-India FTA Published Texts & Annexes (`2026-12-16`)
- Press Information Bureau (PIB) — India-EU FTA FAQ (`2026-12-16`)
- Council of the European Union — Treaty Record ID `2026023` (`2026-12-16`)

### Missing from the Central Source Registry:
1. **EU TARIC & Access2Markets** (Third-country MFN duties, preferential duties, quotas, suspensions, anti-dumping).
2. **DGFT / CBIC / Indian Trade Portal** & **DGFT API Press Release (`PRID=2307462`)** (verification of actual API availability & auth requirements).
3. **EUR-Lex & ECHA Authoritative Compliance Texts**:
   - Regulation (EU) No 1007/2011 (Textile fibre names and labelling)
   - Regulation (EC) No 1907/2006 (REACH)
   - Regulation (EU) 2023/988 (General Product Safety Regulation — GPSR)
   - Regulation (EU) 2025/40 (Packaging and Packaging Waste Regulation — PPWR)

---

## 3. Data Quality Risks Identified

1. **Fragmented Source Tables:** Tariff, FTA, and Compliance modules point to three separate source tables (`source_documents`, `tariff_sources`, `compliance_sources`) with inconsistent status enums.
2. **No Dataset Versioning or Import Pipeline:** No `dataset_versions` or `data_import_jobs` tables exist to preview CSV/JSON imports, detect duplicates/conflicts, or trace which dataset version produced a historical calculation.
3. **No Internal Admin Separation:** Ordinary authenticated users have `SELECT` policies, but there is no `internal_admins` authorization layer separating internal data curation from customer organisations.
4. **Placeholder / Unverified Rates Risk:** Initial representative textile headings (10–20 products) must be explicitly marked `CONFIRMED` only for verified MFN/heading metadata and `REQUIRES_SOURCE_VERIFICATION` / `DATA_UNAVAILABLE` for unverified FTA preferential concessions.
