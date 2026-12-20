use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClassificationStatus {
    Candidate,
    Reviewed,
    Confirmed,
}

impl ClassificationStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            ClassificationStatus::Candidate => "CANDIDATE",
            ClassificationStatus::Reviewed => "REVIEWED",
            ClassificationStatus::Confirmed => "CONFIRMED",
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
    pub intended_use: String,
    pub country_of_origin: String,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ProductMaterial {
    pub id: Uuid,
    pub product_id: Uuid,
    pub material_name: String,
    pub percentage: f64,
    pub origin_country: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ProductClassification {
    pub id: Uuid,
    pub product_id: Uuid,
    pub itc_hs_code: Option<String>,
    pub eu_cn_code: Option<String>,
    pub status: String,
    pub notes: Option<String>,
    pub reviewed_by: Option<Uuid>,
    pub reviewed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct ProductDetail {
    pub product: Product,
    pub materials: Vec<ProductMaterial>,
    pub classifications: Vec<ProductClassification>,
}

#[derive(Debug, Deserialize)]
pub struct MaterialInput {
    pub material_name: String,
    pub percentage: f64,
    pub origin_country: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProductRequest {
    pub sku: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub intended_use: Option<String>,
    pub country_of_origin: String,
    #[serde(default)]
    pub materials: Vec<MaterialInput>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProductRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub intended_use: Option<String>,
    pub country_of_origin: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddClassificationRequest {
    pub itc_hs_code: Option<String>,
    pub eu_cn_code: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ReviewClassificationRequest {
    pub status: ClassificationStatus,
    pub notes: Option<String>,
}

pub fn validate_product_input(req: &CreateProductRequest) -> Result<(), AppError> {
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("product name is required".into()));
    }
    let cc = req.country_of_origin.trim();
    if cc.len() != 2 || !cc.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err(AppError::BadRequest(
            "country_of_origin must be a 2-letter ISO code".into(),
        ));
    }

    let mut total_pct = 0.0_f64;
    for m in &req.materials {
        if m.material_name.trim().is_empty() {
            return Err(AppError::BadRequest("material_name cannot be empty".into()));
        }
        if m.percentage <= 0.0 || m.percentage > 100.0 {
            return Err(AppError::BadRequest(
                "material percentage must be in (0, 100]".into(),
            ));
        }
        total_pct += m.percentage;
    }
    if total_pct > 100.01 {
        return Err(AppError::BadRequest(
            "total material percentages cannot exceed 100%".into(),
        ));
    }
    Ok(())
}

async fn ensure_org_role(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    org_id: Uuid,
    user_id: Uuid,
    require_writer: bool,
) -> Result<(), AppError> {
    let role: Option<String> = sqlx::query_scalar(
        "select role from public.organisation_members where organisation_id = $1 and user_id = $2",
    )
    .bind(org_id)
    .bind(user_id)
    .fetch_optional(&mut **tx)
    .await?;

    match role.as_deref() {
        Some("OWNER") | Some("ADMIN") | Some("MEMBER") => Ok(()),
        Some("VIEWER") if !require_writer => Ok(()),
        Some(_) => Err(AppError::Forbidden("insufficient organisation role".into())),
        None => Err(AppError::Forbidden("not a member of this organisation".into())),
    }
}

async fn list_products(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<Vec<Product>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, false).await?;

    let rows = sqlx::query_as::<_, Product>(
        r#"
        select id, organisation_id, sku, name, description, intended_use, country_of_origin, created_by, created_at, updated_at
        from public.products
        where organisation_id = $1
        order by created_at desc
        "#,
    )
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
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

    let product = sqlx::query_as::<_, Product>(
        r#"
        insert into public.products (organisation_id, sku, name, description, intended_use, country_of_origin, created_by)
        values ($1, $2, $3, $4, $5, $6, $7)
        returning id, organisation_id, sku, name, description, intended_use, country_of_origin, created_by, created_at, updated_at
        "#,
    )
    .bind(org_id)
    .bind(req.sku.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.name.trim())
    .bind(req.description.as_deref().unwrap_or("").trim())
    .bind(req.intended_use.as_deref().unwrap_or("").trim())
    .bind(req.country_of_origin.trim().to_ascii_uppercase())
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    let mut materials = Vec::with_capacity(req.materials.len());
    for m in req.materials {
        let row = sqlx::query_as::<_, ProductMaterial>(
            r#"
            insert into public.product_materials (product_id, organisation_id, material_name, percentage, origin_country)
            values ($1, $2, $3, $4, $5)
            returning id, product_id, material_name, percentage::float8 as percentage, origin_country
            "#,
        )
        .bind(product.id)
        .bind(org_id)
        .bind(m.material_name.trim())
        .bind(m.percentage)
        .bind(m.origin_country.as_deref().map(|s| s.trim().to_ascii_uppercase()))
        .fetch_one(&mut *tx)
        .await?;
        materials.push(row);
    }

    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(ProductDetail {
            product,
            materials,
            classifications: vec![],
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
        select id, organisation_id, sku, name, description, intended_use, country_of_origin, created_by, created_at, updated_at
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
        select id, product_id, material_name, percentage::float8 as percentage, origin_country
        from public.product_materials
        where product_id = $1 and organisation_id = $2
        order by percentage desc
        "#,
    )
    .bind(product_id)
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    let classifications = sqlx::query_as::<_, ProductClassification>(
        r#"
        select id, product_id, itc_hs_code, eu_cn_code, status, notes, reviewed_by, reviewed_at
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
    Ok(Json(ProductDetail {
        product,
        materials,
        classifications,
    }))
}

async fn update_product(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateProductRequest>,
) -> Result<Json<Product>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let updated = sqlx::query_as::<_, Product>(
        r#"
        update public.products
        set
          name = coalesce($3, name),
          description = coalesce($4, description),
          intended_use = coalesce($5, intended_use),
          country_of_origin = coalesce($6, country_of_origin),
          updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, organisation_id, sku, name, description, intended_use, country_of_origin, created_by, created_at, updated_at
        "#,
    )
    .bind(product_id)
    .bind(org_id)
    .bind(req.name.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.description.as_deref().map(str::trim))
    .bind(req.intended_use.as_deref().map(str::trim))
    .bind(req.country_of_origin.as_deref().map(|s| s.trim().to_ascii_uppercase()))
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("product not found".into()))?;

    tx.commit().await?;
    Ok(Json(updated))
}

async fn add_classification(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<AddClassificationRequest>,
) -> Result<(StatusCode, Json<ProductClassification>), AppError> {
    if req.itc_hs_code.as_deref().unwrap_or("").trim().is_empty()
        && req.eu_cn_code.as_deref().unwrap_or("").trim().is_empty()
    {
        return Err(AppError::BadRequest(
            "at least one of itc_hs_code or eu_cn_code is required".into(),
        ));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let row = sqlx::query_as::<_, ProductClassification>(
        r#"
        insert into public.product_classifications (product_id, organisation_id, itc_hs_code, eu_cn_code, status, notes)
        values ($1, $2, $3, $4, 'CANDIDATE', $5)
        returning id, product_id, itc_hs_code, eu_cn_code, status, notes, reviewed_by, reviewed_at
        "#,
    )
    .bind(product_id)
    .bind(org_id)
    .bind(req.itc_hs_code.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.eu_cn_code.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.notes.as_deref().map(str::trim))
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

async fn review_classification(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id, cls_id)): Path<(Uuid, Uuid, Uuid)>,
    Json(req): Json<ReviewClassificationRequest>,
) -> Result<Json<ProductClassification>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    ensure_org_role(&mut tx, org_id, user.user_id, true).await?;

    let row = sqlx::query_as::<_, ProductClassification>(
        r#"
        update public.product_classifications
        set
          status = $4,
          notes = coalesce($5, notes),
          reviewed_by = $6,
          reviewed_at = now()
        where id = $1 and product_id = $2 and organisation_id = $3
        returning id, product_id, itc_hs_code, eu_cn_code, status, notes, reviewed_by, reviewed_at
        "#,
    )
    .bind(cls_id)
    .bind(product_id)
    .bind(org_id)
    .bind(req.status.as_str())
    .bind(req.notes.as_deref().map(str::trim))
    .bind(user.user_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("classification not found".into()))?;

    tx.commit().await?;
    Ok(Json(row))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/organisations/{org_id}/products",
            get(list_products).post(create_product),
        )
        .route(
            "/api/v1/organisations/{org_id}/products/{product_id}",
            get(get_product).patch(update_product),
        )
        .route(
            "/api/v1/organisations/{org_id}/products/{product_id}/classifications",
            post(add_classification),
        )
        .route(
            "/api/v1/organisations/{org_id}/products/{product_id}/classifications/{cls_id}",
            patch(review_classification),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_product_rejects_over_100_percent_materials() {
        let req = CreateProductRequest {
            sku: Some("TSHIRT-01".into()),
            name: "Cotton T-Shirt".into(),
            description: None,
            intended_use: Some("Apparel".into()),
            country_of_origin: "IN".into(),
            materials: vec![
                MaterialInput {
                    material_name: "Cotton".into(),
                    percentage: 80.0,
                    origin_country: Some("IN".into()),
                },
                MaterialInput {
                    material_name: "Elastane".into(),
                    percentage: 25.0,
                    origin_country: Some("CN".into()),
                },
            ],
        };
        assert!(validate_product_input(&req).is_err());
    }

    #[test]
    fn validate_product_accepts_valid_100_percent_composition() {
        let req = CreateProductRequest {
            sku: Some("TSHIRT-01".into()),
            name: "Cotton Elastane T-Shirt".into(),
            description: None,
            intended_use: Some("Apparel".into()),
            country_of_origin: "IN".into(),
            materials: vec![
                MaterialInput {
                    material_name: "Cotton".into(),
                    percentage: 95.0,
                    origin_country: Some("IN".into()),
                },
                MaterialInput {
                    material_name: "Elastane".into(),
                    percentage: 5.0,
                    origin_country: None,
                },
            ],
        };
        assert!(validate_product_input(&req).is_ok());
    }
}
