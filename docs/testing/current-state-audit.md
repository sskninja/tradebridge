# TradeBridge — Current State Audit (Pre-Configuration & E2E Testing)

**Date:** 2026-12-20

---

## 1. Existing Component & Design System Inventory
- **UI Primitives (`apps/web/src/components/ui/`):** `Button`, `Badge`, `Card`, `Input`, `Textarea`, `Select`, `Table`, `TabsList`/`TabsTrigger`, `Skeleton`, `Alert`.
- **Application Patterns (`apps/web/src/components/patterns/`):** `PageHeader`, `StatusBadge`, `EmptyState`, `LoadingState`.
- **Layout Shell (`apps/web/src/components/app-shell.tsx`):** Collapsible desktop sidebar + mobile drawer + breadcrumb top header.
- **Duplication / Gaps Found:**
  - No **Configuration** section in the sidebar yet (`Formula Library`, `Business Rules`, `Trade Rules & Sources`, `Versions & Change History`).
  - `/data-governance` already implements Official Trade Rules & Sources; it should be linked under Configuration rather than duplicated.

## 2. Existing Test Coverage Inventory
- **Rust (`services/api`):** Unit tests in module `validation.rs` files + `services/api/tests/e2e_integration.rs` (router `401` auth checks, `/health/live`, `/health/ready`, `413` body limit, PO lifecycle, minor-unit precision, Phase 13 CSV/classification validation).
- **Frontend (`apps/web`):** `tsc --noEmit` and `next build` pass; **no Playwright E2E browser test suite** is installed yet.
- **Windows Host Constraint:** Local `cargo test` execution in `Downloads` is blocked by Windows Smart App Control (`os error 4551`) and is executed on GitHub Actions (`ubuntu-latest`).
