pub mod evaluator;
pub mod rules;

use std::collections::HashMap;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

use self::{evaluator::evaluate_formula, rules::evaluate_business_rule};

#[derive(Debug, Serialize, FromRow)]
pub struct FormulaDefinition {
    pub id: Uuid,
    pub organisation_id: Uuid,
    pub formula_key: String,
    pub name: String,
    pub description: Option<String>,
    pub category: String,
    pub input_variables: serde_json::Value,
    pub output_unit: String,
    pub expression: String,
    pub version_number: i32,
    pub parent_version_id: Option<Uuid>,
    pub status: String,
    pub effective_from: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct BusinessRuleRow {
    pub id: Uuid,
    pub organisation_id: Uuid,
    pub rule_key: String,
    pub name: String,
    pub description: Option<String>,
    pub category: String,
    pub trigger_event: String,
    pub condition_field: String,
    pub condition_operator: String,
    pub condition_value: String,
    pub action_type: String,
    pub priority: i32,
    pub enabled: bool,
    pub version_number: i32,
    pub effective_from: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ConfigChangeHistoryRow {
    pub id: Uuid,
    pub organisation_id: Uuid,
    pub config_type: String,
    pub config_id: Uuid,
    pub config_key: String,
    pub previous_version: Option<i32>,
    pub new_version: i32,
    pub approval_status: String,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateFormulaRequest {
    pub formula_key: String,
    pub name: String,
    pub description: Option<String>,
    pub category: String,
    pub input_variables: Vec<String>,
    pub output_unit: Option<String>,
    pub expression: String,
    pub effective_from: Option<NaiveDate>,
}

#[derive(Debug, Deserialize)]
pub struct TestFormulaRequest {
    pub inputs: HashMap<String, f64>,
}

#[derive(Debug, Serialize)]
pub struct TestFormulaResponse {
    pub formula_id: Uuid,
    pub version_number: i32,
    pub result: f64,
    pub output_unit: String,
    pub published_comparison: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct CreateBusinessRuleRequest {
    pub rule_key: String,
    pub name: String,
    pub description: Option<String>,
    pub category: String,
    pub trigger_event: String,
    pub condition_field: String,
    pub condition_operator: String,
    pub condition_value: String,
    pub action_type: String,
    pub priority: Option<i32>,
    pub effective_from: Option<NaiveDate>,
}

#[derive(Debug, Deserialize)]
pub struct TestRuleRequest {
    pub sample_record: serde_json::Value,
}

#[derive(Debug, Serialize)]
pub struct TestRuleResponse {
    pub matched: bool,
    pub action_type: String,
}

pub async fn list_formulas(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<Vec<FormulaDefinition>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, FormulaDefinition>(
        r#"
        select id, organisation_id, formula_key, name, description, category,
               input_variables, output_unit, expression, version_number,
               parent_version_id, status, effective_from, created_at, updated_at
        from public.formula_definitions
        where organisation_id = $1
        order by formula_key asc, version_number desc
        "#,
    )
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn create_formula(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<CreateFormulaRequest>,
) -> Result<(StatusCode, Json<FormulaDefinition>), AppError> {
    if req.formula_key.trim().is_empty() || req.name.trim().is_empty() {
        return Err(AppError::BadRequest(
            "formula_key and name are required".into(),
        ));
    }

    // Validate expression syntax with dummy 1.0 inputs before saving
    let dummy_inputs: HashMap<String, f64> = req
        .input_variables
        .iter()
        .map(|k| (k.clone(), 1.0))
        .collect();
    evaluate_formula(&req.expression, &req.input_variables, &dummy_inputs)
        .map_err(AppError::BadRequest)?;

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let next_ver: i32 = sqlx::query_scalar::<_, Option<i32>>(
        "select max(version_number) from public.formula_definitions where organisation_id = $1 and formula_key = $2",
    )
    .bind(org_id)
    .bind(req.formula_key.trim())
    .fetch_one(&mut *tx)
    .await?
    .unwrap_or(0)
        + 1;

    let vars_json = serde_json::to_value(&req.input_variables).unwrap_or_default();
    let row = sqlx::query_as::<_, FormulaDefinition>(
        r#"
        insert into public.formula_definitions (
          organisation_id, formula_key, name, description, category,
          input_variables, output_unit, expression, version_number,
          status, effective_from, created_by, updated_by
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, 'DRAFT', $10, $11, $11)
        returning id, organisation_id, formula_key, name, description, category,
                  input_variables, output_unit, expression, version_number,
                  parent_version_id, status, effective_from, created_at, updated_at
        "#,
    )
    .bind(org_id)
    .bind(req.formula_key.trim())
    .bind(req.name.trim())
    .bind(req.description.as_deref())
    .bind(req.category.trim())
    .bind(vars_json)
    .bind(req.output_unit.as_deref().unwrap_or("EUR"))
    .bind(req.expression.trim())
    .bind(next_ver)
    .bind(req.effective_from)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        insert into public.configuration_change_history (
          organisation_id, config_type, config_id, config_key, previous_version, new_version, approval_status, reason, actor_user_id
        )
        values ($1, 'FORMULA', $2, $3, $4, $5, 'DRAFT', 'Created formula draft', $6)
        "#,
    )
    .bind(org_id)
    .bind(row.id)
    .bind(&row.formula_key)
    .bind(if next_ver > 1 { Some(next_ver - 1) } else { None })
    .bind(next_ver)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn test_formula(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, formula_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<TestFormulaRequest>,
) -> Result<Json<TestFormulaResponse>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let formula = sqlx::query_as::<_, FormulaDefinition>(
        r#"
        select id, organisation_id, formula_key, name, description, category,
               input_variables, output_unit, expression, version_number,
               parent_version_id, status, effective_from, created_at, updated_at
        from public.formula_definitions
        where id = $1 and organisation_id = $2
        "#,
    )
    .bind(formula_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Formula not found".into()))?;

    let vars: Vec<String> = serde_json::from_value(formula.input_variables).unwrap_or_default();
    let result =
        evaluate_formula(&formula.expression, &vars, &req.inputs).map_err(AppError::BadRequest)?;

    let published: Option<(String, serde_json::Value)> = sqlx::query_as(
        r#"
        select expression, input_variables
        from public.formula_definitions
        where organisation_id = $1 and formula_key = $2 and status = 'PUBLISHED'
        order by version_number desc
        limit 1
        "#,
    )
    .bind(org_id)
    .bind(&formula.formula_key)
    .fetch_optional(&mut *tx)
    .await?;

    let published_comparison = published.and_then(|(expr, vars_json)| {
        let p_vars: Vec<String> = serde_json::from_value(vars_json).unwrap_or_default();
        evaluate_formula(&expr, &p_vars, &req.inputs).ok()
    });

    tx.commit().await?;
    Ok(Json(TestFormulaResponse {
        formula_id: formula.id,
        version_number: formula.version_number,
        result,
        output_unit: formula.output_unit,
        published_comparison,
    }))
}

pub async fn transition_formula(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, formula_id)): Path<(Uuid, Uuid)>,
    next_status: &str,
) -> Result<Json<FormulaDefinition>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    if next_status == "PUBLISHED" {
        let role: Option<String> = sqlx::query_scalar(
            "select role from public.organisation_members where organisation_id = $1 and user_id = $2",
        )
        .bind(org_id)
        .bind(user.user_id)
        .fetch_optional(&mut *tx)
        .await?;

        if !matches!(role.as_deref(), Some("OWNER" | "ADMIN")) {
            return Err(AppError::Forbidden(
                "Only OWNER or ADMIN can publish formulas".into(),
            ));
        }
    }

    let updated = sqlx::query_as::<_, FormulaDefinition>(
        r#"
        update public.formula_definitions
        set status = $3,
            published_by = case when $3 = 'PUBLISHED' then $4 else published_by end,
            published_at = case when $3 = 'PUBLISHED' then now() else published_at end,
            updated_by = $4,
            updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, organisation_id, formula_key, name, description, category,
                  input_variables, output_unit, expression, version_number,
                  parent_version_id, status, effective_from, created_at, updated_at
        "#,
    )
    .bind(formula_id)
    .bind(org_id)
    .bind(next_status)
    .bind(user.user_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Formula not found".into()))?;

    sqlx::query(
        r#"
        insert into public.configuration_change_history (
          organisation_id, config_type, config_id, config_key, previous_version, new_version, approval_status, reason, actor_user_id
        )
        values ($1, 'FORMULA', $2, $3, null, $4, $5, $6, $7)
        "#,
    )
    .bind(org_id)
    .bind(updated.id)
    .bind(&updated.formula_key)
    .bind(updated.version_number)
    .bind(next_status)
    .bind(format!("Transitioned formula to {next_status}"))
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(updated))
}

pub async fn list_business_rules(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<Vec<BusinessRuleRow>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, BusinessRuleRow>(
        r#"
        select id, organisation_id, rule_key, name, description, category,
               trigger_event, condition_field, condition_operator, condition_value,
               action_type, priority, enabled, version_number, effective_from, created_at
        from public.business_rules
        where organisation_id = $1
        order by priority asc, created_at desc
        "#,
    )
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn create_business_rule(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<CreateBusinessRuleRequest>,
) -> Result<(StatusCode, Json<BusinessRuleRow>), AppError> {
    if req.rule_key.trim().is_empty() || req.name.trim().is_empty() {
        return Err(AppError::BadRequest(
            "rule_key and name are required".into(),
        ));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let next_ver: i32 = sqlx::query_scalar::<_, Option<i32>>(
        "select max(version_number) from public.business_rules where organisation_id = $1 and rule_key = $2",
    )
    .bind(org_id)
    .bind(req.rule_key.trim())
    .fetch_one(&mut *tx)
    .await?
    .unwrap_or(0)
        + 1;

    let row = sqlx::query_as::<_, BusinessRuleRow>(
        r#"
        insert into public.business_rules (
          organisation_id, rule_key, name, description, category,
          trigger_event, condition_field, condition_operator, condition_value,
          action_type, priority, enabled, version_number, effective_from, created_by, updated_by
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, true, $12, $13, $14, $14)
        returning id, organisation_id, rule_key, name, description, category,
                  trigger_event, condition_field, condition_operator, condition_value,
                  action_type, priority, enabled, version_number, effective_from, created_at
        "#,
    )
    .bind(org_id)
    .bind(req.rule_key.trim())
    .bind(req.name.trim())
    .bind(req.description.as_deref())
    .bind(req.category.trim())
    .bind(req.trigger_event.trim())
    .bind(req.condition_field.trim())
    .bind(req.condition_operator.trim())
    .bind(req.condition_value.trim())
    .bind(req.action_type.trim())
    .bind(req.priority.unwrap_or(100))
    .bind(next_ver)
    .bind(req.effective_from)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        insert into public.configuration_change_history (
          organisation_id, config_type, config_id, config_key, previous_version, new_version, approval_status, reason, actor_user_id
        )
        values ($1, 'BUSINESS_RULE', $2, $3, $4, $5, 'PUBLISHED', 'Created business rule', $6)
        "#,
    )
    .bind(org_id)
    .bind(row.id)
    .bind(&row.rule_key)
    .bind(if next_ver > 1 { Some(next_ver - 1) } else { None })
    .bind(next_ver)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn test_business_rule(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, rule_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<TestRuleRequest>,
) -> Result<Json<TestRuleResponse>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rule = sqlx::query_as::<_, BusinessRuleRow>(
        r#"
        select id, organisation_id, rule_key, name, description, category,
               trigger_event, condition_field, condition_operator, condition_value,
               action_type, priority, enabled, version_number, effective_from, created_at
        from public.business_rules
        where id = $1 and organisation_id = $2
        "#,
    )
    .bind(rule_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Business rule not found".into()))?;

    let matched = evaluate_business_rule(
        &rule.condition_field,
        &rule.condition_operator,
        &rule.condition_value,
        &req.sample_record,
    )
    .map_err(AppError::BadRequest)?;

    tx.commit().await?;
    Ok(Json(TestRuleResponse {
        matched,
        action_type: rule.action_type,
    }))
}

pub async fn toggle_business_rule(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, rule_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<BusinessRuleRow>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let updated = sqlx::query_as::<_, BusinessRuleRow>(
        r#"
        update public.business_rules
        set enabled = not enabled, updated_by = $3, updated_at = now()
        where id = $1 and organisation_id = $2
        returning id, organisation_id, rule_key, name, description, category,
                  trigger_event, condition_field, condition_operator, condition_value,
                  action_type, priority, enabled, version_number, effective_from, created_at
        "#,
    )
    .bind(rule_id)
    .bind(org_id)
    .bind(user.user_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Business rule not found".into()))?;

    tx.commit().await?;
    Ok(Json(updated))
}

pub async fn list_configuration_history(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<Vec<ConfigChangeHistoryRow>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, ConfigChangeHistoryRow>(
        r#"
        select id, organisation_id, config_type, config_id, config_key,
               previous_version, new_version, approval_status, reason, created_at
        from public.configuration_change_history
        where organisation_id = $1
        order by created_at desc
        limit 100
        "#,
    )
    .bind(org_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/organisations/{org_id}/formulas",
            get(list_formulas).post(create_formula),
        )
        .route(
            "/v1/organisations/{org_id}/formulas/{formula_id}/test",
            post(test_formula),
        )
        .route(
            "/v1/organisations/{org_id}/formulas/{formula_id}/submit-review",
            post(
                |s: State<AppState>, u: AuthUser, p: Path<(Uuid, Uuid)>| async move {
                    transition_formula(s, u, p, "IN_REVIEW").await
                },
            ),
        )
        .route(
            "/v1/organisations/{org_id}/formulas/{formula_id}/publish",
            post(
                |s: State<AppState>, u: AuthUser, p: Path<(Uuid, Uuid)>| async move {
                    transition_formula(s, u, p, "PUBLISHED").await
                },
            ),
        )
        .route(
            "/v1/organisations/{org_id}/business-rules",
            get(list_business_rules).post(create_business_rule),
        )
        .route(
            "/v1/organisations/{org_id}/business-rules/{rule_id}/test",
            post(test_business_rule),
        )
        .route(
            "/v1/organisations/{org_id}/business-rules/{rule_id}/toggle",
            post(toggle_business_rule),
        )
        .route(
            "/v1/organisations/{org_id}/configuration-history",
            get(list_configuration_history),
        )
}
