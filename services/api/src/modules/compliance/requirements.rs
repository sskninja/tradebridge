use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

use super::models::ComplianceRequirementView;

#[derive(Debug, Deserialize)]
pub struct RequirementsQuery {
    pub jurisdiction: Option<String>,
    pub requirement_type: Option<String>,
    pub requirement_category: Option<String>,
}

pub async fn list_requirements(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<RequirementsQuery>,
) -> Result<Json<Vec<ComplianceRequirementView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, ComplianceRequirementView>(
        r#"
        select r.id, r.requirement_code, r.requirement_name, r.description,
               r.requirement_category, r.requirement_type, r.jurisdiction,
               r.source_location, r.effective_from, r.effective_to, r.verification_status,
               s.source_name, s.source_url
        from public.compliance_requirements r
        left join public.compliance_sources s on s.id = r.source_id
        where r.requirement_code is not null
          and ($1::text is null or r.jurisdiction = $1)
          and ($2::text is null or r.requirement_type = $2)
          and ($3::text is null or r.requirement_category = $3)
        order by r.requirement_code asc
        "#,
    )
    .bind(q.jurisdiction.as_deref().filter(|s| !s.is_empty()))
    .bind(q.requirement_type.as_deref().filter(|s| !s.is_empty()))
    .bind(q.requirement_category.as_deref().filter(|s| !s.is_empty()))
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn get_requirement(
    State(state): State<AppState>,
    user: AuthUser,
    Path(req_id): Path<Uuid>,
) -> Result<Json<ComplianceRequirementView>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, ComplianceRequirementView>(
        r#"
        select r.id, r.requirement_code, r.requirement_name, r.description,
               r.requirement_category, r.requirement_type, r.jurisdiction,
               r.source_location, r.effective_from, r.effective_to, r.verification_status,
               s.source_name, s.source_url
        from public.compliance_requirements r
        left join public.compliance_sources s on s.id = r.source_id
        where r.id = $1
        "#,
    )
    .bind(req_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("requirement not found".into()))?;

    tx.commit().await?;
    Ok(Json(row))
}
