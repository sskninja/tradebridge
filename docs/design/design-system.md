# TradeBridge — Design System

**Last Updated:** 2026-12-20

## 1. Aesthetic & Palette
- **Direction:** Restrained B2B enterprise workspace (Linear / Stripe / Mercury clarity). No gradients, no glowing borders, no decorative charts.
- **Tokens (`apps/web/src/styles/globals.css`):**
  - `--background`: `#f8fafc` (light) / `#020617` (dark)
  - `--card`: `#ffffff` (light) / `#0f172a` (dark)
  - `--foreground`: `#0f172a` (light) / `#f8fafc` (dark)
  - `--muted`: `#f1f5f9` (light) / `#1e293b` (dark)
  - `--muted-foreground`: `#64748b` (light) / `#94a3b8` (dark)
  - `--border`: `#e2e8f0` (light) / `#1e293b` (dark)
  - `--accent`: `#0f766e` (light) / `#14b8a6` (dark)

## 2. Typography (`apps/web/src/app/layout.tsx`)
- **UI Sans:** `Inter` (`--font-sans`)
- **Monospace (HS/CN codes, references, SKUs):** `JetBrains Mono` (`--font-mono`)
- **Numbers:** Use `.tabular-nums` on all prices, quantities, percentages, and KPI counts.
