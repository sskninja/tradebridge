use chrono::NaiveDate;

use super::models::{
    AgreementLegalStatus, TariffLookupResponse, TariffRateSummary, TariffResultStatus,
    TariffSourceInfo,
};

#[derive(Debug, Clone)]
pub struct AgreementContext {
    pub legal_status: AgreementLegalStatus,
    pub effective_date: Option<NaiveDate>,
}

#[derive(Debug, Clone)]
pub struct StoredTariffRow {
    pub rate_type: String,
    pub rate_value_pct: Option<f64>,
    pub rate_unit: Option<String>,
    pub currency_code: Option<String>,
    pub valid_from: Option<NaiveDate>,
    pub valid_to: Option<NaiveDate>,
    pub staging_category: Option<String>,
    pub verification_status: String,
    pub source: TariffSourceInfo,
}

fn is_valid_on_date(row: &StoredTariffRow, date: NaiveDate) -> bool {
    let after_start = row.valid_from.map(|d| date >= d).unwrap_or(true);
    let before_end = row.valid_to.map(|d| date <= d).unwrap_or(true);
    after_start && before_end
}

/// Deterministic tariff evaluation separating legal applicability from rate lookup.
pub fn evaluate_tariff_lookup(
    classification_system: &str,
    classification_code: &str,
    origin_country: &str,
    destination_country: &str,
    calculation_date: NaiveDate,
    agreement: Option<&AgreementContext>,
    mfn_rows: &[StoredTariffRow],
    fta_rows: &[StoredTariffRow],
) -> TariffLookupResponse {
    let mut warnings = Vec::new();
    let mut sources = Vec::new();

    if classification_system == "HS" || classification_code.trim().len() < 8 {
        warnings.push(
            "National 8-digit tariff code (EU_CN / EU_TARIC / ITC_HS) is required; 6-digit HS codes cannot be assumed equivalent.".into(),
        );
        return TariffLookupResponse {
            status: TariffResultStatus::RequiresClassificationReview,
            classification_system: classification_system.to_string(),
            classification_code: classification_code.to_string(),
            origin_country: origin_country.to_string(),
            destination_country: destination_country.to_string(),
            calculation_date,
            agreement_legal_status: agreement.map(|a| a.legal_status),
            preferential_applicable_now: false,
            effective_date: agreement.and_then(|a| a.effective_date),
            mfn_rate: None,
            fta_scheduled_rate: None,
            sources,
            warnings,
        };
    }

    let active_mfn: Vec<&StoredTariffRow> = mfn_rows
        .iter()
        .filter(|r| is_valid_on_date(r, calculation_date))
        .collect();

    let active_fta: Vec<&StoredTariffRow> = fta_rows
        .iter()
        .filter(|r| is_valid_on_date(r, calculation_date))
        .collect();

    if active_mfn.len() > 1 {
        warnings.push(
            "Conflicting MFN tariff records found for this date; manual review required.".into(),
        );
    }
    if active_fta.len() > 1 {
        warnings.push(
            "Conflicting FTA tariff records found for this date; manual review required.".into(),
        );
    }

    let mfn_chosen = active_mfn.first().copied();
    let fta_chosen = active_fta.first().copied();

    if let Some(m) = mfn_chosen {
        sources.push(m.source.clone());
    }
    if let Some(f) = fta_chosen {
        sources.push(f.source.clone());
    }

    let mfn_summary = mfn_chosen.map(|r| TariffRateSummary {
        rate_type: r.rate_type.clone(),
        rate_value_pct: r.rate_value_pct,
        rate_unit: r.rate_unit.clone(),
        currency_code: r.currency_code.clone(),
        valid_from: r.valid_from,
        valid_to: r.valid_to,
        staging_category: r.staging_category.clone(),
        verification_status: r.verification_status.clone(),
    });

    let fta_summary = fta_chosen.map(|r| TariffRateSummary {
        rate_type: r.rate_type.clone(),
        rate_value_pct: r.rate_value_pct,
        rate_unit: r.rate_unit.clone(),
        currency_code: r.currency_code.clone(),
        valid_from: r.valid_from,
        valid_to: r.valid_to,
        staging_category: r.staging_category.clone(),
        verification_status: r.verification_status.clone(),
    });

    let (preferential_applicable_now, effective_date) = match agreement {
        Some(ctx) => {
            let date_ok = ctx
                .effective_date
                .map(|d| calculation_date >= d)
                .unwrap_or(false);
            (
                ctx.legal_status.is_preferential_active() && date_ok,
                ctx.effective_date,
            )
        }
        None => (false, None),
    };

    if active_mfn.len() > 1 || active_fta.len() > 1 {
        return TariffLookupResponse {
            status: TariffResultStatus::RequiresSourceVerification,
            classification_system: classification_system.to_string(),
            classification_code: classification_code.to_string(),
            origin_country: origin_country.to_string(),
            destination_country: destination_country.to_string(),
            calculation_date,
            agreement_legal_status: agreement.map(|a| a.legal_status),
            preferential_applicable_now: false,
            effective_date,
            mfn_rate: mfn_summary,
            fta_scheduled_rate: fta_summary,
            sources,
            warnings,
        };
    }

    if mfn_chosen.is_none() && fta_chosen.is_none() {
        warnings
            .push("No verified tariff records found for this classification code and date.".into());
        return TariffLookupResponse {
            status: TariffResultStatus::DataUnavailable,
            classification_system: classification_system.to_string(),
            classification_code: classification_code.to_string(),
            origin_country: origin_country.to_string(),
            destination_country: destination_country.to_string(),
            calculation_date,
            agreement_legal_status: agreement.map(|a| a.legal_status),
            preferential_applicable_now: false,
            effective_date,
            mfn_rate: None,
            fta_scheduled_rate: None,
            sources,
            warnings,
        };
    }

    let status = if let Some(ctx) = agreement {
        if !ctx.legal_status.is_preferential_active()
            || !ctx
                .effective_date
                .map(|d| calculation_date >= d)
                .unwrap_or(false)
        {
            warnings.push(
                "FTA is not yet in force or provisionally applied for this date; preferential rate is not currently claimable.".into(),
            );
            TariffResultStatus::FtaNotYetApplicable
        } else if mfn_chosen
            .map(|m| m.verification_status != "CONFIRMED")
            .unwrap_or(false)
            || fta_chosen
                .map(|f| f.verification_status != "CONFIRMED")
                .unwrap_or(false)
        {
            TariffResultStatus::RequiresSourceVerification
        } else {
            TariffResultStatus::Confirmed
        }
    } else {
        TariffResultStatus::FtaNotYetApplicable
    };

    TariffLookupResponse {
        status,
        classification_system: classification_system.to_string(),
        classification_code: classification_code.to_string(),
        origin_country: origin_country.to_string(),
        destination_country: destination_country.to_string(),
        calculation_date,
        agreement_legal_status: agreement.map(|a| a.legal_status),
        preferential_applicable_now,
        effective_date,
        mfn_rate: mfn_summary,
        fta_scheduled_rate: fta_summary,
        sources,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_source() -> TariffSourceInfo {
        TariffSourceInfo {
            source_name: "EU TARIC".into(),
            source_url: "https://taxation-customs.ec.europa.eu/".into(),
            jurisdiction: Some("EU".into()),
            notes: None,
        }
    }

    #[test]
    fn missing_record_returns_data_unavailable() {
        let d = NaiveDate::from_ymd_opt(2027, 1, 15).unwrap();
        let res = evaluate_tariff_lookup("EU_CN", "61091000", "IN", "DE", d, None, &[], &[]);
        assert_eq!(res.status, TariffResultStatus::DataUnavailable);
        assert!(!res.preferential_applicable_now);
    }

    #[test]
    fn signed_agreement_does_not_activate_preferences() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        let ctx = AgreementContext {
            legal_status: AgreementLegalStatus::Signed,
            effective_date: None,
        };
        let mfn = vec![StoredTariffRow {
            rate_type: "MFN".into(),
            rate_value_pct: Some(12.0),
            rate_unit: Some("PCT".into()),
            currency_code: None,
            valid_from: Some(NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()),
            valid_to: None,
            staging_category: None,
            verification_status: "CONFIRMED".into(),
            source: sample_source(),
        }];
        let res = evaluate_tariff_lookup("EU_CN", "61091000", "IN", "DE", d, Some(&ctx), &mfn, &[]);
        assert_eq!(res.status, TariffResultStatus::FtaNotYetApplicable);
        assert!(!res.preferential_applicable_now);
        assert_eq!(res.mfn_rate.unwrap().rate_value_pct, Some(12.0));
    }

    #[test]
    fn expired_rate_is_excluded_and_future_effective_date_respected() {
        let d = NaiveDate::from_ymd_opt(2027, 2, 1).unwrap();
        let ctx = AgreementContext {
            legal_status: AgreementLegalStatus::InForce,
            effective_date: Some(NaiveDate::from_ymd_opt(2027, 6, 1).unwrap()),
        };
        let expired_mfn = vec![StoredTariffRow {
            rate_type: "MFN".into(),
            rate_value_pct: Some(12.0),
            rate_unit: Some("PCT".into()),
            currency_code: None,
            valid_from: Some(NaiveDate::from_ymd_opt(2025, 1, 1).unwrap()),
            valid_to: Some(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap()),
            staging_category: None,
            verification_status: "CONFIRMED".into(),
            source: sample_source(),
        }];
        let res = evaluate_tariff_lookup(
            "EU_CN",
            "61091000",
            "IN",
            "DE",
            d,
            Some(&ctx),
            &expired_mfn,
            &[],
        );
        assert_eq!(res.status, TariffResultStatus::DataUnavailable);
        assert!(!res.preferential_applicable_now);
    }

    #[test]
    fn conflicting_records_trigger_source_verification() {
        let d = NaiveDate::from_ymd_opt(2027, 7, 1).unwrap();
        let ctx = AgreementContext {
            legal_status: AgreementLegalStatus::InForce,
            effective_date: Some(NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()),
        };
        let row = StoredTariffRow {
            rate_type: "MFN".into(),
            rate_value_pct: Some(12.0),
            rate_unit: Some("PCT".into()),
            currency_code: None,
            valid_from: None,
            valid_to: None,
            staging_category: None,
            verification_status: "CONFIRMED".into(),
            source: sample_source(),
        };
        let res = evaluate_tariff_lookup(
            "EU_CN",
            "61091000",
            "IN",
            "DE",
            d,
            Some(&ctx),
            &[row.clone(), row],
            &[],
        );
        assert_eq!(res.status, TariffResultStatus::RequiresSourceVerification);
        assert!(!res.warnings.is_empty());
    }
}
