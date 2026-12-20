# API Contracts (Initial Skeleton)

**Base URL:** `NEXT_PUBLIC_API_URL` (e.g., `http://localhost:8080`)  
**Format:** JSON over HTTPS, `Authorization: Bearer <supabase_access_token>` on all protected routes.

## Phase 1 — Health & Auth Verification
- `GET /health` (unauthenticated)
  - Response `200 OK`: `{ "status": "ok", "service": "tradebridge-api", "version": "0.1.0" }`
- `GET /api/v1/me` (authenticated)
  - Verifies Supabase JWT and returns `{ "user_id": "<uuid>", "email": "..." }`.

## Future Phases (To Be Specified When Implemented)
- **Phase 2:** `/api/v1/organisations`, `/api/v1/organisations/:id/members`
- **Phase 3:** `/api/v1/products`, `/api/v1/products/:id/materials`, `/api/v1/products/:id/classifications`
- **Phase 4:** `/api/v1/tariffs/calculate`
- **Phase 5:** `/api/v1/origin/assess`, `/api/v1/compliance/assess`
- **Phase 6:** `/api/v1/documents`
- **Phase 7:** `/api/v1/projects`
