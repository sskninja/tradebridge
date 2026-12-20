pub mod validation;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

use self::validation::{parse_tariff_csv, validate_import_rows, TariffImportRow};

#[derive(Debug, Serialize, FromRow)]
pub struct OfficialSource {
    pub id: Uuid,
    pub source_name: String,
    pub publishing_authority: String,
    pub source_category: String,
    pub official_url: String,
    pub jurisdiction: String,
    pub country_or_bloc: String,
    pub dataset_identifier: Option<String>,
    pub publication_date: Option<NaiveDate>,
    pub effective_from: Option<NaiveDate>,
    pub effective_to: Option<NaiveDate>,
    pub retrieved_at: DateTime<Utc>,
    pub last_verified_at: Option<DateTime<Utc>>,
    pub version: String,
    pub source_format: String,
    pub verification_status: String,
    pub superseded_by: Option<Uuid>,
    pub owner_role: String,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DatasetVersion {
    pub id: Uuid,
    pub dataset_category: String,
    pub version_tag: String,
    pub official_source_id: Option<Uuid>,
    pub effective_from: NaiveDate,
    pub effective_to: Option<NaiveDate>,
    pub status: String,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DataImportJob {
    pub id: Uuid,
    pub dataset_category: String,
    pub source_format: String,
    pub official_source_id: Option<Uuid>,
    pub dataset_version_id: Option<Uuid>,
    pub filename: Option<String>,
    pub status: String,
    pub total_rows: i32,
    pub valid_rows: i32,
    pub invalid_rows: i32,
    pub duplicate_rows: i32,
    pub conflict_rows: i32,
    pub created_at: DateTime<Utc>,
    pub committed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DataImportErrorRow {
    pub id: Uuid,
    pub import_job_id: Uuid,
    pub row_number: i32,
    pub field_name: Option<String>,
    pub error_code: String,
    pub error_message: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct SourceCheckLog {
    pub id: Uuid,
    pub official_source_id: Uuid,
    pub checked_at: DateTime<Utc>,
    pub check_mode: String,
    pub availability_status: String,
    pub content_fingerprint: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateOfficialSourceRequest {
    pub source_name: String,
    pub publishing_authority: String,
    pub source_category: String,
    pub official_url: String,
    pub jurisdiction: String,
    pub country_or_bloc: String,
    pub dataset_identifier: Option<String>,
    pub publication_date: Option<NaiveDate>,
    pub effective_from: Option<NaiveDate>,
    pub effective_to: Option<NaiveDate>,
    pub version: Option<String>,
    pub source_format: Option<String>,
    pub verification_status: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateOfficialSourceRequest {
    pub verification_status: Option<String>,
    pub effective_from: Option<NaiveDate>,
    pub effective_to: Option<NaiveDate>,
    pub superseded_by: Option<Uuid>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RecordSourceCheckRequest {
    pub availability_status: String,
    pub check_mode: Option<String>,
    pub content_fingerprint: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateDatasetVersionRequest {
    pub dataset_category: String,
    pub version_tag: String,
    pub official_source_id: Option<Uuid>,
    pub effective_from: NaiveDate,
    pub effective_to: Option<NaiveDate>,
    pub status: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PreviewImportRequest {
    pub dataset_category: String,
    pub source_format: String,
    pub official_source_id: Option<Uuid>,
    pub dataset_version_id: Option<Uuid>,
    pub filename: Option<String>,
    pub payload: String,
}

#[derive(Debug, Serialize)]
pub struct PreviewImportResponse {
    pub job: DataImportJob,
    pub errors: Vec<DataImportErrorRow>,
}

async fn require_internal_admin(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
) -> Result<(), AppError> {
    let exists: Option<Uuid> =
        sqlx::query_scalar("select user_id from public.internal_admins where user_id = $1")
            .bind(user_id)
            .fetch_optional(&mut **tx)
            .await?;

    if exists.is_none() {
        return Err(AppError::Forbidden(
            "Internal data administration requires internal_admins role".into(),
        ));
    }
    Ok(())
}

pub async fn list_official_sources(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<OfficialSource>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, OfficialSource>(
        r#"
        select id, source_name, publishing_authority, source_category, official_url,
               jurisdiction, country_or_bloc, dataset_identifier, publication_date,
               effective_from, effective_to, retrieved_at, last_verified_at, version,
               source_format, verification_status, superseded_by, owner_role, notes
        from public.official_sources
        order by source_name asc
        "#,
    )
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn list_dataset_versions(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<DatasetVersion>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, DatasetVersion>(
        r#"
        select id, dataset_category, version_tag, official_source_id,
               effective_from, effective_to, status, notes, created_at
        from public.dataset_versions
        order by created_at desc
        "#,
    )
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn create_official_source(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateOfficialSourceRequest>,
) -> Result<(StatusCode, Json<OfficialSource>), AppError> {
    if req.source_name.trim().is_empty() || req.official_url.trim().is_empty() {
        return Err(AppError::BadRequest(
            "source_name and official_url are required".into(),
        ));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    require_internal_admin(&mut tx, user.user_id).await?;

    let status = req.verification_status.as_deref().unwrap_or("UNVERIFIED");
    let source = sqlx::query_as::<_, OfficialSource>(
        r#"
        insert into public.official_sources (
          source_name, publishing_authority, source_category, official_url,
          jurisdiction, country_or_bloc, dataset_identifier, publication_date,
          effective_from, effective_to, version, source_format, verification_status,
          last_verified_at, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13,
                case when $13 = 'VERIFIED' then now() else null end, $14)
        returning id, source_name, publishing_authority, source_category, official_url,
                  jurisdiction, country_or_bloc, dataset_identifier, publication_date,
                  effective_from, effective_to, retrieved_at, last_verified_at, version,
                  source_format, verification_status, superseded_by, owner_role, notes
        "#,
    )
    .bind(req.source_name.trim())
    .bind(req.publishing_authority.trim())
    .bind(req.source_category.trim())
    .bind(req.official_url.trim())
    .bind(req.jurisdiction.trim())
    .bind(req.country_or_bloc.trim())
    .bind(req.dataset_identifier.as_deref())
    .bind(req.publication_date)
    .bind(req.effective_from)
    .bind(req.effective_to)
    .bind(req.version.as_deref().unwrap_or("1.0"))
    .bind(req.source_format.as_deref().unwrap_or("HTML"))
    .bind(status)
    .bind(req.notes.as_deref())
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(source)))
}

pub async fn update_official_source(
    State(state): State<AppState>,
    user: AuthUser,
    Path(source_id): Path<Uuid>,
    Json(req): Json<UpdateOfficialSourceRequest>,
) -> Result<Json<OfficialSource>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    require_internal_admin(&mut tx, user.user_id).await?;

    let updated = sqlx::query_as::<_, OfficialSource>(
        r#"
        update public.official_sources
        set verification_status = coalesce($2, verification_status),
            effective_from = coalesce($3, effective_from),
            effective_to = coalesce($4, effective_to),
            superseded_by = coalesce($5, superseded_by),
            notes = coalesce($6, notes),
            last_verified_at = case when $2 = 'VERIFIED' then now() else last_verified_at end,
            updated_at = now()
        where id = $1
        returning id, source_name, publishing_authority, source_category, official_url,
                  jurisdiction, country_or_bloc, dataset_identifier, publication_date,
                  effective_from, effective_to, retrieved_at, last_verified_at, version,
                  source_format, verification_status, superseded_by, owner_role, notes
        "#,
    )
    .bind(source_id)
    .bind(req.verification_status.as_deref())
    .bind(req.effective_from)
    .bind(req.effective_to)
    .bind(req.superseded_by)
    .bind(req.notes.as_deref())
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Official source not found".into()))?;

    tx.commit().await?;
    Ok(Json(updated))
}

pub async fn record_source_check(
    State(state): State<AppState>,
    user: AuthUser,
    Path(source_id): Path<Uuid>,
    Json(req): Json<RecordSourceCheckRequest>,
) -> Result<(StatusCode, Json<SourceCheckLog>), AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    require_internal_admin(&mut tx, user.user_id).await?;

    let log = sqlx::query_as::<_, SourceCheckLog>(
        r#"
        insert into public.source_check_logs (
          official_source_id, checked_by, check_mode, availability_status, content_fingerprint, notes
        )
        values ($1, $2, $3, $4, $5, $6)
        returning id, official_source_id, checked_at, check_mode, availability_status, content_fingerprint, notes
        "#,
    )
    .bind(source_id)
    .bind(user.user_id)
    .bind(req.check_mode.as_deref().unwrap_or("MANUAL"))
    .bind(req.availability_status.trim())
    .bind(req.content_fingerprint.as_deref())
    .bind(req.notes.as_deref())
    .fetch_one(&mut *tx)
    .await?;

    // If source changed or is unavailable, flag for review without overwriting legal data
    if req.availability_status == "CHANGED_NEEDS_REVIEW" {
        sqlx::query(
            "update public.official_sources set verification_status = 'OUTDATED', updated_at = now() where id = $1",
        )
        .bind(source_id)
        .execute(&mut *tx)
        .await?;
    } else if req.availability_status == "UNAVAILABLE" {
        sqlx::query(
            "update public.official_sources set verification_status = 'UNAVAILABLE', updated_at = now() where id = $1",
        )
        .bind(source_id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(log)))
}

pub async fn list_source_checks(
    State(state): State<AppState>,
    user: AuthUser,
    Path(source_id): Path<Uuid>,
) -> Result<Json<Vec<SourceCheckLog>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    require_internal_admin(&mut tx, user.user_id).await?;

    let logs = sqlx::query_as::<_, SourceCheckLog>(
        r#"
        select id, official_source_id, checked_at, check_mode, availability_status, content_fingerprint, notes
        from public.source_check_logs
        where official_source_id = $1
        order by checked_at desc
        "#,
    )
    .bind(source_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(logs))
}

pub async fn create_dataset_version(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateDatasetVersionRequest>,
) -> Result<(StatusCode, Json<DatasetVersion>), AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    require_internal_admin(&mut tx, user.user_id).await?;

    let row = sqlx::query_as::<_, DatasetVersion>(
        r#"
        insert into public.dataset_versions (
          dataset_category, version_tag, official_source_id, effective_from, effective_to, status, imported_by, notes
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        returning id, dataset_category, version_tag, official_source_id, effective_from, effective_to, status, notes, created_at
        "#,
    )
    .bind(req.dataset_category.trim())
    .bind(req.version_tag.trim())
    .bind(req.official_source_id)
    .bind(req.effective_from)
    .bind(req.effective_to)
    .bind(req.status.as_deref().unwrap_or("DRAFT"))
    .bind(user.user_id)
    .bind(req.notes.as_deref())
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn list_import_jobs(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<DataImportJob>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    require_internal_admin(&mut tx, user.user_id).await?;

    let jobs = sqlx::query_as::<_, DataImportJob>(
        r#"
        select id, dataset_category, source_format, official_source_id, dataset_version_id,
               filename, status, total_rows, valid_rows, invalid_rows, duplicate_rows,
               conflict_rows, created_at, committed_at
        from public.data_import_jobs
        order by created_at desc
        limit 50
        "#,
    )
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(jobs))
}

pub async fn preview_import(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<PreviewImportRequest>,
) -> Result<(StatusCode, Json<PreviewImportResponse>), AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    require_internal_admin(&mut tx, user.user_id).await?;

    let parsed_rows: Vec<TariffImportRow> = match req.source_format.as_str() {
        "CSV" => parse_tariff_csv(&req.payload).map_err(AppError::BadRequest)?,
        "JSON" => serde_json::from_str(&req.payload)
            .map_err(|e| AppError::BadRequest(format!("Invalid JSON payload: {e}")))?,
        _ => {
            return Err(AppError::BadRequest(
                "source_format must be CSV or JSON".into(),
            ))
        }
    };

    let summary = validate_import_rows(&parsed_rows);
    let preview_json = serde_json::to_value(&summary.valid_rows).unwrap_or_default();

    let job = sqlx::query_as::<_, DataImportJob>(
        r#"
        insert into public.data_import_jobs (
          dataset_category, source_format, official_source_id, dataset_version_id,
          filename, status, total_rows, valid_rows, invalid_rows, duplicate_rows,
          conflict_rows, preview_payload, created_by
        )
        values ($1, $2, $3, $4, $5, 'PREVIEWED', $6, $7, $8, $9, 0, $10, $11)
        returning id, dataset_category, source_format, official_source_id, dataset_version_id,
                  filename, status, total_rows, valid_rows, invalid_rows, duplicate_rows,
                  conflict_rows, created_at, committed_at
        "#,
    )
    .bind(req.dataset_category.trim())
    .bind(req.source_format.trim())
    .bind(req.official_source_id)
    .bind(req.dataset_version_id)
    .bind(req.filename.as_deref())
    .bind(summary.total_rows as i32)
    .bind(summary.valid_rows.len() as i32)
    .bind(summary.errors.len() as i32)
    .bind(summary.duplicate_rows as i32)
    .bind(preview_json)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    let mut error_rows = Vec::new();
    for err in summary.errors {
        let row = sqlx::query_as::<_, DataImportErrorRow>(
            r#"
            insert into public.data_import_errors (
              import_job_id, row_number, field_name, error_code, error_message
            )
            values ($1, $2, $3, $4, $5)
            returning id, import_job_id, row_number, field_name, error_code, error_message
            "#,
        )
        .bind(job.id)
        .bind(err.row_number)
        .bind(err.field_name.as_deref())
        .bind(&err.error_code)
        .bind(&err.error_message)
        .fetch_one(&mut *tx)
        .await?;
        error_rows.push(row);
    }

    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(PreviewImportResponse {
            job,
            errors: error_rows,
        }),
    ))
}

pub async fn commit_import(
    State(state): State<AppState>,
    user: AuthUser,
    Path(job_id): Path<Uuid>,
) -> Result<Json<DataImportJob>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    require_internal_admin(&mut tx, user.user_id).await?;

    let row_info: Option<(String, i32, Option<Uuid>, Option<Uuid>, serde_json::Value)> =
        sqlx::query_as(
            "select status, invalid_rows, official_source_id, dataset_version_id, preview_payload from public.data_import_jobs where id = $1",
        )
        .bind(job_id)
        .fetch_optional(&mut *tx)
        .await?;

    let (status, invalid_rows, source_id, version_id, payload) =
        row_info.ok_or_else(|| AppError::NotFound("Import job not found".into()))?;

    if status != "PREVIEWED" {
        return Err(AppError::BadRequest(format!(
            "Import job in status {status} cannot be committed"
        )));
    }
    if invalid_rows > 0 {
        return Err(AppError::BadRequest(
            "Cannot commit import job with validation errors".into(),
        ));
    }

    let rows: Vec<TariffImportRow> = serde_json::from_value(payload)
        .map_err(|e| AppError::BadRequest(format!("Corrupt preview payload: {e}")))?;

    for r in rows {
        let corridor = format!(
            "{}->{}",
            r.origin_country.trim().to_ascii_uppercase(),
            r.destination_country.trim().to_ascii_uppercase()
        );
        let eff_from = NaiveDate::parse_from_str(r.effective_from.trim(), "%Y-%m-%d")
            .map_err(|_| AppError::BadRequest("Invalid effective_from".into()))?;
        let eff_to = r
            .effective_to
            .as_deref()
            .filter(|s| !s.is_empty())
            .and_then(|s| NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok());

        sqlx::query(
            r#"
            insert into public.tariff_records (
              corridor, cn_code, classification_system, classification_code,
              origin_country, destination_country, rate_type, mfn_rate_bps, fta_rate_bps,
              staging_category, effective_from, effective_to, valid_from, valid_to,
              verification_status, official_source_id, dataset_version_id, notes
            )
            values ($1, $2, $3, $2, $4, $5, $6, $7, $8, $9, $10, $11, $10, $11, $12, $13, $14, $15)
            "#,
        )
        .bind(&corridor)
        .bind(r.classification_code.trim())
        .bind(r.classification_system.trim())
        .bind(r.origin_country.trim().to_ascii_uppercase())
        .bind(r.destination_country.trim().to_ascii_uppercase())
        .bind(r.rate_type.trim())
        .bind(r.mfn_rate_bps)
        .bind(r.fta_rate_bps)
        .bind(r.staging_category.as_deref().unwrap_or("UNSPECIFIED"))
        .bind(eff_from)
        .bind(eff_to)
        .bind(
            r.verification_status
                .as_deref()
                .unwrap_or("REQUIRES_SOURCE_VERIFICATION"),
        )
        .bind(source_id)
        .bind(version_id)
        .bind(r.notes.as_deref())
        .execute(&mut *tx)
        .await?;
    }

    let updated = sqlx::query_as::<_, DataImportJob>(
        r#"
        update public.data_import_jobs
        set status = 'COMMITTED', committed_by = $2, committed_at = now()
        where id = $1
        returning id, dataset_category, source_format, official_source_id, dataset_version_id,
                  filename, status, total_rows, valid_rows, invalid_rows, duplicate_rows,
                  conflict_rows, created_at, committed_at
        "#,
    )
    .bind(job_id)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        insert into public.trade_data_audit_log (entity_type, entity_id, action, actor_user_id, new_state)
        values ('DATA_IMPORT_JOB', $1, 'COMMITTED', $2, jsonb_build_object('valid_rows', $3))
        "#,
    )
    .bind(job_id)
    .bind(user.user_id)
    .bind(updated.valid_rows)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(updated))
}

pub async fn get_import_errors(
    State(state): State<AppState>,
    user: AuthUser,
    Path(job_id): Path<Uuid>,
) -> Result<Json<Vec<DataImportErrorRow>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;
    require_internal_admin(&mut tx, user.user_id).await?;

