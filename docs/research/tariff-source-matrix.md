# Tariff Source Matrix

**Last Updated:** 2026-12-20

| Source | Jurisdiction | Data Provided | Update Frequency | Access Method | Reliability | Limitations | Integration Possibilities |
|---|---|---|---|---|---|---|---|
| **EC EU–India FTA Texts (Chapter 2, Annex 2-A)** | EU & India | Preferential tariff commitments, Appendix 2-A1 (EU schedule), Appendix 2-A2 (India schedule), staging categories | Static per agreement / amendments | Web / PDF | Official (High) | Published pending legal scrubbing; line-by-line PDF parsing needed | Manual/scripted CSV/JSON import into `tariff_schedules` & `tariff_records` |
| **PIB India–EU FTA FAQ (`id=161115`)** | India | Sectoral summary (e.g., immediate 0% EU duty on textiles/apparel) | Point-in-time release | Web | Official (High) | High-level summary, not CN8 line-level legal schedule | Cross-check only; not a substitute for Annex 2-A1 |
| **EU TARIC** | EU (all 27 states) | CN8 & TARIC10 MFN rates, quotas, suspensions, anti-dumping/measures | Daily | Web / EU Open Data | Official (Highest) | Complex measure conditions; no simple unauthenticated JSON REST API | Periodic CSV/XML export import |
| **EU Access2Markets** | EU | Product-specific import tariffs, origin rules, EU import requirements | Regular | Web | Official (High) | Designed for interactive lookup, not bulk scraping | Manual verification per target HS/CN8 code |
| **DGFT / CBIC** | India | Indian 8-digit ITC-HS codes, Indian MFN/BCD/IGST rates | Periodic (Finance Act / notifications) | Web | Official (High) | Fragmented notifications | Manual verification for EU → India corridor |
| **EU Council Treaty Database (`id=2026023`)** | EU | Signature, provisional application, ratification, entry-into-force dates | Event-driven | Web | Official (Highest) | Legal status only, no tariff rates | Drives `trade_agreements.legal_status` |
