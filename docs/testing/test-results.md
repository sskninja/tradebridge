# TradeBridge — Test Results

**Date:** 2026-12-20

## 1. Frontend Typecheck & Production Build (`apps/web`)
- `npm.cmd run typecheck` (`tsc --noEmit`): **Passed**
- `npm.cmd run build` (`next build`, 25 routes): **Passed**

## 2. Playwright Browser E2E (`apps/web/e2e/tradebridge.spec.ts`)
Executed against `http://localhost:3000` on `desktop-chromium` (`1440×900`) and `mobile-chromium` (`390×844`):
- **Passed (6/8):**
  - Landing page renders cleanly with zero horizontal overflow and working dark mode (`desktop-chromium`, `mobile-chromium`).
  - Unauthenticated users redirected from `/dashboard`, `/products`, `/projects`, `/shipments`, `/documents`, `/configuration/formulas`, `/configuration/business-rules`, `/configuration/history` to `/login` (`desktop-chromium`, `mobile-chromium`).
  - `/login` and `/register` render with zero horizontal overflow (`desktop-chromium`, `mobile-chromium`).
- **Not Tested / Skipped (2/8):**
  - Authenticated Buyer & Configuration journey (`desktop-chromium`, `mobile-chromium`): skipped because `E2E_TEST_EMAIL` and `E2E_TEST_PASSWORD` were not set in the local run.

## 3. Rust Backend (`services/api`)
- **Blocked Locally:** `cargo test` in `Downloads` on Windows is blocked by Windows Smart App Control (`os error 4551`).
- **CI Execution:** Pushed to GitHub Actions (`.github/workflows/ci.yml` on `ubuntu-latest`) for `cargo fmt --check` and `cargo test`.
