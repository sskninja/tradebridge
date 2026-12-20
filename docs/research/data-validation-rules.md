# TradeBridge — Data Validation Rules

**Scope:** Validation rules enforced by the Phase 13 data ingestion and governance pipeline (`services/api/src/modules/data_governance/`).

---

## 1. Classification Code Validation

- **HS6 (`HS`)**: Exactly 6 ASCII digits (`^[0-9]{6}$`).
- **Indian ITC-HS (`ITC_HS`)**: Exactly 8 ASCII digits (`^[0-9]{8}$`).
- **EU Combined Nomenclature (`EU_CN`)**: Exactly 8 ASCII digits (`^[0-9]{8}$`).
- **EU TARIC (`EU_TARIC`)**: Exactly 10 ASCII digits (`^[0-9]{10}$`).
- **Cross-system rule**: Never silently convert `ITC_HS` to `EU_CN` or `EU_TARIC`. Mappings beyond 6-digit HS6 must be explicitly flagged as `SUGGESTED_MAPPING` or `VERIFIED_MAPPING` with a reviewer.

---

## 2. Tariff Record Validation

- **Required fields**: `classification_system`, `classification_code`, `origin_country` (ISO-3166-1 alpha-2), `destination_country`, `rate_type`, `verification_status`, `source_reference` (`official_source_id`).
- **Effective dates**: `effective_from` is required for active tariffs; if `effective_to` is present, `effective_to >= effective_from` is enforced.
- **Duty types**:
  - `AD_VALOREM` / `MFN` / `PREFERENTIAL`: Non-negative basis points (`0..=100000`) or percentage.
  - `SPECIFIC`, `COMPOUND`, `MIXED`, `QUOTA_DEPENDENT`: Allowed in storage with explicit `rate_unit` / `currency_code`, but automated landed-cost calculation must return `UNSUPPORTED_DUTY_TYPE` / `REQUIRES_REVIEW` rather than approximating as simple percentage.
- **Missing data rule**: Missing MFN or preferential rates must never be coerced to `0`.

---

## 3. Source & Date Separation Rules

Every `official_sources` record tracks four distinct timestamps/dates that must never be conflated:
1. `publication_date`: When the authority published the document/notice.
2. `effective_from` / `effective_to`: When the legal rule/rate takes legal effect.
3. `retrieved_at`: When TradeBridge retrieved or imported the record.
4. `last_verified_at`: When an authorised reviewer last verified the source.

---

## 4. Import Pipeline Validation

- Supported formats: `CSV`, `JSON`.
- Every import creates a `data_import_jobs` record (`PREVIEWED` → `COMMITTED` / `FAILED` / `REJECTED`).
- Duplicate detection checks `(classification_system, classification_code, origin_country, destination_country, rate_type, effective_from)` against existing active records and within the same batch.
- Invalid rows are persisted in `data_import_errors` with row number, field name, and error message, and are never silently imported.
