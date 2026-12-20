# Core User Flows

## 1. Onboarding & Organisation Setup (Phase 2)
1. User registers with email/password (Supabase Auth) and verifies email.
2. User creates an Organisation (name, type: `Exporter` | `Importer` | `Both`, country, optional IEC/EORI).
3. User lands on the Dashboard shell and can invite team members with roles (`Owner`, `Admin`, `Member`, `Viewer`).

## 2. Product & Classification Flow (Phase 3)
1. Exporter creates a product (name, description, intended use, country of manufacture).
2. Exporter records material composition (e.g., 95% cotton, 5% elastane) for fibre-labelling and origin checks.
3. Exporter attaches/reviews candidate Indian ITC-HS and EU CN/TARIC codes.

## 3. Tariff & Origin Check (Phases 4–5)
1. User enters/selects product, origin, exporting country (`IN`), importing country (`DE`), and intended shipment date.
2. Deterministic engine returns MFN rate, FTA rate, FTA legal status, and calculation status (`CONFIRMED`, `FTA_NOT_YET_APPLICABLE`, `DATA_UNAVAILABLE`, etc.) with source citations.
3. Origin assessment evaluates Chapter 3 PSR against product composition, manufacturing steps, and supplier declarations, listing satisfied conditions and missing evidence.

## 4. Trade Project Collaboration (Phase 7)
1. Exporter creates a Trade Project, selects trade direction (`IN -> DE`), attaches product(s), and invites the German buyer.
2. Buyer accepts the invitation and gains scoped access to shared project records, documents, quotations/POs, tasks, and shipment milestones.
