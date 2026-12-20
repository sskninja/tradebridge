# TradeBridge — Trade Rules & Official Sources Guide

**Route:** `/data-governance` (linked under **Configuration → Trade Rules & Sources**)  
**API:** `/v1/trade-data/sources`, `/v1/internal/data-admin/...`

- **Purpose:** Displays verified official trade sources (EC DG Trade FTA, EU Council `2026023`, EU TARIC, Access2Markets, EUR-Lex, ECHA, DGFT) and dataset versions.
- **Governance:** Ordinary customer organisations have **read-only** provenance access; only `internal_admins` can register sources, log change-detection checks, or preview/commit tariff dataset imports.
