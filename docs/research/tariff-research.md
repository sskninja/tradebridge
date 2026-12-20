# Tariff Research — Textiles, Apparel & Home Furnishings (India → EU)

**Last Updated:** 2026-12-20  
**Sources:** `SRC-001`, `SRC-002`, `SRC-004` (EU TARIC), `SRC-005` (Access2Markets)

## 1. Core Tariff Engine Rules

1. **No 6-digit = 8-digit assumption:** An Indian 8-digit ITC-HS code and an EU 8-digit CN / 10-digit TARIC code share only the 6-digit WCO HS root (and even subheadings require verification against national tariff schedules).
2. **Deterministic calculation only:** Tariff calculations are strictly deterministic from versioned `tariff_records` and `tariff_staging_rules`. Never use an LLM to compute duties.
3. **Missing data rule:** If a verified rate for a given CN8 / ITC-HS code and shipment date is not in the database, return `DATA_UNAVAILABLE`. Never silently substitute `0%`.
4. **Legal application rule:** Until the official entry-into-force / provisional-application effective date is verified and active for the intended shipment date, FTA preferential calculations must return `FTA_NOT_YET_APPLICABLE` alongside the verified MFN rate.

## 2. Initial Target Product Scope (10–20 Textile & Apparel Codes)

The following high-volume India → Germany textile, apparel, and home furnishing categories are selected for Phase 4 data ingestion. **Exact CN8/ITC-HS codes, MFN rates, and Annex 2-A1 staging lines are intentionally left unpopulated until retrieved directly from EU TARIC (`SRC-004`) and FTA Annex 2-A (`SRC-001`).**

| # | Category | HS Chapter / Heading (6-digit root to verify) | MFN Rate (EU TARIC) | FTA Rate & Staging (Annex 2-A1) | Verification Status |
|---|---|---|---|---|---|
| 1 | Men's/boys' cotton T-shirts, knitted | `6109.10` | `PENDING_TARIC_VERIFICATION` | `PENDING_ANNEX_2A1_VERIFICATION` (PIB indicates 0% at EIF) | Unverified |
| 2 | Women's/girls' cotton blouses/shirts, knitted | `6106.10` | `PENDING_TARIC_VERIFICATION` | `PENDING_ANNEX_2A1_VERIFICATION` | Unverified |
| 3 | Men's/boys' cotton trousers/jeans, woven | `6203.42` | `PENDING_TARIC_VERIFICATION` | `PENDING_ANNEX_2A1_VERIFICATION` | Unverified |
| 4 | Women's/girls' cotton trousers, woven | `6204.62` | `PENDING_TARIC_VERIFICATION` | `PENDING_ANNEX_2A1_VERIFICATION` | Unverified |
| 5 | Men's/boys' cotton shirts, woven | `6205.20` | `PENDING_TARIC_VERIFICATION` | `PENDING_ANNEX_2A1_VERIFICATION` | Unverified |
| 6 | Women's/girls' cotton dresses, woven | `6204.42` | `PENDING_TARIC_VERIFICATION` | `PENDING_ANNEX_2A1_VERIFICATION` | Unverified |
| 7 | Cotton bed linen, printed / other | `6302.21` / `6302.31` | `PENDING_TARIC_VERIFICATION` | `PENDING_ANNEX_2A1_VERIFICATION` | Unverified |
| 8 | Cotton terry towelling / toilet & kitchen linen | `6302.60` | `PENDING_TARIC_VERIFICATION` | `PENDING_ANNEX_2A1_VERIFICATION` | Unverified |
| 9 | Cotton curtains / interior blinds | `6303.91` | `PENDING_TARIC_VERIFICATION` | `PENDING_ANNEX_2A1_VERIFICATION` | Unverified |
| 10 | Furnishing articles (cushion covers, etc.), cotton | `6304.92` | `PENDING_TARIC_VERIFICATION` | `PENDING_ANNEX_2A1_VERIFICATION` | Unverified |
| 11 | Woven cotton fabrics (>=85% cotton, unbleached/dyed/printed) | `5208.xx` / `5209.xx` | `PENDING_TARIC_VERIFICATION` | `PENDING_ANNEX_2A1_VERIFICATION` | Unverified |
| 12 | MMF / synthetic filament woven apparel | `6204.43` / `6203.43` | `PENDING_TARIC_VERIFICATION` | `PENDING_ANNEX_2A1_VERIFICATION` | Unverified |

## 3. Next Steps for Phase 4

1. Download EU TARIC measures for the exact CN8 codes above (`SRC-004` / `SRC-005`).
2. Download FTA Appendix 2-A1 (EU Tariff Schedule) from `SRC-001` and extract the exact staging category, base rate, and any TRQ/exclusion notes per CN8 code.
3. Map corresponding Indian 8-digit ITC-HS codes for exporter-side lookup.
