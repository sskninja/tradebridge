# TradeBridge — Controlled Beta Launch Plan

**Target Segment:** India → EU (Germany) Textiles, Apparel, and Home Furnishings  
**Cohort Target:** 5–10 Indian exporters/manufacturers, 3–5 European importers/sourcing companies, 2–3 paired buyer–supplier workflows.

## 1. Pre-Launch Gate
1. Complete manual infrastructure setup (`staging`/`production` Supabase projects, 17 migrations, `trade-documents` private bucket, `internal_admins` seed, backup verification).
2. Confirm CI passes (`cargo fmt --check`, `cargo test`, `tsc --noEmit`, `next build`).

## 2. Controlled Onboarding Process (Founder-Led)
1. Identify prospect from official export/import directories (see `beta-prospect-research.md`).
2. Conduct 20-minute discovery call using `customer-discovery-guide.md`.
3. Confirm problem & workflow fit (currently using Excel/email/WhatsApp for RFQs, quotes, or export docs).
4. Invite company via controlled onboarding link; assist with organisation creation and first product/project setup.
5. Pair buyer and supplier on one live or pilot sourcing project.
6. Observe workflow completion, log friction points in `/feedback`, and schedule 7-day follow-up.
