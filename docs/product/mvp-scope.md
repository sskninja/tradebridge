# MVP Scope

## In Scope (Phases 1–7)
1. **Organisation Workspace:** Multi-tenant organisations (Exporter, Importer, Both) with Owner, Admin, Member, Viewer roles.
2. **Product Management:** Product catalogue, material composition, country of manufacture, ITC-HS / EU CN classification candidates and review.
3. **Tariff & FTA Intelligence:** Deterministic MFN vs. FTA comparison for 10–20 verified textile/apparel codes, versioned FTA legal status, staging dates, and explicit `DATA_UNAVAILABLE` / `FTA_NOT_YET_APPLICABLE` handling.
4. **Rules of Origin & Compliance:** Verified Chapter 3 PSR assessments for selected textile codes, supplier declarations, EU compliance checklists (Reg 1007/2011, REACH, GPSR) with applicability labels and human review.
5. **Document Workspace:** Private Supabase Storage uploads/downloads, versioning, expiry tracking, and reviewable OCR extraction (added only after storage works).
6. **Trade Projects:** Bilateral exporter–importer workspace with invitations, project-level access, quotations, purchase orders, tasks, and shipment milestones.

## Explicitly Out of Scope for MVP
- Generic supplier marketplace / public directory.
- Automated customs filing or DGFT Open API submission (defer to post-MVP).
- Full HS schedule ingestion across all 97 chapters (start with 10–20 researched textile/apparel codes).
- AI-certified origin or compliance determinations.
