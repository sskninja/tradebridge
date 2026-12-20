# TradeBridge — Deterministic Test Data & Environment

- **Dedicated Test Environment:** Never run destructive cleanup against production.
- **Test Organisations:** Two isolated organisations (`Org A — Indian Textile Exporter`, `Org B — German Apparel Importer`).
- **Sample Product:** `Cotton T-Shirts (Knitted)` (100% Cotton, CN8 `61091000`, marked `REQUIRES_SOURCE_VERIFICATION` for live TARIC rates — never fabricated as verified `0%`).
- **Sample Formula Test Case:** `product_cost (1000 EUR) + freight (100 EUR) + insurance (20 EUR) + customs_duty (50 EUR) + other_costs (30 EUR) = 1200 EUR`.
- **Sample Business Rule Test Case:** `WHEN quotation_total_cost > 10000 THEN REQUIRE_MANAGER_APPROVAL` tested with `15000` (match) and `8000` (no match).
