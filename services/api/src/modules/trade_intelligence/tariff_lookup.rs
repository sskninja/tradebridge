use axum::{
    extract::{Query, State},
    Json,
};
use chrono::NaiveDate;
use serde::Deserialize;
use sqlx::FromRow;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

use super::{
    models::{AgreementLegalStatus, AgreementStatusView, TariffLookupResponse, TariffSourceInfo},
    tariff::{evaluate_tariff_lookup, AgreementContext, StoredTariffRow},
    validation::{validate_classification_system, validate_country},
};

#[derive(Debug, Deserialize)]
pub struct TariffLookupQuery {
    pub origin_country: String,
    pub destination_country: String,
    pub classification_system: String,
    pub classification_code: String,
    pub date: NaiveDate,
}

#[derive(FromRow)]
struct DbAgreementRow {
    legal_status: String,
    entered_into_force_at: Option<NaiveDate>,
    provisionally_applied_at: Option<NaiveDate>,
}

#[derive(FromRow)]
struct DbTariffRow {
    rate_type: Option<String>,
    rate_value: Option<f64>,
    rate_unit: Option<String>,
    currency_code: Option<String>,
    valid_from: Option<NaiveDate>,
    valid_to: Option<NaiveDate>,
    staging_category: Option<String>,
    verification_status: String,
    source_name: Option<String>,
    source_url: Option<String>,
    jurisdiction: Option<String>,
}

pub async fn get_agreement_status(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<AgreementStatusView>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, AgreementStatusView>(
        r#"
        select a.id, a.agreement_name, a.exporting_country, a.importing_country_or_region,
               a.legal_status, a.signed_at, a.entered_into_force_at, a.provisionally_applied_at,
               a.last_verified_at, s.source_name, s.source_url
        from public.trade_agreements a
        left join public.tariff_sources s on s.id = a.source_id
        order by a.created_at desc
        "#,
    )
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(rows))
}

pub async fn lookup_tariff(
    State(state): State<AppState>,
    user: AuthUser,
    Query(q): Query<TariffLookupQuery>,
) -> Result<Json<TariffLookupResponse>, AppError> {
    let origin = validate_country(&q.origin_country, "origin_country")?;
    let dest = validate_country(&q.destination_country, "destination_country")?;
    let system = validate_classification_system(&q.classification_system)?;
    let code = q.classification_code.trim();

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let db_agreement = sqlx::query_as::<_, DbAgreementRow>(
        r#"
        select legal_status, entered_into_force_at, provisionally_applied_at
        from public.trade_agreements
        where exporting_country = $1
        order by last_verified_at desc nulls last
        limit 1
        "#,
    )
    .bind(&origin)
    .fetch_optional(&mut *tx)
    .await?;

    let agreement_ctx = db_agreement.and_then(|row| {
        AgreementLegalStatus::from_db(&row.legal_status).map(|legal_status| AgreementContext {
            legal_status,
            effective_date: row.entered_into_force_at.or(row.provisionally_applied_at),
        })
    });

    let rows = sqlx::query_as::<_, DbTariffRow>(
        r#"
        select t.rate_type, t.rate_value::float8 as rate_value, t.rate_unit, t.currency_code,
               t.valid_from, t.valid_to, t.staging_category, t.verification_status,
               s.source_name, s.source_url, s.jurisdiction
        from public.tariff_records t
        left join public.tariff_sources s on s.id = t.source_id
        where t.classification_system = $1
          and t.classification_code = $2
          and t.origin_country = $3
          and (t.destination_country = $4 or t.destination_country = 'EU')
        "#,
    )
    .bind(&system)
    .bind(code)
    .bind(&origin)
    .bind(&dest)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;

    let mut mfn_rows = Vec::new();
    let mut fta_rows = Vec::new();
    for r in rows {
        let rate_type = r.rate_type.unwrap_or_else(|| "MFN".into());
        let stored = StoredTariffRow {
            rate_type: rate_type.clone(),
            rate_value_pct: r.rate_value,
            rate_unit: r.rate_unit,
            currency_code: r.currency_code,
            valid_from: r.valid_from,
            valid_to: r.valid_to,
            staging_category: r.staging_category,
            verification_status: r.verification_status,
            source: TariffSourceInfo {
                source_name: r
                    .source_name
                    .unwrap_or_else(|| "Official Tariff Schedule".into()),
                source_url: r.source_url.unwrap_or_default(),
                jurisdiction: r.jurisdiction,
                notes: None,
            },
        };
        if rate_type == "PREFERENTIAL" {
            fta_rows.push(stored);
        } else {
            mfn_rows.push(stored);
        }
    }

    Ok(Json(evaluate_tariff_lookup(
        &system,
        code,
        &origin,
        &dest,
        q.date,
        agreement_ctx.as_ref(),
        &mfn_rows,
        &fta_rows,
    )))
}
