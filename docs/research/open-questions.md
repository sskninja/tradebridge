# Open Questions & Legal Uncertainties

**Last Updated:** 2026-12-20

This document tracks missing source data and legal uncertainties identified during Phase 0 that must be resolved before dependent features go live.

## 1. Treaty & Legal Status Uncertainties
1. **Exact Effective Date of Provisional Application / Entry into Force:**
   - Council authorized signature and provisional application on Dec 9, 2026, and the FTA was signed on Dec 16, 2026 (`SRC-003`).
   - **Gap:** The exact calendar date on which provisional application takes effect (and whether both EU and India have completed exchange of notifications) is not yet verified from the Official Journal of the EU / Indian Gazette.
   - **Impact:** Until verified, Phase 4 tariff calculations must show `FTA_NOT_YET_APPLICABLE` for current/unverified dates.

## 2. Missing Tariff & Origin Source Data
2. **EU TARIC Base MFN Rates (`SRC-004`):**
   - Exact CN8 / TARIC 10-digit MFN duty rates, supplementary units, and any anti-dumping/safeguard measures for the 10–20 target textile/apparel codes have not yet been downloaded.
3. **FTA Annex 2-A1 (EU Tariff Schedule) Line-by-Line Verification (`SRC-001`):**
   - While `SRC-002` states 0% immediate elimination for textiles and apparel, exact CN8 line items, staging codes, and any exceptions/quotas must be verified directly in Appendix 2-A1.
4. **FTA Annex 3-A & 3-B Product-Specific Rules for Chapters 50–63 (`SRC-001`):**
   - Exact double-transformation vs. single-transformation rules, value/weight tolerances, and cumulation provisions for each HS heading/subheading must be extracted verbatim from Annex 3-B.
5. **Annex 3-C & 3-D Statement on Origin Format & Authentication (`SRC-001`):**
   - Exact verbatim text of the Statement on Origin (Annex 3-C) and electronic authentication workflow (Annex 3-D) must be retrieved before building the Statement generator in Phase 5.

## 3. Compliance & Corridor Uncertainties
6. **German-Specific Packaging & Labelling (VerpackG / LUCID):**
   - Confirm exact wording and guidance to display to Indian exporters vs. German importers regarding German packaging registration responsibilities.
7. **ESPR / Textile Digital Product Passport (DPP) Timelines:**
   - Verify current delegated act adoption dates before surfacing DPP requirements in the compliance workspace.
