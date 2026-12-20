# TradeBridge — Complete UI/UX Audit

**Date:** 2026-12-20  
**Skill Check:** `ui-ux-pro-max` skill is **not installed** in the current environment or marketplace catalog; this redesign uses **shadcn/ui** component conventions, **Tailwind CSS v4** CSS design tokens, and **Lucide** icons.

---

## 1. Problems Identified Across Current UI

1. **Application Shell (`apps/web/src/components/app-shell.tsx`):**
   - Fixed `w-64` sidebar has no mobile drawer/collapsible behaviour, causing severe horizontal squeeze on mobile and small laptops.
   - Flat 13-item link list without logical groups (`WORKSPACE`, `TRADE OPERATIONS`, `TRADE INTELLIGENCE`, `RESOURCES`, `SETTINGS`).
   - No top header bar, no breadcrumbs, no quick notification indicator, and no user menu.
2. **Design System & Tokens (`apps/web/src/styles/globals.css`, `package.json`):**
   - No `shadcn/ui` foundation (`components/ui/*`), `clsx`/`tailwind-merge` (`cn()`), or semantic CSS variables (`--background`, `--surface`, `--foreground`, `--primary`, `--muted`, `--border`, `--success`, `--warning`, `--destructive`).
   - Dark mode was bolted on with global `.dark .bg-white` CSS overrides instead of semantic tokens.
   - Missing `tabular-nums` on financial/quantity columns and inconsistent typography hierarchy.
3. **Inconsistent Page Patterns:**
   - Every page manually builds ad-hoc headers, buttons, forms, tables, loading states, and empty states with varying padding, border radius, and button styles.
   - Tables lack consistent alignment, hover states, search/filter toolbars, and horizontal scroll wrappers on mobile.
   - Dashboard shows 8 similar stat cards (`tradeCards` + `actionCards`) without clear operational hierarchy or quick-action context.

---

## 2. Unified Redesign Plan

1. **Design Tokens & Typography:** Add semantic CSS variables (Linear/Stripe/Mercury-inspired restrained neutral palette: `#F8FAFC` warm-neutral canvas, `#FFFFFF` surfaces, `#0F172A` charcoal ink, `#0F766E` muted teal primary/positive accent, amber/rose for warnings/errors) + `Inter` & `JetBrains Mono` via `next/font/google`.
2. **shadcn/ui Foundation (`apps/web/src/components/ui/`):** Install `clsx`, `tailwind-merge`, `class-variance-authority` and build standard shadcn primitives (`Button`, `Input`, `Textarea`, `Select`, `Badge`, `Card`, `Table`, `Tabs`, `Dialog`, `Skeleton`, `Alert`, `Tooltip`).
3. **Reusable Application Patterns (`apps/web/src/components/patterns/`):** `PageHeader`, `StatusBadge`, `EmptyState`, `LoadingState`, `SearchToolbar`, `DataTable`.
4. **Redesigned AppShell (`app-shell.tsx`):** Collapsible desktop sidebar + responsive mobile Sheet/drawer, grouped navigation matching actual implemented routes, org switcher, top header with dynamic breadcrumbs, notification bell, and user menu.
5. **Module-by-Module Upgrade:** Redesign Dashboard, Products, Trade Projects & Quote Comparison, Trade Intelligence, Origin & Compliance, Shipments, Documents, Tasks, Notifications, Reports, Suppliers, Data Governance, Feedback, Settings, and Auth screens (`/login`, `/register`, `/onboarding`).
6. **Mandatory Visual QA:** Inspect live rendered routes at desktop (`1440×900`) and mobile (`390×844`) viewports using the browser subagent and fix any layout/overflow/contrast issues.
