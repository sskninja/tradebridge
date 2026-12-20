use axum::{
    extract::{Query, State},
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

use super::models::OriginRuleView;

#[derive(Debug, Deserialize)]
pub struct OriginRulesQuery {
    pub agreement_id: Option<Uuid>,
    pub classification_system: Option<String>,
    pub classification_code: Option<String>,
}

pub async fn list_origin_rules(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<OriginRulesQuery>,
) -> Result<Json<Vec<OriginRuleView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, OriginRuleView>(
        r#"
        select id, agreement_id, classification_system, classification_code,
               product_description, rule_type, rule_text, source_location, verification_status
        from public.origin_rules
        where ($1::uuid is null or agreement_id = $1)
          and ($2::text is null or classification_system = $2)
          and ($3::text is null or classification_code = $3)
        order by created_at desc
        "#,
    )
    .bind(q.agreement_id)
    .bind(q.classification_system.as_deref().filter(|s| !s.is_empty()))
    .bind(q.classification_code.as_deref().filter(|s| !s.is_empty()))
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}
