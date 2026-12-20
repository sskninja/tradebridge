use sqlx::{PgPool, Postgres, Transaction};

use crate::{auth::AuthUser, error::AppError};

/// Starts a PostgreSQL transaction scoped to the authenticated user's JWT claims
/// so that Row Level Security (RLS) policies are enforced even when using a
/// privileged connection pool.
pub async fn begin_authed_tx<'a>(
    pool: &'a PgPool,
    user: &AuthUser,
) -> Result<Transaction<'a, Postgres>, AppError> {
    let mut tx = pool.begin().await?;
    let claims = serde_json::json!({
        "sub": user.user_id.to_string(),
        "role": "authenticated",
        "email": user.email,
    })
    .to_string();

    sqlx::query("select set_config('request.jwt.claims', $1, true)")
        .bind(&claims)
        .execute(&mut *tx)
        .await?;

    sqlx::query("set local role authenticated")
        .execute(&mut *tx)
        .await?;

    Ok(tx)
}

pub fn require_pool(db: &Option<PgPool>) -> Result<&PgPool, AppError> {
    db.as_ref()
        .ok_or_else(|| AppError::Internal("database pool is not configured".into()))
}