    let rows = sqlx::query_as::<_, DataImportErrorRow>(
        r#"
        select id, import_job_id, row_number, field_name, error_code, error_message
        from public.data_import_errors
        where import_job_id = $1
        order by row_number asc
        "#,
    )
    .bind(job_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/trade-data/sources", get(list_official_sources))
        .route(
            "/v1/trade-data/dataset-versions",
            get(list_dataset_versions),
        )
        .route(
            "/v1/internal/data-admin/sources",
            post(create_official_source),
        )
        .route(
            "/v1/internal/data-admin/sources/{source_id}",
            patch(update_official_source),
        )
        .route(
            "/v1/internal/data-admin/sources/{source_id}/check",
            post(record_source_check),
        )
        .route(
            "/v1/internal/data-admin/sources/{source_id}/checks",
            get(list_source_checks),
        )
        .route(
            "/v1/internal/data-admin/dataset-versions",
            post(create_dataset_version),
        )
        .route("/v1/internal/data-admin/imports", get(list_import_jobs))
        .route(
            "/v1/internal/data-admin/imports/preview",
            post(preview_import),
        )
        .route(
            "/v1/internal/data-admin/imports/{job_id}/commit",
            post(commit_import),
        )
        .route(
            "/v1/internal/data-admin/imports/{job_id}/errors",
            get(get_import_errors),
        )
}
