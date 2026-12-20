use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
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

use super::validation::{
    from_minor_units, to_minor_units, validate_country, validate_currency_code,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CustomsValuationBasis {
    Cif,
    Fob,
}

#[derive(Debug, Deserialize)]
pub struct LandedCostRequest {
    pub product_id: Uuid,
    pub origin_country: String,
    pub destination_country: String,
    pub product_value: f64,
    pub currency_code: String,
    #[serde(default)]
    pub freight_cost: f64,
    #[serde(default)]
    pub insurance_cost: f64,
    #[serde(default)]
    pub other_costs: f64,
    pub valuation_basis: CustomsValuationBasis,
    pub verified_duty_rate_pct: Option<f64>,
    pub verified_vat_rate_pct: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct LandedCostBreakdown {
    pub goods_value: f64,
    pub freight: f64,
    pub insurance: f64,
    pub customs_value: f64,
    pub customs_duty: Option<f64>,
    pub import_vat: Option<f64>,
    pub other_costs: f64,
    pub estimated_landed_cost: Option<f64>,
    pub calculation_status: String,
    pub assumptions: serde_json::Value,
}

#[derive(Debug, Serialize, FromRow)]
pub struct SavedLandedCost {
    pub id: Uuid,
    pub organisation_id: Uuid,
    pub product_id: Uuid,
    pub origin_country: String,
    pub destination_country: String,
    pub product_value: f64,
    pub currency_code: String,
    pub freight_cost: f64,
    pub insurance_cost: f64,
    pub other_costs: f64,
    pub duty_amount: Option<f64>,
    pub import_vat_amount: Option<f64>,
    pub estimated_landed_cost: Option<f64>,
    pub calculation_status: String,
    pub assumptions: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

/// Deterministic decimal-safe landed-cost calculation using integer minor units (cents).
pub fn compute_landed_cost(req: &LandedCostRequest) -> Result<LandedCostBreakdown, AppError> {
    let goods_cents = to_minor_units(req.product_value, "product_value")?;
    let freight_cents = to_minor_units(req.freight_cost, "freight_cost")?;
    let insurance_cents = to_minor_units(req.insurance_cost, "insurance_cost")?;
    let other_cents = to_minor_units(req.other_costs, "other_costs")?;

    let customs_value_cents: i64 = match req.valuation_basis {
        CustomsValuationBasis::Cif => goods_cents + freight_cents + insurance_cents,
        CustomsValuationBasis::Fob => goods_cents,
    };

    let duty_cents = match req.verified_duty_rate_pct {
        Some(rate) => {
            if !(0.0..=200.0).contains(&rate) {
                return Err(AppError::BadRequest("duty rate must be in [0, 200]".into()));
            }
            let bps = (rate * 100.0).round() as i128;
            Some((((customs_value_cents as i128) * bps + 5000) / 10000) as i64)
        }
        None => None,
    };

    let vat_cents = match (duty_cents, req.verified_vat_rate_pct) {
        (Some(d), Some(vat_rate)) => {
            if !(0.0..=100.0).contains(&vat_rate) {
                return Err(AppError::BadRequest("VAT rate must be in [0, 100]".into()));
            }
            let vat_base = (customs_value_cents as i128) + (d as i128);
            let bps = (vat_rate * 100.0).round() as i128;
            Some(((vat_base * bps + 5000) / 10000) as i64)
        }
        _ => None,
    };

    let (estimated_landed_cost, status) = match (duty_cents, vat_cents) {
        (Some(d), Some(v)) => (
            Some(from_minor_units(
                goods_cents + freight_cents + insurance_cents + d + v + other_cents,
            )),
            "ESTIMATED_WITH_VERIFIED_RATES".to_string(),
        ),
        (Some(d), None) => (
            Some(from_minor_units(
                goods_cents + freight_cents + insurance_cents + d + other_cents,
            )),
            "PARTIAL_VAT_UNVERIFIED".to_string(),
        ),
        (None, _) => (None, "DATA_UNAVAILABLE_MISSING_DUTY_RATE".to_string()),
    };

    let assumptions = serde_json::json!({
        "valuation_basis": req.valuation_basis,
        "verified_duty_rate_pct": req.verified_duty_rate_pct,
        "verified_vat_rate_pct": req.verified_vat_rate_pct,
        "disclaimer": "Estimate only. Actual customs valuation, classification, and tax treatment must be confirmed."
    });

    Ok(LandedCostBreakdown {
        goods_value: from_minor_units(goods_cents),
        freight: from_minor_units(freight_cents),
        insurance: from_minor_units(insurance_cents),
        customs_value: from_minor_units(customs_value_cents),
        customs_duty: duty_cents.map(from_minor_units),
        import_vat: vat_cents.map(from_minor_units),
        other_costs: from_minor_units(other_cents),
        estimated_landed_cost,
        calculation_status: status,
        assumptions,
    })
}

pub async fn create_landed_cost(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(req): Json<LandedCostRequest>,
) -> Result<(StatusCode, Json<SavedLandedCost>), AppError> {
    let origin = validate_country(&req.origin_country, "origin_country")?;
    let dest = validate_country(&req.destination_country, "destination_country")?;
    let currency = validate_currency_code(&req.currency_code)?;
    let breakdown = compute_landed_cost(&req)?;

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let owns_product: bool = sqlx::query_scalar(
        "select exists(select 1 from public.products where id = $1 and organisation_id = $2)",
    )
    .bind(req.product_id)
    .bind(org_id)
    .fetch_one(&mut *tx)
    .await?;

    if !owns_product {
        return Err(AppError::Forbidden(
            "product does not belong to this organisation".into(),
        ));
    }

    let saved = sqlx::query_as::<_, SavedLandedCost>(
        r#"
        insert into public.landed_cost_calculations
          (organisation_id, product_id, created_by, origin_country, destination_country,
           product_value, currency_code, freight_cost, insurance_cost, other_costs,
           duty_amount, import_vat_amount, estimated_landed_cost, calculation_status, assumptions)
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
        returning id, organisation_id, product_id, origin_country, destination_country,
                  product_value::float8 as product_value, currency_code,
                  freight_cost::float8 as freight_cost, insurance_cost::float8 as insurance_cost,
                  other_costs::float8 as other_costs, duty_amount::float8 as duty_amount,
                  import_vat_amount::float8 as import_vat_amount,
                  estimated_landed_cost::float8 as estimated_landed_cost,
                  calculation_status, assumptions, created_at
        "#,
    )
    .bind(org_id)
    .bind(req.product_id)
    .bind(user.user_id)
    .bind(origin)
    .bind(dest)
    .bind(breakdown.goods_value)
    .bind(currency)
    .bind(breakdown.freight)
    .bind(breakdown.insurance)
    .bind(breakdown.other_costs)
    .bind(breakdown.customs_duty)
    .bind(breakdown.import_vat)
    .bind(breakdown.estimated_landed_cost)
    .bind(&breakdown.calculation_status)
    .bind(&breakdown.assumptions)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(saved)))
}

pub async fn list_landed_costs(
    State(state): State<AppState>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> Result<Json<Vec<SavedLandedCost>>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let rows = sqlx::query_as::<_, SavedLandedCost>(
        r#"
        select id, organisation_id, product_id, origin_country, destination_country,
               product_value::float8 as product_value, currency_code,
               freight_cost::float8 as freight_cost, insurance_cost::float8 as insurance_cost,
               other_costs::float8 as other_costs, duty_amount::float8 as duty_amount,
               import_vat_amount::float8 as import_vat_amount,
               estimated_landed_cost::float8 as estimated_landed_cost,
               calculation_status, assumptions, created_at
        from public.landed_cost_calculations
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

pub async fn get_landed_cost(
    State(state): State<AppState>,
    user: AuthUser,
    Path((org_id, calc_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<SavedLandedCost>, AppError> {
    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let row = sqlx::query_as::<_, SavedLandedCost>(
        r#"
        select id, organisation_id, product_id, origin_country, destination_country,
               product_value::float8 as product_value, currency_code,
               freight_cost::float8 as freight_cost, insurance_cost::float8 as insurance_cost,
               other_costs::float8 as other_costs, duty_amount::float8 as duty_amount,
               import_vat_amount::float8 as import_vat_amount,
               estimated_landed_cost::float8 as estimated_landed_cost,
               calculation_status, assumptions, created_at
        from public.landed_cost_calculations
        where id = $1 and organisation_id = $2
        "#,
    )
    .bind(calc_id)
    .bind(org_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("calculation not found".into()))?;

    tx.commit().await?;
    Ok(Json(row))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cif_ad_valorem_duty_and_vat_are_decimal_exact() {
        let req = LandedCostRequest {
            product_id: Uuid::new_v4(),
            origin_country: "IN".into(),
            destination_country: "DE".into(),
            product_value: 1000.0,
            currency_code: "EUR".into(),
            freight_cost: 150.0,
            insurance_cost: 50.0,
            other_costs: 25.0,
            valuation_basis: CustomsValuationBasis::Cif,
            verified_duty_rate_pct: Some(12.0),
            verified_vat_rate_pct: Some(19.0),
        };
        let res = compute_landed_cost(&req).unwrap();
        // Customs value = 1200.00; Duty = 144.00; VAT = 19% of (1200 + 144) = 255.36
        // Landed = 1000 + 150 + 50 + 144 + 255.36 + 25 = 1624.36
        assert_eq!(res.customs_value, 1200.0);
        assert_eq!(res.customs_duty, Some(144.0));
        assert_eq!(res.import_vat, Some(255.36));
        assert_eq!(res.estimated_landed_cost, Some(1624.36));
    }

    #[test]
    fn missing_duty_rate_never_calculates_zero_duty() {
        let req = LandedCostRequest {
            product_id: Uuid::new_v4(),
            origin_country: "IN".into(),
            destination_country: "DE".into(),
            product_value: 1000.0,
            currency_code: "EUR".into(),
            freight_cost: 100.0,
            insurance_cost: 0.0,
            other_costs: 0.0,
            valuation_basis: CustomsValuationBasis::Fob,
            verified_duty_rate_pct: None,
            verified_vat_rate_pct: Some(19.0),
        };
        let res = compute_landed_cost(&req).unwrap();
        assert_eq!(res.calculation_status, "DATA_UNAVAILABLE_MISSING_DUTY_RATE");
        assert!(res.customs_duty.is_none());
        assert!(res.import_vat.is_none());
        assert!(res.estimated_landed_cost.is_none());
    }
}
