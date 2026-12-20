use axum::{
    extract::{Path, State},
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

use super::{models::ProcessingStep, validation::validate_optional_country};

#[derive(Debug, Deserialize)]
pub struct CreateProcessingStepRequest {
    pub process_name: String,
    pub process_description: Option<String>,
    pub performed_in_country: Option<String>,
    pub performed_by: Option<String>,
    pub processing_date: Option<NaiveDate>,
    pub supporting_notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProcessingStepRequest {
    pub process_name: Option<String>,
    pub process_description: Option<String>,
    pub performed_in_country: Option<String>,
    pub performed_by: Option<String>,
    pub processing_date: Option<NaiveDate>,
    pub supporting_notes: Option<String>,
}

pub async fn list_processing_steps(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<ProcessingStep>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, ProcessingStep>(
        r#"
        select id, product_id, process_name, process_description, performed_in_country,
               performed_by, processing_date, supporting_notes
        from public.product_processing_steps
        where organisation_id = $1 and product_id = $2
        order by created_at asc
        "#,
    )
    .bind(org_id)
    .bind(product_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn create_processing_step(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<CreateProcessingStepRequest>,
) -> Result<(StatusCode, Json<ProcessingStep>), AppError> {
    if req.process_name.trim().is_empty() {
        return Err(AppError::BadRequest("process_name is required".into()));
    }
    let country = validate_optional_country(
        req.performed_in_country.as_deref(),
        "performed_in_country",
    )?;

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, ProcessingStep>(
        r#"
        insert into public.product_processing_steps
          (organisation_id, product_id, process_name, process_description, performed_in_country, performed_by, processing_date, supporting_notes)
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        returning id, product_id, process_name, process_description, performed_in_country,
                  performed_by, processing_date, supporting_notes
        "#,
    )
    .bind(org_id)
    .bind(product_id)
    .bind(req.process_name.trim())
    .bind(req.process_description.as_deref().map(str::trim))
    .bind(country)
    .bind(req.performed_by.as_deref().map(str::trim))
    .bind(req.processing_date)
    .bind(req.supporting_notes.as_deref().map(str::trim))
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn update_processing_step(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id, step_id)): Path<(Uuid, Uuid, Uuid)>,
    Json(req): Json<UpdateProcessingStepRequest>,
) -> Result<Json<ProcessingStep>, AppError> {
    let country = validate_optional_country(
        req.performed_in_country.as_deref(),
        "performed_in_country",
    )?;
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, ProcessingStep>(
        r#"
        update public.product_processing_steps
        set
          process_name = coalesce($4, process_name),
          process_description = coalesce($5, process_description),
          performed_in_country = coalesce($6, performed_in_country),
          performed_by = coalesce($7, performed_by),
          processing_date = coalesce($8, processing_date),
          supporting_notes = coalesce($9, supporting_notes),
          updated_at = now()
        where id = $1 and product_id = $2 and organisation_id = $3
        returning id, product_id, process_name, process_description, performed_in_country,
                  performed_by, processing_date, supporting_notes
        "#,
    )
    .bind(step_id)
    .bind(product_id)
    .bind(org_id)
    .bind(req.process_name.as_deref().map(str::trim))
    .bind(req.process_description.as_deref().map(str::trim))
    .bind(country)
    .bind(req.performed_by.as_deref().map(str::trim))
    .bind(req.processing_date)
    .bind(req.supporting_notes.as_deref().map(str::trim))
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("processing step not found".into()))?;

    tx.commit().await?;
    Ok(Json(row))
}

pub async fn delete_processing_step(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id, step_id)): Path<(Uuid, Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let res = sqlx::query(
        "delete from public.product_processing_steps where id = $1 and product_id = $2 and organisation_id = $3",
    )
    .bind(step_id)
    .bind(product_id)
    .bind(org_id)
    .execute(&mut *tx)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("processing step not found".into()));
    }

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
