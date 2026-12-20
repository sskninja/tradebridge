use axum::{extract::State, routing::post, Json, Router};
use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::{
    auth::AuthUser,
    db::{begin_authed_tx, require_pool},
    error::AppError,
    AppState,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FtaLegalStatus {
    Negotiated,
    Signed,
    RatificationPending,
    Ratified,
    ProvisionallyApplied,
    InForce,
    Suspended,
    Terminated,
}

impl FtaLegalStatus {
    pub fn from_db(s: &str) -> Option<Self> {
        match s {
            "NEGOTIATED" => Some(Self::Negotiated),
            "SIGNED" => Some(Self::Signed),
            "RATIFICATION_PENDING" => Some(Self::RatificationPending),
            "RATIFIED" => Some(Self::Ratified),
            "PROVISIONALLY_APPLIED" => Some(Self::ProvisionallyApplied),
            "IN_FORCE" => Some(Self::InForce),
            "SUSPENDED" => Some(Self::Suspended),
            "TERMINATED" => Some(Self::Terminated),
            _ => None,
        }
    }

    pub fn is_applicable(self) -> bool {
        matches!(self, Self::ProvisionallyApplied | Self::InForce)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TariffResultStatus {
    Confirmed,
    Estimated,
    FtaNotYetApplicable,
    RequiresClassificationReview,
    RequiresOriginReview,
    DataUnavailable,
}

#[derive(Debug, Deserialize)]
pub struct CalculateTariffRequest {
    pub eu_cn_code: Option<String>,
    pub itc_hs_code: Option<String>,
    pub exporting_country: String,
    pub importing_country: String,
    pub shipment_date: NaiveDate,
    #[serde(default)]
    pub origin_verified: bool,
}

#[derive(Debug, Serialize)]
pub struct TariffCalculationResponse {
    pub status: TariffResultStatus,
    pub fta_legal_status: Option<FtaLegalStatus>,
    pub eu_cn_code: Option<String>,
    pub mfn_rate_pct: Option<f64>,
    pub fta_rate_pct: Option<f64>,
    pub staging_category: Option<String>,
    pub quota_note: Option<String>,
    pub exclusion_note: Option<String>,
    pub source_reference: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct TariffRecordInput {
    pub cn_code: String,
    pub mfn_rate_bps: i32,
    pub fta_rate_bps: Option<i32>,
    pub staging_category: String,
    pub quota_note: Option<String>,
    pub exclusion_note: Option<String>,
    pub source_reference: String,
}

#[derive(Debug, Clone)]
pub struct FtaStatusInput {
    pub legal_status: FtaLegalStatus,
    pub effective_from: NaiveDate,
}

/// Pure deterministic tariff calculation. Never fabricates missing rates.
pub fn calculate_tariff(
    eu_cn_code: Option<&str>,
    shipment_date: NaiveDate,
    origin_verified: bool,
    fta_status: Option<&FtaStatusInput>,
    record: Option<&TariffRecordInput>,
    staging_reduction_pct: Option<f64>,
) -> TariffCalculationResponse {
    let cn = eu_cn_code.map(str::trim).filter(|s| !s.is_empty());
    if cn.map(|s| s.len() < 8).unwrap_or(true) {
        return TariffCalculationResponse {
            status: TariffResultStatus::RequiresClassificationReview,
            fta_legal_status: fta_status.map(|s| s.legal_status),
            eu_cn_code: cn.map(str::to_string),
            mfn_rate_pct: None,
            fta_rate_pct: None,
            staging_category: None,
            quota_note: None,
            exclusion_note: None,
            source_reference: None,
            message: "A verified 8-digit EU CN/TARIC code is required; 6-digit HS codes cannot be assumed equivalent.".into(),
        };
    }

    let Some(rec) = record else {
        return TariffCalculationResponse {
            status: TariffResultStatus::DataUnavailable,
            fta_legal_status: fta_status.map(|s| s.legal_status),
            eu_cn_code: cn.map(str::to_string),
            mfn_rate_pct: None,
            fta_rate_pct: None,
            staging_category: None,
            quota_note: None,
            exclusion_note: None,
            source_reference: None,
            message:
                "Verified tariff data is not yet available for this CN code and shipment date."
                    .into(),
        };
    };

    let mfn_pct = rec.mfn_rate_bps as f64 / 100.0;

    let Some(fta) = fta_status else {
        return TariffCalculationResponse {
            status: TariffResultStatus::FtaNotYetApplicable,
            fta_legal_status: None,
            eu_cn_code: Some(rec.cn_code.clone()),
            mfn_rate_pct: Some(mfn_pct),
            fta_rate_pct: None,
            staging_category: Some(rec.staging_category.clone()),
            quota_note: rec.quota_note.clone(),
            exclusion_note: rec.exclusion_note.clone(),
            source_reference: Some(rec.source_reference.clone()),
            message:
                "FTA legal status is not yet verified for the shipment date; MFN rate applies."
                    .into(),
        };
    };

    if !fta.legal_status.is_applicable() || shipment_date < fta.effective_from {
        return TariffCalculationResponse {
            status: TariffResultStatus::FtaNotYetApplicable,
            fta_legal_status: Some(fta.legal_status),
            eu_cn_code: Some(rec.cn_code.clone()),
            mfn_rate_pct: Some(mfn_pct),
            fta_rate_pct: None,
            staging_category: Some(rec.staging_category.clone()),
            quota_note: rec.quota_note.clone(),
            exclusion_note: rec.exclusion_note.clone(),
            source_reference: Some(rec.source_reference.clone()),
            message: "FTA is not yet in force or provisionally applied for this shipment date; MFN rate applies.".into(),
        };
    }

    let computed_fta_pct = if let Some(red) = staging_reduction_pct {
        let clamped = red.clamp(0.0, 100.0);
        ((mfn_pct * (100.0 - clamped) / 100.0) * 100.0).round() / 100.0
    } else if let Some(fta_bps) = rec.fta_rate_bps {
        fta_bps as f64 / 100.0
    } else {
        return TariffCalculationResponse {
            status: TariffResultStatus::DataUnavailable,
            fta_legal_status: Some(fta.legal_status),
            eu_cn_code: Some(rec.cn_code.clone()),
            mfn_rate_pct: Some(mfn_pct),
            fta_rate_pct: None,
            staging_category: Some(rec.staging_category.clone()),
            quota_note: rec.quota_note.clone(),
            exclusion_note: rec.exclusion_note.clone(),
            source_reference: Some(rec.source_reference.clone()),
            message: "FTA preferential rate or staging rule is unavailable for this CN code."
                .into(),
        };
    };

    let status = if origin_verified {
        TariffResultStatus::Confirmed
    } else {
        TariffResultStatus::RequiresOriginReview
    };

    let message = if origin_verified {
        "Deterministic MFN and FTA preferential rates calculated from verified schedules.".into()
    } else {
        "Preferential FTA rate requires verified Rules of Origin eligibility before claiming."
            .into()
    };

    TariffCalculationResponse {
        status,
        fta_legal_status: Some(fta.legal_status),
        eu_cn_code: Some(rec.cn_code.clone()),
        mfn_rate_pct: Some(mfn_pct),
        fta_rate_pct: Some(computed_fta_pct),
        staging_category: Some(rec.staging_category.clone()),
        quota_note: rec.quota_note.clone(),
        exclusion_note: rec.exclusion_note.clone(),
        source_reference: Some(rec.source_reference.clone()),
        message,
    }
}

#[derive(FromRow)]
struct DbFtaStatus {
    legal_status: String,
    effective_from: NaiveDate,
}

#[derive(FromRow)]
struct DbTariffRecord {
    cn_code: String,
    mfn_rate_bps: i32,
    fta_rate_bps: Option<i32>,
    staging_category: String,
    quota_note: Option<String>,
    exclusion_note: Option<String>,
    source_title: String,
    source_url: String,
}

async fn calculate_tariff_handler(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CalculateTariffRequest>,
) -> Result<Json<TariffCalculationResponse>, AppError> {
    let cn_clean = req
        .eu_cn_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if cn_clean.map(|s| s.len() < 8).unwrap_or(true) {
        return Ok(Json(calculate_tariff(
            cn_clean,
            req.shipment_date,
            req.origin_verified,
            None,
            None,
            None,
        )));
    }

    let pool = require_pool(&state.db)?;
    let mut tx = begin_authed_tx(pool, &user).await?;

    let corridor = format!(
        "{}->{}",
        req.exporting_country.trim().to_ascii_uppercase(),
        req.importing_country.trim().to_ascii_uppercase()
    );

    let db_fta = sqlx::query_as::<_, DbFtaStatus>(
        r#"
        select legal_status, effective_from
        from public.fta_status_versions
        where agreement_code = 'EU_INDIA_FTA'
          and effective_from <= $1
          and (effective_to is null or effective_to >= $1)
        order by effective_from desc
        limit 1
        "#,
    )
    .bind(req.shipment_date)
    .fetch_optional(&mut *tx)
    .await?;

    let fta_input = db_fta.and_then(|row| {
        FtaLegalStatus::from_db(&row.legal_status).map(|legal_status| FtaStatusInput {
            legal_status,
            effective_from: row.effective_from,
        })
    });

    let db_record = sqlx::query_as::<_, DbTariffRecord>(
        r#"
        select
          t.cn_code, t.mfn_rate_bps, t.fta_rate_bps, t.staging_category,
          t.quota_note, t.exclusion_note,
          s.title as source_title, s.url as source_url
        from public.tariff_records t
        inner join public.source_documents s on s.id = t.source_document_id
        where t.corridor = $1
          and t.cn_code = $2
          and t.effective_from <= $3
          and (t.effective_to is null or t.effective_to >= $3)
        order by t.effective_from desc
        limit 1
        "#,
    )
    .bind(&corridor)
    .bind(cn_clean.unwrap_or(""))
    .bind(req.shipment_date)
    .fetch_optional(&mut *tx)
    .await?;

    let mut staging_reduction: Option<f64> = None;
    if let (Some(ref fta), Some(ref rec)) = (&fta_input, &db_record) {
        if fta.legal_status.is_applicable() && req.shipment_date >= fta.effective_from {
            let year_offset = (req.shipment_date.year() - fta.effective_from.year()).max(0);
            staging_reduction = sqlx::query_scalar::<_, f64>(
                r#"
                select reduction_pct::float8
                from public.tariff_staging_rules
                where agreement_code = 'EU_INDIA_FTA'
                  and staging_category = $1
                  and year_offset <= $2
                order by year_offset desc
                limit 1
                "#,
            )
            .bind(&rec.staging_category)
            .bind(year_offset)
            .fetch_optional(&mut *tx)
            .await?;
        }
    }

    tx.commit().await?;

    let rec_input = db_record.map(|r| TariffRecordInput {
        cn_code: r.cn_code,
        mfn_rate_bps: r.mfn_rate_bps,
        fta_rate_bps: r.fta_rate_bps,
        staging_category: r.staging_category,
        quota_note: r.quota_note,
        exclusion_note: r.exclusion_note,
        source_reference: format!("{} ({})", r.source_title, r.source_url),
    });

    Ok(Json(calculate_tariff(
        cn_clean,
        req.shipment_date,
        req.origin_verified,
        fta_input.as_ref(),
        rec_input.as_ref(),
        staging_reduction,
    )))
}

pub fn router() -> Router<AppState> {
    Router::new().route("/api/v1/tariffs/calculate", post(calculate_tariff_handler))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_record() -> TariffRecordInput {
        TariffRecordInput {
            cn_code: "61091000".into(),
            mfn_rate_bps: 1200, // 12.00%
            fta_rate_bps: Some(0),
            staging_category: "A".into(),
            quota_note: None,
            exclusion_note: None,
            source_reference: "EU TARIC & Annex 2-A1".into(),
        }
    }

    #[test]
    fn missing_cn8_requires_classification_review() {
        let date = NaiveDate::from_ymd_opt(2027, 2, 1).unwrap();
        let res = calculate_tariff(Some("610910"), date, true, None, None, None);
        assert_eq!(res.status, TariffResultStatus::RequiresClassificationReview);
    }

    #[test]
    fn missing_tariff_data_returns_data_unavailable_never_zero() {
        let date = NaiveDate::from_ymd_opt(2027, 2, 1).unwrap();
        let res = calculate_tariff(Some("61091000"), date, true, None, None, None);
        assert_eq!(res.status, TariffResultStatus::DataUnavailable);
        assert!(res.mfn_rate_pct.is_none());
        assert!(res.fta_rate_pct.is_none());
    }

    #[test]
    fn signed_fta_not_yet_in_force_returns_fta_not_yet_applicable() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        let fta = FtaStatusInput {
            legal_status: FtaLegalStatus::Signed,
            effective_from: NaiveDate::from_ymd_opt(2026, 12, 16).unwrap(),
        };
        let rec = sample_record();
        let res = calculate_tariff(Some("61091000"), date, true, Some(&fta), Some(&rec), None);
        assert_eq!(res.status, TariffResultStatus::FtaNotYetApplicable);
        assert_eq!(res.mfn_rate_pct, Some(12.0));
        assert!(res.fta_rate_pct.is_none());
    }

    #[test]
    fn in_force_fta_with_verified_origin_returns_confirmed_zero_duty() {
        let date = NaiveDate::from_ymd_opt(2027, 3, 1).unwrap();
        let fta = FtaStatusInput {
            legal_status: FtaLegalStatus::InForce,
            effective_from: NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
        };
        let rec = sample_record();
        let res = calculate_tariff(
            Some("61091000"),
            date,
            true,
            Some(&fta),
            Some(&rec),
            Some(100.0),
        );
        assert_eq!(res.status, TariffResultStatus::Confirmed);
        assert_eq!(res.mfn_rate_pct, Some(12.0));
        assert_eq!(res.fta_rate_pct, Some(0.0));
    }

    #[test]
    fn in_force_fta_with_phased_staging_and_unverified_origin() {
        let date = NaiveDate::from_ymd_opt(2028, 3, 1).unwrap();
        let fta = FtaStatusInput {
            legal_status: FtaLegalStatus::ProvisionallyApplied,
            effective_from: NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
        };
        let rec = sample_record();
        let res = calculate_tariff(
            Some("61091000"),
            date,
            false,
            Some(&fta),
            Some(&rec),
            Some(50.0),
        );
        assert_eq!(res.status, TariffResultStatus::RequiresOriginReview);
        assert_eq!(res.mfn_rate_pct, Some(12.0));
        assert_eq!(res.fta_rate_pct, Some(6.0));
    }
}
