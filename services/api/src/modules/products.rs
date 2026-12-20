use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    modules::countries::is_valid_iso_alpha2,
    AppState,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProductStatus {
    Active,
    Draft,
    Archived,
}

impl ProductStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Draft => "DRAFT",
            Self::Archived => "ARCHIVED",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClassificationSystem {
    Hs,
    #[serde(rename = "ITC_HS")]
    ItcHs,
    #[serde(rename = "EU_CN")]
    EuCn,
    #[serde(rename = "EU_TARIC")]
    EuTaric,
}

impl ClassificationSystem {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Hs => "HS",
            Self::ItcHs => "ITC_HS",
            Self::EuCn => "EU_CN",
            Self::EuTaric => "EU_TARIC",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClassificationStatus {
    UserEntered,
    Suggested,
    UnderReview,
    Verified,
    Rejected,
}

impl ClassificationStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::UserEntered => "USER_ENTERED",
            Self::Suggested => "SUGGESTED",
            Self::UnderReview => "UNDER_REVIEW",
            Self::Verified => "VERIFIED",
            Self::Rejected => "REJECTED",
        }
    }
}

#[derive(Debug, Serialize, FromRow)]
pub struct Product {
    pub id: Uuid,
    pub organisation_id: Uuid,
    pub sku: Option<String>,
    pub name: String,
    pub description: String,
    pub product_category: Option<String>,
    pub product_status: String,
    pub country_of_manufacture: Option<String>,
    pub country_of_origin_claimed: Option<String>,
    pub brand_name: Option<String>,
    pub model_number: Option<String>,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub archived_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ProductMaterial {
    pub id: Uuid,
    pub product_id: Uuid,
    pub material_name: String,
    pub material_category: Option<String>,
    pub percentage: Option<f64>,
    pub origin_country: Option<String>,
    pub supplier_name: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ProductSpecification {
    pub id: Uuid,
    pub product_id: Uuid,
    pub specification_name: String,
    pub specification_value: String,
    pub unit: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ProductClassification {
    pub id: Uuid,
    pub product_id: Uuid,
    pub jurisdiction: String,
    pub classification_system: String,
    pub classification_code: Option<String>,
    pub classification_description: Option<String>,
    pub classification_status: String,
    pub source_reference: Option<String>,
    pub notes: Option<String>,
    pub reviewed_by: Option<Uuid>,
    pub reviewed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ProductAuditEvent {
    pub id: Uuid,
    pub event_type: Option<String>,
    pub action: String,
    pub actor_user_id: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CompletenessReport {
    pub score_pct: u8,
    pub complete_items: Vec<&'static str>,
    pub missing_items: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct ProductDetail {
    pub product: Product,
    pub materials: Vec<ProductMaterial>,
    pub specifications: Vec<ProductSpecification>,
    pub classifications: Vec<ProductClassification>,
    pub audit_events: Vec<ProductAuditEvent>,
    pub composition_total_pct: f64,
    pub composition_is_complete_100: bool,
    pub completeness: CompletenessReport,
}

#[derive(Debug, Deserialize)]
pub struct ProductListQuery {
    pub search: Option<String>,
    pub status: Option<String>,
    pub category: Option<String>,
    pub sku: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct ProductListResponse {
    pub items: Vec<Product>,
    pub limit: i64,
    pub offset: i64,
}

#[derive(Debug, Deserialize)]
pub struct MaterialInput {
    pub material_name: String,
    pub material_category: Option<String>,
    pub percentage: Option<f64>,
    pub origin_country: Option<String>,
    pub supplier_name: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateMaterialRequest {
    pub material_name: Option<String>,
    pub material_category: Option<String>,
    pub percentage: Option<f64>,
    pub origin_country: Option<String>,
    pub supplier_name: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SpecificationInput {
    pub specification_name: String,
    pub specification_value: String,
    pub unit: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSpecificationRequest {
    pub specification_name: Option<String>,
    pub specification_value: Option<String>,
    pub unit: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProductRequest {
    pub sku: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub product_category: Option<String>,
    pub product_status: Option<ProductStatus>,
    pub country_of_manufacture: Option<String>,
    pub country_of_origin_claimed: Option<String>,
    pub brand_name: Option<String>,
    pub model_number: Option<String>,
    #[serde(default)]
    pub materials: Vec<MaterialInput>,
    #[serde(default)]
    pub specifications: Vec<SpecificationInput>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProductRequest {
    pub sku: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub product_category: Option<String>,
    pub product_status: Option<ProductStatus>,
    pub country_of_manufacture: Option<String>,
    pub country_of_origin_claimed: Option<String>,
    pub brand_name: Option<String>,
    pub model_number: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddClassificationRequest {
    pub jurisdiction: String,
    pub classification_system: ClassificationSystem,
    pub classification_code: String,
    pub classification_description: Option<String>,
    pub source_reference: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateClassificationRequest {
    pub classification_status: Option<ClassificationStatus>,
    pub classification_description: Option<String>,
    pub source_reference: Option<String>,
    pub notes: Option<String>,
}

pub fn validate_optional_iso_country(
    code: Option<&str>,
    field: &str,
) -> Result<Option<String>, AppError> {
    let Some(raw) = code.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let upper = raw.to_ascii_uppercase();
    if !is_valid_iso_alpha2(&upper) {
        return Err(AppError::BadRequest(format!(
            "{field} must be a valid ISO 3166-1 alpha-2 code"
        )));
    }
    Ok(Some(upper))
}

pub fn validate_material_percentage(pct: Option<f64>) -> Result<(), AppError> {
    if let Some(p) = pct {
        if !(0.0..=100.0).contains(&p) {
            return Err(AppError::BadRequest(
                "material percentage must be between 0 and 100".into(),
            ));
        }
    }
    Ok(())
}

pub fn validate_product_input(req: &CreateProductRequest) -> Result<(), AppError> {
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("product name is required".into()));
    }
    validate_optional_iso_country(
        req.country_of_manufacture.as_deref(),
        "country_of_manufacture",
    )?;
    validate_optional_iso_country(
        req.country_of_origin_claimed.as_deref(),
        "country_of_origin_claimed",
    )?;

    for m in &req.materials {
        if m.material_name.trim().is_empty() {
            return Err(AppError::BadRequest("material_name cannot be empty".into()));
        }
        validate_material_percentage(m.percentage)?;
        validate_optional_iso_country(m.origin_country.as_deref(), "material origin_country")?;
    }

    for s in &req.specifications {
        if s.specification_name.trim().is_empty() || s.specification_value.trim().is_empty() {
            return Err(AppError::BadRequest(
                "specification_name and specification_value are required".into(),
            ));
        }
    }
    Ok(())
}

/// Transparent data-completeness indicator (not a legal or customs approval).
pub fn compute_product_completeness(
    name: &str,
    description: &str,
    country_of_manufacture: Option<&str>,
    material_count: usize,
    spec_count: usize,
    classification_count: usize,
) -> CompletenessReport {
    let mut complete = Vec::new();
    let mut missing = Vec::new();

    if !name.trim().is_empty() {
        complete.push("Product name");
    } else {
        missing.push("Product name");
    }

    if !description.trim().is_empty() {
        complete.push("Description");
    } else {
        missing.push("Description");
    }

    if country_of_manufacture
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false)
    {
        complete.push("Country of manufacture");
    } else {
        missing.push("Country of manufacture");
    }

    if material_count > 0 {
        complete.push("Material composition");
    } else {
        missing.push("Material composition");
    }

    if spec_count > 0 {
        complete.push("Specifications");
    } else {
        missing.push("Specifications");
    }

    if classification_count > 0 {
        complete.push("Classification record");
    } else {
        missing.push("Classification record");
    }

    let total = 6;
    let score_pct = ((complete.len() * 100) / total) as u8;

    CompletenessReport {
        score_pct,
        complete_items: complete,
        missing_items: missing,
    }
}

async fn ensure_org_role(
    tx: &mut Transaction<'_, Postgres>,
    org_id: Uuid,
    user_id: Uuid,
    require_writer: bool,
) -> Result<(), AppError> {
    let role: Option<String> = sqlx::query_scalar(
        r#"
        select m.role
        from public.organisation_members m
        inner join public.organisations o on o.id = m.organisation_id
        where m.organisation_id = $1
          and m.user_id = $2
          and m.status = 'ACTIVE'
          and o.archived_at is null
        "#,
    )
    .bind(org_id)
    .bind(user_id)
    .fetch_optional(&mut **tx)
    .await?;

    match role.as_deref() {
        Some("OWNER") | Some("ADMIN") | Some("MEMBER") => Ok(()),
        Some("VIEWER") if !require_writer => Ok(()),
        Some(_) => Err(AppError::Forbidden("insufficient organisation role".into())),
        None => Err(AppError::Forbidden(
            "active organisation membership required".into(),
        )),
    }
}

async fn record_product_audit(
    tx: &mut Transaction<'_, Postgres>,
    org_id: Uuid,
    product_id: Uuid,
    actor_user_id: Uuid,
    event_type: &str,
    metadata: serde_json::Value,
) -> Result<(), AppError> {
    sqlx::query(
        r#"
        insert into public.audit_events
          (organisation_id, actor_user_id, entity_type, entity_id, action, event_type, metadata_json)
        values ($1, $2, 'PRODUCT', $3, $4, $4, $5)
        "#,
    )
    .bind(org_id)
    .bind(actor_user_id)
    .bind(product_id)
    .bind(event_type)
    .bind(metadata)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn list_products(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Query(query): Query<ProductListQuery>,
) -> Result<Json<ProductListResponse>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, false).await?;

    let limit = query.limit.unwrap_or(20).clamp(1, 100);
    let offset = query.offset.unwrap_or(0).max(0);
    let search_pattern = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));

    let rows = sqlx::query_as::<_, Product>(
        r#"
        select id, organisation_id, sku, name, description, product_category, product_status,
               country_of_manufacture, country_of_origin_claimed, brand_name, model_number,
               created_by, created_at, updated_at, archived_at
        from public.products
        where organisation_id = $1
          and ($2::text is null or product_status = $2)
          and ($3::text is null or product_category = $3)
          and ($4::text is null or sku = $4)
          and ($5::text is null or name ilike $5 or coalesce(sku, '') ilike $5)
        order by updated_at desc
        limit $6 offset $7
        "#,
    )
    .bind(org_id)
    .bind(query.status.as_deref().filter(|s| !s.is_empty()))
    .bind(query.category.as_deref().filter(|s| !s.is_empty()))
    .bind(query.sku.as_deref().filter(|s| !s.is_empty()))
    .bind(search_pattern)
    .bind(limit)
    .bind(offset)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(ProductListResponse {
        items: rows,
        limit,
        offset,
    }))
}

async fn create_product(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<CreateProductRequest>,
) -> Result<(StatusCode, Json<ProductDetail>), AppError> {
    validate_product_input(&req)?;

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let status = req.product_status.unwrap_or(ProductStatus::Active).as_str();
    let mfg = validate_optional_iso_country(
        req.country_of_manufacture.as_deref(),
        "country_of_manufacture",
    )?;
    let origin = validate_optional_iso_country(
        req.country_of_origin_claimed.as_deref(),
        "country_of_origin_claimed",
    )?;

    let product = sqlx::query_as::<_, Product>(
        r#"
        insert into public.products
          (organisation_id, sku, name, description, product_category, product_status,
           country_of_manufacture, country_of_origin_claimed, country_of_origin, brand_name, model_number, created_by)
        values ($1, $2, $3, $4, $5, $6, $7, $8, $7, $9, $10, $11)
        returning id, organisation_id, sku, name, description, product_category, product_status,
                  country_of_manufacture, country_of_origin_claimed, brand_name, model_number,
                  created_by, created_at, updated_at, archived_at
        "#,
    )
    .bind(org_id)
    .bind(req.sku.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.name.trim())
    .bind(req.description.as_deref().unwrap_or("").trim())
    .bind(req.product_category.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(status)
    .bind(mfg)
    .bind(origin)
    .bind(req.brand_name.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.model_number.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| {
        if e.to_string().contains("idx_products_org_sku_unique") {
            AppError::BadRequest("SKU already exists in this organisation".into())
        } else {
            AppError::Database(e)
        }
    })?;

    let mut materials = Vec::with_capacity(req.materials.len());
    for m in req.materials {
        let m_origin =
            validate_optional_iso_country(m.origin_country.as_deref(), "origin_country")?;
        let row = sqlx::query_as::<_, ProductMaterial>(
            r#"
            insert into public.product_materials
              (product_id, organisation_id, material_name, material_category, percentage, origin_country, supplier_name, notes)
            values ($1, $2, $3, $4, $5, $6, $7, $8)
            returning id, product_id, material_name, material_category, percentage::float8 as percentage, origin_country, supplier_name, notes
            "#,
        )
        .bind(product.id)
        .bind(org_id)
        .bind(m.material_name.trim())
        .bind(m.material_category.as_deref().map(str::trim).filter(|s| !s.is_empty()))
        .bind(m.percentage)
        .bind(m_origin)
        .bind(m.supplier_name.as_deref().map(str::trim).filter(|s| !s.is_empty()))
        .bind(m.notes.as_deref().map(str::trim).filter(|s| !s.is_empty()))
        .fetch_one(&mut *tx)
        .await?;
        materials.push(row);
    }

    let mut specifications = Vec::with_capacity(req.specifications.len());
    for s in req.specifications {
        let row = sqlx::query_as::<_, ProductSpecification>(
            r#"
            insert into public.product_specifications
              (product_id, organisation_id, specification_name, specification_value, unit)
            values ($1, $2, $3, $4, $5)
            returning id, product_id, specification_name, specification_value, unit
            "#,
        )
        .bind(product.id)
        .bind(org_id)
        .bind(s.specification_name.trim())
        .bind(s.specification_value.trim())
        .bind(s.unit.as_deref().map(str::trim).filter(|u| !u.is_empty()))
        .fetch_one(&mut *tx)
        .await?;
        specifications.push(row);
    }

    record_product_audit(
        &mut tx,
        org_id,
        product.id,
        user.user_id,
        "PRODUCT_CREATED",
        serde_json::json!({ "name": product.name, "status": product.product_status }),
    )
    .await?;

    tx.commit().await?;

    let total_pct: f64 = materials.iter().filter_map(|m| m.percentage).sum();
    let completeness = compute_product_completeness(
        &product.name,
        &product.description,
        product.country_of_manufacture.as_deref(),
        materials.len(),
        specifications.len(),
        0,
    );

    Ok((
        StatusCode::CREATED,
        Json(ProductDetail {
            product,
            materials,
            specifications,
            classifications: vec![],
            audit_events: vec![],
            composition_total_pct: total_pct,
            composition_is_complete_100: (total_pct - 100.0).abs() < 0.01,
            completeness,
        }),
    ))
}

async fn get_product(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ProductDetail>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, false).await?;

    let product = sqlx::query_as::<_, Product>(
        r#"
        select id, organisation_id, sku, name, description, product_category, product_status,
               country_of_manufacture, country_of_origin_claimed, brand_name, model_number,
               created_by, created_at, updated_at, archived_at
        from public.products
        where id = $1 and organisation_id = $2
        "#,
    )
    .bind(product_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("product not found".into()))?;

    let materials = sqlx::query_as::<_, ProductMaterial>(
        r#"
        select id, product_id, material_name, material_category, percentage::float8 as percentage,
               origin_country, supplier_name, notes
        from public.product_materials
        where product_id = $1 and organisation_id = $2
        order by percentage desc nulls last
        "#,
    )
    .bind(product_id)
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    let specifications = sqlx::query_as::<_, ProductSpecification>(
        r#"
        select id, product_id, specification_name, specification_value, unit
        from public.product_specifications
        where product_id = $1 and organisation_id = $2
        order by created_at asc
        "#,
    )
    .bind(product_id)
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    let classifications = sqlx::query_as::<_, ProductClassification>(
        r#"
        select id, product_id, jurisdiction, classification_system,
               coalesce(classification_code, eu_cn_code, itc_hs_code) as classification_code,
               classification_description, classification_status, source_reference, notes,
               reviewed_by, reviewed_at
        from public.product_classifications
        where product_id = $1 and organisation_id = $2
        order by created_at desc
        "#,
    )
    .bind(product_id)
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    let audit_events = sqlx::query_as::<_, ProductAuditEvent>(
        r#"
        select id, event_type, action, actor_user_id, created_at
        from public.audit_events
        where organisation_id = $1 and entity_type = 'PRODUCT' and entity_id = $2
        order by created_at desc
        limit 25
        "#,
    )
    .bind(org_id)
    .bind(product_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;

    let total_pct: f64 = materials.iter().filter_map(|m| m.percentage).sum();
    let completeness = compute_product_completeness(
        &product.name,
        &product.description,
        product.country_of_manufacture.as_deref(),
        materials.len(),
        specifications.len(),
        classifications.len(),
    );

    Ok(Json(ProductDetail {
        product,
        materials,
        specifications,
        classifications,
        audit_events,
        composition_total_pct: total_pct,
        composition_is_complete_100: (total_pct - 100.0).abs() < 0.01,
        completeness,
    }))
}

async fn update_product(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateProductRequest>,
) -> Result<Json<Product>, AppError> {
    let mfg = validate_optional_iso_country(
        req.country_of_manufacture.as_deref(),
        "country_of_manufacture",
    )?;
    let origin = validate_optional_iso_country(
        req.country_of_origin_claimed.as_deref(),
        "country_of_origin_claimed",
    )?;

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let updated = sqlx::query_as::<_, Product>(
        r#"
        update public.products
        set
          sku = coalesce($3, sku),
          name = coalesce($4, name),
          description = coalesce($5, description),
          product_category = coalesce($6, product_category),
          product_status = coalesce($7, product_status),
          country_of_manufacture = coalesce($8, country_of_manufacture),
          country_of_origin_claimed = coalesce($9, country_of_origin_claimed),
          brand_name = coalesce($10, brand_name),
          model_number = coalesce($11, model_number),
          updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, organisation_id, sku, name, description, product_category, product_status,
                  country_of_manufacture, country_of_origin_claimed, brand_name, model_number,
                  created_by, created_at, updated_at, archived_at
        "#,
    )
    .bind(product_id)
    .bind(org_id)
    .bind(req.sku.as_deref().map(str::trim))
    .bind(req.name.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.description.as_deref().map(str::trim))
    .bind(req.product_category.as_deref().map(str::trim))
    .bind(req.product_status.map(|s| s.as_str()))
    .bind(mfg)
    .bind(origin)
    .bind(req.brand_name.as_deref().map(str::trim))
    .bind(req.model_number.as_deref().map(str::trim))
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("product not found".into()))?;

    record_product_audit(
        &mut tx,
        org_id,
        product_id,
        user.user_id,
        "PRODUCT_UPDATED",
        serde_json::json!({ "name": updated.name }),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(updated))
}

async fn archive_product(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Product>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let updated = sqlx::query_as::<_, Product>(
        r#"
        update public.products
        set product_status = 'ARCHIVED', archived_at = now(), updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, organisation_id, sku, name, description, product_category, product_status,
                  country_of_manufacture, country_of_origin_claimed, brand_name, model_number,
                  created_by, created_at, updated_at, archived_at
        "#,
    )
    .bind(product_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("product not found".into()))?;

    record_product_audit(
        &mut tx,
        org_id,
        product_id,
        user.user_id,
        "PRODUCT_ARCHIVED",
        serde_json::json!({}),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(updated))
}

async fn restore_product(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Product>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let updated = sqlx::query_as::<_, Product>(
        r#"
        update public.products
        set product_status = 'ACTIVE', archived_at = null, updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, organisation_id, sku, name, description, product_category, product_status,
                  country_of_manufacture, country_of_origin_claimed, brand_name, model_number,
                  created_by, created_at, updated_at, archived_at
        "#,
    )
    .bind(product_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("product not found".into()))?;

    record_product_audit(
        &mut tx,
        org_id,
        product_id,
        user.user_id,
        "PRODUCT_RESTORED",
        serde_json::json!({}),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(updated))
}

async fn add_material(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<MaterialInput>,
) -> Result<(StatusCode, Json<ProductMaterial>), AppError> {
    if req.material_name.trim().is_empty() {
        return Err(AppError::BadRequest("material_name is required".into()));
    }
    validate_material_percentage(req.percentage)?;
    let origin = validate_optional_iso_country(req.origin_country.as_deref(), "origin_country")?;

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let row = sqlx::query_as::<_, ProductMaterial>(
        r#"
        insert into public.product_materials
          (product_id, organisation_id, material_name, material_category, percentage, origin_country, supplier_name, notes)
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        returning id, product_id, material_name, material_category, percentage::float8 as percentage, origin_country, supplier_name, notes
        "#,
    )
    .bind(product_id)
    .bind(org_id)
    .bind(req.material_name.trim())
    .bind(req.material_category.as_deref().map(str::trim))
    .bind(req.percentage)
    .bind(origin)
    .bind(req.supplier_name.as_deref().map(str::trim))
    .bind(req.notes.as_deref().map(str::trim))
    .fetch_one(&mut *tx)
    .await?;

    record_product_audit(
        &mut tx,
        org_id,
        product_id,
        user.user_id,
        "MATERIAL_ADDED",
        serde_json::json!({ "material": row.material_name }),
    )
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

async fn update_material(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id, material_id)): Path<(Uuid, Uuid, Uuid)>,
    Json(req): Json<UpdateMaterialRequest>,
) -> Result<Json<ProductMaterial>, AppError> {
    validate_material_percentage(req.percentage)?;
    let origin = validate_optional_iso_country(req.origin_country.as_deref(), "origin_country")?;

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let row = sqlx::query_as::<_, ProductMaterial>(
        r#"
        update public.product_materials
        set
          material_name = coalesce($4, material_name),
          material_category = coalesce($5, material_category),
          percentage = coalesce($6, percentage),
          origin_country = coalesce($7, origin_country),
          supplier_name = coalesce($8, supplier_name),
          notes = coalesce($9, notes),
          updated_at = now()
        where id = $1 and product_id = $2 and organisation_id = $3
        returning id, product_id, material_name, material_category, percentage::float8 as percentage, origin_country, supplier_name, notes
        "#,
    )
    .bind(material_id)
    .bind(product_id)
    .bind(org_id)
    .bind(req.material_name.as_deref().map(str::trim))
    .bind(req.material_category.as_deref().map(str::trim))
    .bind(req.percentage)
    .bind(origin)
    .bind(req.supplier_name.as_deref().map(str::trim))
    .bind(req.notes.as_deref().map(str::trim))
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("material not found".into()))?;

    record_product_audit(
        &mut tx,
        org_id,
        product_id,
        user.user_id,
        "MATERIAL_UPDATED",
        serde_json::json!({ "material": row.material_name }),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(row))
}

async fn delete_material(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id, material_id)): Path<(Uuid, Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let res = sqlx::query(
        "delete from public.product_materials where id = $1 and product_id = $2 and organisation_id = $3",
    )
    .bind(material_id)
    .bind(product_id)
    .bind(org_id)
    .execute(&mut *tx)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("material not found".into()));
    }

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn add_specification(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<SpecificationInput>,
) -> Result<(StatusCode, Json<ProductSpecification>), AppError> {
    if req.specification_name.trim().is_empty() || req.specification_value.trim().is_empty() {
        return Err(AppError::BadRequest(
            "specification_name and specification_value are required".into(),
        ));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let row = sqlx::query_as::<_, ProductSpecification>(
        r#"
        insert into public.product_specifications
          (product_id, organisation_id, specification_name, specification_value, unit)
        values ($1, $2, $3, $4, $5)
        returning id, product_id, specification_name, specification_value, unit
        "#,
    )
    .bind(product_id)
    .bind(org_id)
    .bind(req.specification_name.trim())
    .bind(req.specification_value.trim())
    .bind(req.unit.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

async fn update_specification(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id, spec_id)): Path<(Uuid, Uuid, Uuid)>,
    Json(req): Json<UpdateSpecificationRequest>,
) -> Result<Json<ProductSpecification>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let row = sqlx::query_as::<_, ProductSpecification>(
        r#"
        update public.product_specifications
        set
          specification_name = coalesce($4, specification_name),
          specification_value = coalesce($5, specification_value),
          unit = coalesce($6, unit),
          updated_at = now()
        where id = $1 and product_id = $2 and organisation_id = $3
        returning id, product_id, specification_name, specification_value, unit
        "#,
    )
    .bind(spec_id)
    .bind(product_id)
    .bind(org_id)
    .bind(req.specification_name.as_deref().map(str::trim))
    .bind(req.specification_value.as_deref().map(str::trim))
    .bind(req.unit.as_deref().map(str::trim))
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("specification not found".into()))?;

    tx.commit().await?;
    Ok(Json(row))
}

async fn delete_specification(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id, spec_id)): Path<(Uuid, Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let res = sqlx::query(
        "delete from public.product_specifications where id = $1 and product_id = $2 and organisation_id = $3",
    )
    .bind(spec_id)
    .bind(product_id)
    .bind(org_id)
    .execute(&mut *tx)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("specification not found".into()));
    }

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_classifications(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<ProductClassification>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, false).await?;

    let rows = sqlx::query_as::<_, ProductClassification>(
        r#"
        select id, product_id, jurisdiction, classification_system,
               coalesce(classification_code, eu_cn_code, itc_hs_code) as classification_code,
               classification_description, classification_status, source_reference, notes,
               reviewed_by, reviewed_at
        from public.product_classifications
        where product_id = $1 and organisation_id = $2
        order by created_at desc
        "#,
    )
    .bind(product_id)
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

