use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::NaiveDate;
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

use super::models::{ProjectParticipantView, ProjectProductLine, TradeProjectView};

#[derive(Debug, Deserialize)]
pub struct ListProjectsQuery {
    pub search: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProjectRequest {
    pub project_reference: Option<String>,
    pub title: String,
    pub project_type: Option<String>,
    pub trade_direction: String,
    pub source_country: Option<String>,
    pub destination_country: Option<String>,
    pub currency: Option<String>,
    pub target_delivery_date: Option<NaiveDate>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProjectStatusRequest {
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct AddProjectProductRequest {
    pub product_id: Option<Uuid>,
    pub description: String,
    pub quantity: f64,
    pub unit: Option<String>,
    pub target_unit_price: Option<f64>,
    pub currency: Option<String>,
    pub origin_requirement: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct InviteSupplierRequest {
    pub supplier_organisation_id: Uuid,
}

pub async fn list_projects(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Query(q): Query<ListProjectsQuery>,
) -> Result<Json<Vec<TradeProjectView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let search_pat = q
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));

    let rows = sqlx::query_as::<_, TradeProjectView>(
        r#"
        select p.id, p.owner_organisation_id, p.project_reference, p.title, p.project_type,
               p.trade_direction, p.source_country, p.destination_country, p.currency, p.status,
               p.target_delivery_date, p.created_at, p.updated_at
        from public.trade_projects p
        where p.archived_at is null
          and (
            p.owner_organisation_id = $1
            or exists (
              select 1 from public.trade_participants tp
              where tp.project_id = p.id and tp.organisation_id = $1 and tp.invitation_status = 'ACCEPTED'
            )
          )
          and ($2::text is null or p.status = $2)
          and ($3::text is null or p.title ilike $3 or coalesce(p.project_reference, '') ilike $3)
        order by p.updated_at desc
        "#,
    )
    .bind(org_id)
    .bind(q.status.as_deref().filter(|s| !s.is_empty()))
    .bind(search_pat)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn create_project(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<CreateProjectRequest>,
) -> Result<(StatusCode, Json<TradeProjectView>), AppError> {
    if req.title.trim().is_empty() {
        return Err(AppError::BadRequest("project title is required".into()));
    }
    if req.trade_direction != "IN_TO_EU" && req.trade_direction != "EU_TO_IN" {
        return Err(AppError::BadRequest(
            "trade_direction must be IN_TO_EU or EU_TO_IN".into(),
        ));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, TradeProjectView>(
        r#"
        insert into public.trade_projects
          (owner_organisation_id, project_reference, title, project_type, trade_direction,
           source_country, destination_country, currency, target_delivery_date, status, created_by)
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, 'DRAFT', $10)
        returning id, owner_organisation_id, project_reference, title, project_type,
                  trade_direction, source_country, destination_country, currency, status,
                  target_delivery_date, created_at, updated_at
        "#,
    )
    .bind(org_id)
    .bind(
        req.project_reference
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
    )
    .bind(req.title.trim())
    .bind(req.project_type.as_deref().unwrap_or("SOURCING"))
    .bind(&req.trade_direction)
    .bind(
        req.source_country
            .as_deref()
            .map(|s| s.trim().to_ascii_uppercase()),
    )
    .bind(
        req.destination_country
            .as_deref()
            .map(|s| s.trim().to_ascii_uppercase()),
    )
    .bind(req.currency.as_deref().unwrap_or("EUR"))
    .bind(req.target_delivery_date)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn get_project(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, project_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<TradeProjectView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, TradeProjectView>(
        r#"
        select id, owner_organisation_id, project_reference, title, project_type,
               trade_direction, source_country, destination_country, currency, status,
               target_delivery_date, created_at, updated_at
        from public.trade_projects
        where id = $1 and archived_at is null
          and (
            owner_organisation_id = $2
            or exists (
              select 1 from public.trade_participants tp
              where tp.project_id = id and tp.organisation_id = $2 and tp.invitation_status = 'ACCEPTED'
            )
          )
        "#,
    )
    .bind(project_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("trade project not found".into()))?;

    tx.commit().await?;
    Ok(Json(row))
}

pub async fn update_project_status(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, project_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateProjectStatusRequest>,
) -> Result<Json<TradeProjectView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let updated = sqlx::query_as::<_, TradeProjectView>(
        r#"
        update public.trade_projects
        set status = $3, updated_at = now()
        where id = $1 and owner_organisation_id = $2
        returning id, owner_organisation_id, project_reference, title, project_type,
                  trade_direction, source_country, destination_country, currency, status,
                  target_delivery_date, created_at, updated_at
        "#,
    )
    .bind(project_id)
    .bind(org_id)
    .bind(req.status.trim())
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("trade project not found".into()))?;

    tx.commit().await?;
    Ok(Json(updated))
}

pub async fn list_project_products(
    State(state): State<AppState>,
    user: AuthUser,
    Path((_org_id, project_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<ProjectProductLine>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, ProjectProductLine>(
        r#"
        select id, project_id, product_id, description, quantity::float8 as quantity,
               unit, target_unit_price::float8 as target_unit_price, currency, origin_requirement
        from public.trade_project_products
        where project_id = $1
        order by created_at asc
        "#,
    )
    .bind(project_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn add_project_product(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, project_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<AddProjectProductRequest>,
) -> Result<(StatusCode, Json<ProjectProductLine>), AppError> {
    if req.description.trim().is_empty() || req.quantity <= 0.0 {
        return Err(AppError::BadRequest(
            "description and positive quantity are required".into(),
        ));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, ProjectProductLine>(
        r#"
        insert into public.trade_project_products
          (organisation_id, project_id, product_id, description, quantity, unit, target_unit_price, currency, origin_requirement)
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        returning id, project_id, product_id, description, quantity::float8 as quantity,
                  unit, target_unit_price::float8 as target_unit_price, currency, origin_requirement
        "#,
    )
    .bind(org_id)
    .bind(project_id)
    .bind(req.product_id)
    .bind(req.description.trim())
    .bind(req.quantity)
    .bind(req.unit.as_deref().unwrap_or("PCS"))
    .bind(req.target_unit_price)
    .bind(req.currency.as_deref().unwrap_or("EUR"))
    .bind(req.origin_requirement.as_deref().map(|s| s.trim().to_ascii_uppercase()))
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn invite_supplier(
    State(state): State<AppState>,
    user: AuthUser,
    Path((_org_id, project_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<InviteSupplierRequest>,
) -> Result<StatusCode, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    sqlx::query(
        r#"
        insert into public.trade_participants (project_id, organisation_id, role, invitation_status)
        values ($1, $2, 'EXPORTER', 'PENDING')
        on conflict (project_id, organisation_id) do nothing
        "#,
    )
    .bind(project_id)
    .bind(req.supplier_organisation_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(StatusCode::CREATED)
}

pub async fn list_suppliers(
    State(state): State<AppState>,
    user: AuthUser,
    Path((_org_id, project_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<ProjectParticipantView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, ProjectParticipantView>(
        r#"
        select tp.id, tp.project_id, tp.organisation_id, o.name as organisation_name,
               tp.role, tp.invitation_status, tp.invited_at, tp.accepted_at
        from public.trade_participants tp
        left join public.organisations o on o.id = tp.organisation_id
        where tp.project_id = $1
        order by tp.invited_at desc
        "#,
    )
    .bind(project_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn respond_invitation(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, invitation_id)): Path<(Uuid, Uuid)>,
    accept: bool,
) -> Result<StatusCode, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let new_status = if accept { "ACCEPTED" } else { "DECLINED" };
    let res = sqlx::query(
        r#"
        update public.trade_participants
        set invitation_status = $3,
            accepted_at = case when $4 then now() else accepted_at end
        where id = $1 and organisation_id = $2
        "#,
    )
    .bind(invitation_id)
    .bind(org_id)
    .bind(new_status)
    .bind(accept)
    .execute(&mut *tx)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("invitation not found".into()));
    }

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
