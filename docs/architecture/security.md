# Security Architecture

## 1. Authentication & Token Verification
- **Identity Provider:** Supabase Auth (email/password, email verification, password reset).
- **Frontend:** `@supabase/ssr` cookie-based session handling.
- **Backend (Rust Axum):**
  - Extracts `Authorization: Bearer <jwt>` from incoming requests.
  - Verifies signature, expiration (`exp`), and issuer (`iss`) against `SUPABASE_JWKS_URL`.
  - Derives `user_id` (`sub` claim) strictly from the verified JWT—never from request bodies or query parameters.

## 2. Multi-Tenancy & Authorisation
- Every tenant-owned business operation verifies:
  1. The authenticated user is a member of the target `organisation_id` in `organisation_members`.
  2. The user's role (`OWNER`, `ADMIN`, `MEMBER`, `VIEWER`) permits the requested action.
  3. For cross-company `trade_projects`, both organisations must have explicit accepted participation in `trade_participants`.

## 3. Row Level Security (RLS) & Privileged Connection Protection
- RLS is enabled on all tenant-owned PostgreSQL tables.
- **Critical Guardrail:** A privileged PostgreSQL connection (`postgres` / `service_role`) bypasses RLS by default.
- Therefore, in Rust SQLx transactions for user requests:
  - Set transaction-local role and JWT claims (`SET LOCAL ROLE authenticated; SET LOCAL request.jwt.claims = ...;`) **and/or** enforce explicit `organisation_id` / `user_id` membership checks in the domain query layer.
  - Transaction-local settings reset automatically on commit/rollback.
- `SUPABASE_SERVICE_ROLE_KEY` is strictly backend-only and never exposed to Next.js client code.

## 4. Private File Storage
- All trade documents live in private Supabase Storage buckets.
- Access is governed by Storage RLS policies + short-lived signed URLs.
- Uploads validate MIME type and file size limits before recording metadata in Rust.
