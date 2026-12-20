# TradeBridge — Beta Feedback & Support Process

## 1. Collection
- In-app submissions via `/feedback` (`POST /v1/organisations/{org_id}/feedback` → `public.beta_feedback`).
- Founder-led discovery & check-in calls.

## 2. Triage Priority Order
1. **Security issues** (immediate investigation & containment).
2. **Incorrect trade calculations or legal-source information** (flag affected source/dataset for review; never silently alter historical commercial snapshots).
3. **Data loss** (check PostgreSQL / Storage logs immediately).
4. **Broken core workflows** (RFQ, Quotation, PO, Shipment, Document upload).
5. **Usability / workflow confusion**.
6. **Nonessential feature requests**.
