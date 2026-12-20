# TradeBridge — End-to-End Test Plan

**Last Updated:** 2026-12-20

## 1. Test Layers
1. **Rust Unit & Integration Tests (`services/api/tests/e2e_integration.rs` + module unit tests):**
   - Authentication & Multi-tenant isolation (`401` unauthenticated/invalid JWT, `403` internal admin isolation).
   - Security & Reliability (`/health/live`, `/health/ready`, `x-request-id`, `413` body limit).
   - Domain correctness: PO lifecycle transitions, minor-unit decimal precision, Phase 13 CSV/classification validation, Phase 15 feedback validation, and Configuration formula/business-rule deterministic evaluation.
2. **Frontend Typecheck & Production Build (`apps/web`):** `tsc --noEmit` and `next build`.
3. **Playwright Browser E2E (`apps/web/e2e/tradebridge.spec.ts`):**
   - Desktop (`1440×900`) and Mobile (`390×844`) responsive checks (zero horizontal overflow).
   - Protected route redirect security (`/dashboard`, `/products`, `/projects`, `/shipments`, `/documents`, `/configuration/*` → `/login`).
   - Authenticated Buyer & Configuration journeys (executed when `E2E_TEST_EMAIL` and `E2E_TEST_PASSWORD` are provided).
