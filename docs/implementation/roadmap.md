# Implementation Roadmap

| Phase | Scope | Key Deliverables |
|---|---|---|
| **Phase 0** | Repository & Research Foundation | Repo inspection, minimal skeleton, official FTA & compliance research, proposed DB schema, open questions |
| **Phase 1** | Project Foundation | Next.js (`apps/web`), Rust Axum (`services/api`), Supabase config, `@supabase/ssr` auth, Rust JWT verification, `/health`, logging, tests |
| **Phase 2** | Organisations | Registration, login, org creation, membership & roles, dashboard shell, RLS & tenant-isolation tests |
| **Phase 3** | Products | Product CRUD, material composition, country of manufacture, ITC-HS / CN8 classification candidates & review |
| **Phase 4** | Trade Intelligence | Verified tariff ingestion (10–20 textile codes), versioning, MFN vs. FTA comparison, staging dates, deterministic tests |
| **Phase 5** | Origin & Compliance | Chapter 3 origin rules, supplier declarations, EU textile compliance assessments, human review, audit history |
| **Phase 6** | Documents | Private Supabase Storage, metadata, versioning, expiry alerts, reviewable OCR extraction |
| **Phase 7** | Trade Projects | Project creation, counterparty invitations, project permissions, quotations, POs, tasks, shipment milestones |
| **Phase 8** | Private Beta | Security & workflow tests, real-data validation, performance tuning, production deployment |