async fn add_classification(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<AddClassificationRequest>,
) -> Result<(StatusCode, Json<ProductClassification>), AppError> {
    let code = req.classification_code.trim();
    if code.is_empty() || req.jurisdiction.trim().is_empty() {
        return Err(AppError::BadRequest(
            "jurisdiction and classification_code are required".into(),
        ));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    // Never automatically mark a user-entered code as VERIFIED.
    let row = sqlx::query_as::<_, ProductClassification>(
        r#"
        insert into public.product_classifications
          (product_id, organisation_id, jurisdiction, classification_system, classification_code,
           classification_description, classification_status, source_reference, notes, status)
        values ($1, $2, $3, $4, $5, $6, 'USER_ENTERED', $7, $8, 'CANDIDATE')
        returning id, product_id, jurisdiction, classification_system, classification_code,
                  classification_description, classification_status, source_reference, notes,
                  reviewed_by, reviewed_at
        "#,
    )
    .bind(product_id)
    .bind(org_id)
    .bind(req.jurisdiction.trim().to_ascii_uppercase())
    .bind(req.classification_system.as_str())
    .bind(code)
    .bind(req.classification_description.as_deref().map(str::trim))
    .bind(req.source_reference.as_deref().map(str::trim))
    .bind(req.notes.as_deref().map(str::trim))
    .fetch_one(&mut *tx)
    .await?;

    record_product_audit(
        &mut tx,
        org_id,
        product_id,
        user.user_id,
        "CLASSIFICATION_ADDED",
        serde_json::json!({
            "system": row.classification_system,
            "code": row.classification_code
        }),
    )
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

async fn update_classification(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id, cls_id)): Path<(Uuid, Uuid, Uuid)>,
    Json(req): Json<UpdateClassificationRequest>,
) -> Result<Json<ProductClassification>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let row = sqlx::query_as::<_, ProductClassification>(
        r#"
        update public.product_classifications
        set
          classification_status = coalesce($4, classification_status),
          classification_description = coalesce($5, classification_description),
          source_reference = coalesce($6, source_reference),
          notes = coalesce($7, notes),
          reviewed_by = case when $4 is not null then $8 else reviewed_by end,
          reviewed_at = case when $4 is not null then now() else reviewed_at end,
          updated_at = now()
        where id = $1 and product_id = $2 and organisation_id = $3
        returning id, product_id, jurisdiction, classification_system, classification_code,
                  classification_description, classification_status, source_reference, notes,
                  reviewed_by, reviewed_at
        "#,
    )
    .bind(cls_id)
    .bind(product_id)
    .bind(org_id)
    .bind(req.classification_status.map(|s| s.as_str()))
    .bind(req.classification_description.as_deref().map(str::trim))
    .bind(req.source_reference.as_deref().map(str::trim))
    .bind(req.notes.as_deref().map(str::trim))
    .bind(user.user_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("classification not found".into()))?;

    record_product_audit(
        &mut tx,
        org_id,
        product_id,
        user.user_id,
        "CLASSIFICATION_UPDATED",
        serde_json::json!({ "status": row.classification_status }),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(row))
}

