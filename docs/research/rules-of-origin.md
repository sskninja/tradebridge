# Rules of Origin Research (Chapter 3 & Annexes 3-A to 3-G)

**Last Updated:** 2026-12-20  
**Sources:** `SRC-001`, `SRC-002`

## 1. Framework Summary

Chapter 3 of the EU–India FTA governs **Rules of Origin and Origin Procedures**:
- **Annex 3-A:** Introductory notes to Product-Specific Rules (PSRs).
- **Annex 3-B:** Product-Specific Rules of Origin (PSRs) by HS heading/subheading.
- **Annex 3-C:** Template for the **Statement on Origin**.
- **Annex 3-D:** Authentication procedure for the Statement on Origin.

## 2. Operational Mechanism

1. **Self-Certification (Statement on Origin):**
   - Preferential tariff treatment is claimed via a **Statement on Origin** completed by the exporter (rather than a government-issued paper Certificate of Origin for every shipment).
   - **Indian exporters:** Identify themselves using their **IEC (Importer-Exporter Code)**.
   - **EU exporters:** Identify themselves using the **REX (Registered Exporter)** number.
   - **Validity & Recordkeeping:** Valid for 12 months from issuance; supporting origin records (BOMs, supplier declarations, manufacturing logs) must be retained for at least **5 years**.
2. **Textile & Apparel PSRs (Chapters 50–63) — Pending Exact Annex 3-B Verification:**
   - General structure typically involves transformation criteria (e.g., double transformation such as spinning/weaving + making-up, or specific value/weight tolerances for non-originating materials).
   - **Action Required:** Before implementing Phase 5 origin rules in code, extract the exact Chapter 50–63 PSR text and tolerances from `Annex 3-A` and `Annex 3-B` (`SRC-001`).

## 3. TradeBridge Origin Engine Boundaries

- Every origin assessment must record: the exact rule evaluated, inputs provided, conditions satisfied/not satisfied, missing evidence, source reference, assessment version, and human review status.
- **AI Boundary:** AI may extract supplier declaration fields or BOM line items from uploaded PDFs, but **must never** independently certify preferential origin eligibility.
