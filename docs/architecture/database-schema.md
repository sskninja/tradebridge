# Proposed Database Schema (Phased)

**Authoritative Migration Location:** `supabase/migrations/`  
**Conventions:** UUID primary keys (`gen_random_uuid()`), `timestamptz` for all timestamps, explicit `organisation_id` on tenant-owned tables, foreign keys and indexes on hot query paths.

> **Rule:** Tables are created **only** in the phase that implements their module. Do not create unused tables in Phase 1.

## Phase 2 — Organisations & Auth Profile
- `profiles` (`id` PK references `auth.users(id)`, `full_name`, `email`, `created_at`, `updated_at`)
- `organisations` (`id` PK, `name`, `org_type` [`EXPORTER`, `IMPORTER`, `BOTH`], `country_code`, `iec_code`, `eori_number`, `created_at`, `updated_at`)
- `organisation_members` (`id` PK, `organisation_id` FK, `user_id` FK -> `profiles(id)`, `role` [`OWNER`, `ADMIN`, `MEMBER`, `VIEWER`], `created_at`, unique `(organisation_id, user_id)`)

## Phase 3 — Products & Classification
- `products` (`id` PK, `organisation_id` FK, `sku`, `name`, `description`, `intended_use`, `country_of_origin`, `created_by`, `created_at`, `updated_at`)
- `product_materials` (`id` PK, `product_id` FK, `organisation_id` FK, `material_name`, `percentage`, `origin_country`, `created_at`)
- `product_classifications` (`id` PK, `product_id` FK, `organisation_id` FK, `itc_hs_code`, `eu_cn_code`, `status` [`CANDIDATE`, `REVIEWED`, `CONFIRMED`], `notes`, `reviewed_by`, `reviewed_at`)

## Phase 4 — Tariff & FTA Intelligence (Reference + Versioned Data)
- `source_documents` (`id` PK, `title`, `authority`, `url`, `publication_date`, `retrieved_at`, `verification_status`)
- `fta_status_versions` (`id` PK, `agreement_code`, `legal_status`, `effective_from`, `effective_to`, `source_document_id` FK, `notes`)
- `tariff_records` (`id` PK, `corridor`, `cn_code`, `itc_hs_code`, `mfn_rate_bps`, `fta_rate_bps`, `staging_category`, `effective_from`, `effective_to`, `quota_note`, `exclusion_note`, `source_document_id` FK)
- `tariff_staging_rules` (`id` PK, `agreement_code`, `staging_category`, `year_offset`, `reduction_pct`, `source_document_id` FK)

## Phase 5 — Origin & Compliance
- `suppliers` (`id` PK, `organisation_id` FK, `name`, `country_code`, `tax_or_iec_id`, `created_at`)
- `supplier_declarations` (`id` PK, `organisation_id` FK, `supplier_id` FK, `material_description`, `origin_country`, `valid_from`, `valid_to`, `document_id` FK)
- `origin_rules` (`id` PK, `agreement_code`, `hs_chapter_or_heading`, `rule_text`, `rule_type`, `tolerance_pct`, `source_document_id` FK)
- `origin_assessments` (`id` PK, `organisation_id` FK, `product_id` FK, `origin_rule_id` FK, `assessment_version`, `inputs_json`, `satisfied_conditions`, `missing_evidence`, `review_status`, `reviewed_by`, `created_at`)
- `compliance_requirements` (`id` PK, `destination_country`, `hs_scope`, `title`, `applicability_label` [`MANDATORY`, `CONDITIONAL`, `BUYER_SPECIFIC`, `RECOMMENDED`, `REQUIRES_VERIFICATION`], `rationale`, `source_document_id` FK)
- `compliance_assessments` (`id` PK, `organisation_id` FK, `product_id` FK, `requirement_id` FK, `status`, `evidence_document_id`, `reviewed_by`, `updated_at`)

## Phase 6 — Documents
- `documents` (`id` PK, `organisation_id` FK, `project_id` FK nullable, `category`, `filename`, `storage_path`, `mime_type`, `size_bytes`, `expiry_date`, `verification_status`, `uploaded_by`, `created_at`)
- `document_versions` (`id` PK, `document_id` FK, `version_number`, `storage_path`, `ocr_text`, `ocr_review_status`, `created_by`, `created_at`)

## Phase 7 — Trade Projects & Audit
- `trade_projects` (`id` PK, `owner_organisation_id` FK, `title`, `trade_direction`, `status`, `created_by`, `created_at`, `updated_at`)
- `trade_participants` (`id` PK, `project_id` FK, `organisation_id` FK, `role` [`EXPORTER`, `IMPORTER`], `invitation_status`, `invited_at`, `accepted_at`)
- `trade_orders` (`id` PK, `project_id` FK, `order_type` [`QUOTATION`, `PURCHASE_ORDER`], `reference_no`, `currency`, `total_amount`, `status`, `created_by`, `created_at`)
- `shipments` (`id` PK, `project_id` FK, `incoterms`, `etd`, `eta`, `milestone_status`, `updated_at`)
- `tasks` (`id` PK, `project_id` FK, `organisation_id` FK, `title`, `assigned_to`, `due_date`, `status`, `created_at`)
- `notifications` (`id` PK, `user_id` FK, `organisation_id` FK, `title`, `read_at`, `created_at`)
- `audit_events` (`id` PK, `organisation_id` FK, `actor_user_id` FK, `entity_type`, `entity_id`, `action`, `metadata_json`, `created_at`)
