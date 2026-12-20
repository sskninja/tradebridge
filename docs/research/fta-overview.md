# India–EU Free Trade Agreement (FTA) Overview

**Last Updated:** 2026-12-20  
**Primary Sources:** `SRC-001`, `SRC-002`, `SRC-003`

## 1. Current Legal & Procedural Status

Based on official Council of the European Union and PIB releases:

- **Negotiations Concluded:** January 27, 2026 (16th EU–India Summit, New Delhi).
- **Council Authorization:** December 9, 2026 — Council of the European Union authorized the signature of the FTA and its provisional application pending final entry into force.
- **Agreement Signed:** December 16, 2026 (Brussels, EU–India Leaders' meeting).
- **TradeBridge Legal State Mapping:** `SIGNED` (with provisional application authorized by the EU Council; exact effective date of provisional application / `IN_FORCE` status must be verified from the Official Journal of the EU and Indian Gazette notification before enabling `CONFIRMED` FTA preferential duty calculations).

> **Important:** Until the official entry-into-force / provisional-application effective date is verified and stored in the database, TradeBridge's tariff engine must return `FTA_NOT_YET_APPLICABLE` (with MFN comparison shown separately) for shipment dates prior to the verified effective date.

## 2. Headline Trade & Tariff Commitments

- **Bilateral Merchandise Trade Baseline (2024–25):** USD 136.54 billion (Indian exports: USD 75.85 billion; Indian imports: USD 60.68 billion) (`SRC-002`).
- **EU Market Access for India (`SRC-002`):**
  - **70.4%** of EU tariff lines eliminated immediately upon entry into force (covering ~**90.7%** of India's export value to the EU).
  - **20.3%** of tariff lines subject to phased elimination over transition periods.
  - Combined concessions span nearly **97%** of tariff lines and over **99%** of trade value.
- **Textiles & Apparel (`SRC-002`):**
  - Complete **zero-duty access across all tariff lines** for Indian textiles and clothing, eliminating MFN duties that ranged up to 12%.
  - Elimination is **immediate** upon entry into force (subject to Rules of Origin compliance).

## 3. Implications for TradeBridge

1. **Corridor Focus (India → Germany):** Textiles, apparel, and home furnishings (HS Chapters 50–63) are immediate beneficiaries once the agreement enters into force/provisional application, making **Rules of Origin (Chapter 3)** and **EU Product Compliance** the primary operational bottlenecks for exporters and importers.
2. **Versioned Legal State:** The tariff engine must model FTA status as versioned data (`NEGOTIATED`, `SIGNED`, `RATIFICATION_PENDING`, `RATIFIED`, `PROVISIONALLY_APPLIED`, `IN_FORCE`, `SUSPENDED`, `TERMINATED`) and tie every calculation to the shipment date.
