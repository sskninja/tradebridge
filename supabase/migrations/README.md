# Supabase Migrations

This directory is the **single authoritative location** for all TradeBridge PostgreSQL schema migrations.

Per engineering rules:
- Do not create tables prematurely.
- Migrations are added incrementally starting in **Phase 2** (`profiles`, `organisations`, `organisation_members`) and each subsequent module phase.
