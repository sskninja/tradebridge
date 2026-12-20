# PIB FAQ & DGFT Open API Analysis

**Last Updated:** 2026-12-20  
**Sources:** `SRC-002` (PIB FAQ ID 161115), `SRC-006` (DGFT Open API PRID 2307462)

## 1. Key Findings from PIB India–EU FTA FAQ (`SRC-002`)

1. **Milestones:** Confirms negotiations concluded on **January 27, 2026**, and the agreement was signed on **December 16, 2026**.
2. **Textiles & Apparel Priority:**
   - EU MFN duties on textiles and clothing (up to 12%) are reduced to **0% immediately** upon entry into force across all tariff lines.
   - Covers ready-made garments (RMG), cotton textiles, man-made fibres (MMF), home textiles, and handlooms/handicrafts.
   - Rules of origin for textiles, apparel, and made-ups are structured to be exporter-friendly and aligned with existing EU GSP-style process rules.
3. **Implication for Product Design:**
   - Because MFN duties on EU apparel/home textiles are significant (often 8%–12%—exact CN8 rates to be verified in `TARIC`), the commercial value of qualifying for FTA preferential origin is high.
   - However, **unverified or missing origin evidence** disqualifies a shipment from 0% duty. TradeBridge must make origin evidence tracking (supplier declarations, yarn/fabric origin, manufacturing steps) first-class.

## 2. DGFT Open API Facility for Certificates of Origin (`SRC-006`)

- **Platform:** DGFT Trade Connect e-Platform.
- **Capabilities:**
  1. Authentication Token API
  2. CoO File API (submission & retrieval)
  3. Certificate Verification API
- **Security:** API credentials from CoO Portal, public IP whitelisting, PBKDF2 password hashing, 60-minute tokens, RSA-256 digital signatures with 2048-bit X.509 certificates.
- **Scope Note:** Under the EU–India FTA, preferential origin is claimed via **self-certification (Statement on Origin)** rather than third-party CoOs (`SRC-001`), whereas Non-Preferential CoOs and other Indian FTAs use the DGFT CoO portal.
- **MVP Decision:** Do **not** integrate DGFT Open API in Phase 1–5. Keep document management and Statement on Origin generation/verification self-contained first; evaluate DGFT API integration in a later phase if customers request automated Non-Preferential CoO filing.
