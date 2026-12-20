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

use super::models::ProductTestRecordView;

#[derive(Debug, Deserialize)]
pub struct CreateTestRecordRequest {
    pub assessment_id: Option<Uuid>,
    pub test_name: String,
    pub test_standard: Option<String>,
    pub testing_laboratory: Option<String>,
    pub laboratory_accreditation_reference: Option<String>,
    pub test_date: Option<NaiveDate>,
    pub test_result: Option<String>,
    pub result_summary: Option<String>,
    pub document_id: Option<Uuid>,
    pub expires_at: Option<NaiveDate>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTestRecordRequest {
    pub verification_status: Option<String>,
    pub test_result: Option<String>,
    pub result_summary: Option<String>,
}

pub async fn create_test_record(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<CreateTestRecordRequest>,
) -> Result<(StatusCode, Json<ProductTestRecordView>), AppError> {
    if req.test_name.trim().is_empty() {
        return Err(AppError::BadRequest("test_name is required".into()));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, ProductTestRecordView>(
        r#"
        insert into public.product_test_records
          (organisation_id, product_id, assessment_id, test_name, test_standard, testing_laboratory,
           laboratory_accreditation_reference, test_date, test_result, result_summary, document_id, expires_at)
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
        returning id, product_id, assessment_id, test_name, test_standard, testing_laboratory,
                  laboratory_accreditation_reference, test_date, test_result, result_summary,
                  document_id, expires_at, verification_status, created_at
        "#,
    )
    .bind(org_id)
    .bind(product_id)
    .bind(req.assessment_id)
    .bind(req.test_name.trim())
    .bind(req.test_standard.as_deref().map(str::trim))
    .bind(req.testing_laboratory.as_deref().map(str::trim))
    .bind(req.laboratory_accreditation_reference.as_deref().map(str::trim))
    .bind(req.test_date)
    .bind(req.test_result.as_deref().map(str::trim))
    .bind(req.result_summary.as_deref().map(str::trim))
    .bind(req.document_id)
    .bind(req.expires_at)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn list_test_records(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, product_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<ProductTestRecordView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, ProductTestRecordView>(
        r#"
        select id, product_id, assessment_id, test_name, test_standard, testing_laboratory,
               laboratory_accreditation_reference, test_date, test_result, result_summary,
               document_id, expires_at, verification_status, created_at
        from public.product_test_records
        where organisation_id = $1 and product_id = $2
        order by created_at desc
        "#,
    )
    .bind(org_id)
    .bind(product_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn update_test_record(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, test_record_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UpdateTestRecordRequest>,
) -> Result<Json<ProductTestRecordView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, ProductTestRecordView>(
        r#"
        update public.product_test_records
        set
          verification_status = coalesce($3, verification_status),
          test_result = coalesce($4, test_result),
          result_summary = coalesce($5, result_summary),
          updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, product_id, assessment_id, test_name, test_standard, testing_laboratory,
                  laboratory_accreditation_reference, test_date, test_result, result_summary,
                  document_id, expires_at, verification_status, created_at
        "#,
    )
    .bind(test_record_id)
    .bind(org_id)
    .bind(req.verification_status.as_deref())
    .bind(req.test_result.as_deref().map(str::trim))
    .bind(req.result_summary.as_deref().map(str::trim))
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("test record not found".into()))?;

    tx.commit().await?;
    Ok(Json(row))
}

pub async fn delete_test_record(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, test_record_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let deleted = sqlx::query(
        "delete from public.product_test_records where id = $1 and organisation_id = $2",
    )
    .bind(test_record_id)
    .bind(org_id)
    .execute(&mut *tx)
    .await?;

    if deleted.rows_affected() == 0 {
        return Err(AppError::NotFound("test record not found".into()));
    }

    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
