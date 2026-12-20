# TradeBridge — Component Guidelines

**Foundation:** shadcn/ui (`apps/web/components.json`) + `cn()` (`apps/web/src/lib/utils.ts`) + Lucide icons.

## 1. UI Primitives (`apps/web/src/components/ui/`)
- `Button` (`button.tsx`): Variants `default`, `accent`, `outline`, `secondary`, `ghost`, `destructive`, `link`; sizes `sm`, `default`, `lg`, `icon`.
- `Badge` (`badge.tsx`): Variants `default`, `secondary`, `outline`, `success`, `warning`, `destructive`.
- `Card` (`card.tsx`): `Card`, `CardHeader`, `CardTitle`, `CardDescription`, `CardContent`.
- `Input`, `Textarea`, `Select`: Consistent `h-9` form controls with focus ring.
- `Table` (`table.tsx`): Always wrapped in `overflow-x-auto` to prevent mobile horizontal page overflow.
- `TabsList` / `TabsTrigger` (`tabs.tsx`), `Skeleton` (`skeleton.tsx`), `Alert` (`alert.tsx`).

## 2. Application Patterns (`apps/web/src/components/patterns/`)
- `PageHeader`: Standard page title, description, and right-aligned action buttons.
- `StatusBadge`: Uniform domain status mapping (`CONFIRMED`/`VERIFIED`/`DELIVERED` → `success`, `DRAFT`/`ISSUED`/`NEEDS_HUMAN_REVIEW` → `warning`, `REJECTED`/`DATA_UNAVAILABLE` → `destructive`).
- `EmptyState` & `LoadingState`: Required for every data-fetching page.