async fn delete_classification(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id, cls_id)): Path<(Uuid, Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let res = sqlx::query(
        "delete from public.product_classifications where id = $1 and product_id = $2 and organisation_id = $3",
    )
    .bind(cls_id)
    .bind(product_id)
    .bind(org_id)
    .execute(&mut *tx)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("classification not found".into()));
    }

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/organisations/{org_id}/products",
            get(list_products).post(create_product),
        )
        .route(
            "/v1/organisations/{org_id}/products/{product_id}",
            get(get_product).patch(update_product),
        )
        .route(
            "/v1/organisations/{org_id}/products/{product_id}/archive",
            post(archive_product),
        )
        .route(
            "/v1/organisations/{org_id}/products/{product_id}/restore",
            post(restore_product),
        )
        .route(
            "/v1/organisations/{org_id}/products/{product_id}/materials",
            post(add_material),
        )
        .route(
            "/v1/organisations/{org_id}/products/{product_id}/materials/{material_id}",
            patch(update_material).delete(delete_material),
        )
        .route(
            "/v1/organisations/{org_id}/products/{product_id}/specifications",
            post(add_specification),
        )
        .route(
            "/v1/organisations/{org_id}/products/{product_id}/specifications/{spec_id}",
            patch(update_specification).delete(delete_specification),
        )
        .route(
            "/v1/organisations/{org_id}/products/{product_id}/classifications",
            get(list_classifications).post(add_classification),
        )
        .route(
            "/v1/organisations/{org_id}/products/{product_id}/classifications/{cls_id}",
            patch(update_classification).delete(delete_classification),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draft_product_with_incomplete_fields_is_allowed() {
        let req = CreateProductRequest {
            sku: None,
            name: "Draft Organic Cotton Tee".into(),
            description: None,
            product_category: Some("Apparel".into()),
            product_status: Some(ProductStatus::Draft),
            country_of_manufacture: None,
            country_of_origin_claimed: None,
            brand_name: None,
            model_number: None,
            materials: vec![],
            specifications: vec![],
        };
        assert!(validate_product_input(&req).is_ok());
    }

    #[test]
    fn rejects_invalid_country_and_invalid_material_percentage() {
        let bad_country = CreateProductRequest {
            sku: None,
            name: "Cotton Shirt".into(),
            description: None,
            product_category: None,
            product_status: None,
            country_of_manufacture: Some("ZZ".into()),
            country_of_origin_claimed: None,
            brand_name: None,
            model_number: None,
            materials: vec![],
            specifications: vec![],
        };
        assert!(validate_product_input(&bad_country).is_err());

        assert!(validate_material_percentage(Some(-1.0)).is_err());
        assert!(validate_material_percentage(Some(101.0)).is_err());
        assert!(validate_material_percentage(Some(65.5)).is_ok());
        assert!(validate_material_percentage(None).is_ok());
    }

    #[test]
    fn classification_systems_stay_distinct_and_completeness_scores_accurately() {
        assert_ne!(
            ClassificationSystem::ItcHs.as_str(),
            ClassificationSystem::EuCn.as_str()
        );
        assert_eq!(ClassificationStatus::UserEntered.as_str(), "USER_ENTERED");

        let partial = compute_product_completeness("T-Shirt", "", Some("IN"), 1, 0, 0);
        assert_eq!(partial.score_pct, 50);
        assert_eq!(partial.complete_items.len(), 3);
        assert_eq!(partial.missing_items.len(), 3);

        let full = compute_product_completeness("T-Shirt", "Combed cotton", Some("IN"), 2, 1, 1);
        assert_eq!(full.score_pct, 100);
        assert!(full.missing_items.is_empty());
    }
}
