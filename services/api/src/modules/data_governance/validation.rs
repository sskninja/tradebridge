use std::collections::HashSet;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TariffImportRow {
    pub classification_system: String,
    pub classification_code: String,
    pub origin_country: String,
    pub destination_country: String,
    pub rate_type: String,
    pub mfn_rate_bps: Option<i32>,
    pub fta_rate_bps: Option<i32>,
    pub staging_category: Option<String>,
    pub effective_from: String,
    pub effective_to: Option<String>,
    pub verification_status: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RowValidationError {
    pub row_number: i32,
    pub field_name: Option<String>,
    pub error_code: String,
    pub error_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportPreviewSummary {
    pub total_rows: usize,
    pub valid_rows: Vec<TariffImportRow>,
    pub errors: Vec<RowValidationError>,
    pub duplicate_rows: usize,
}

pub fn validate_classification_code(system: &str, code: &str) -> Result<(), String> {
    let trimmed = code.trim();
    let is_digits = !trimmed.is_empty() && trimmed.chars().all(|c| c.is_ascii_digit());
    match system {
        "HS" => {
            if is_digits && trimmed.len() == 6 {
                Ok(())
            } else {
                Err("HS code must be exactly 6 digits".into())
            }
        }
        "ITC_HS" | "EU_CN" => {
            if is_digits && trimmed.len() == 8 {
                Ok(())
            } else {
                Err(format!("{system} code must be exactly 8 digits"))
            }
        }
        "EU_TARIC" => {
            if is_digits && trimmed.len() == 10 {
                Ok(())
            } else {
                Err("EU_TARIC code must be exactly 10 digits".into())
            }
        }
        _ => Err(format!("Unsupported classification_system: {system}")),
    }
}

pub fn is_supported_ad_valorem_duty(rate_type: &str) -> bool {
    matches!(rate_type, "AD_VALOREM" | "MFN" | "PREFERENTIAL")
}

pub fn validate_date_range(
    effective_from: &str,
    effective_to: Option<&str>,
) -> Result<(NaiveDate, Option<NaiveDate>), String> {
    let from = NaiveDate::parse_from_str(effective_from.trim(), "%Y-%m-%d")
        .map_err(|_| "effective_from must be YYYY-MM-DD".to_string())?;
    let to = match effective_to.map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => {
            let parsed = NaiveDate::parse_from_str(raw, "%Y-%m-%d")
                .map_err(|_| "effective_to must be YYYY-MM-DD".to_string())?;
            if parsed < from {
                return Err("effective_to must be >= effective_from".into());
            }
            Some(parsed)
        }
        None => None,
    };
    Ok((from, to))
}

pub fn parse_tariff_csv(raw_csv: &str) -> Result<Vec<TariffImportRow>, String> {
    let mut lines = raw_csv.lines().map(str::trim).filter(|l| !l.is_empty());
    let header_line = lines
        .next()
        .ok_or_else(|| "Empty CSV payload".to_string())?;
    let headers: Vec<&str> = header_line.split(',').map(str::trim).collect();
    if !headers.contains(&"classification_system") || !headers.contains(&"classification_code") {
        return Err("CSV header must include classification_system and classification_code".into());
    }

    let mut rows = Vec::new();
    for line in lines {
        let cols: Vec<&str> = line.split(',').map(str::trim).collect();
        let get = |name: &str| -> Option<String> {
            headers
                .iter()
                .position(|h| *h == name)
                .and_then(|idx| cols.get(idx))
                .map(|v| (*v).to_string())
                .filter(|v| !v.is_empty())
        };

        rows.push(TariffImportRow {
            classification_system: get("classification_system").unwrap_or_default(),
            classification_code: get("classification_code").unwrap_or_default(),
            origin_country: get("origin_country").unwrap_or_default(),
            destination_country: get("destination_country").unwrap_or_default(),
            rate_type: get("rate_type").unwrap_or_else(|| "MFN".to_string()),
            mfn_rate_bps: get("mfn_rate_bps").and_then(|s| s.parse::<i32>().ok()),
            fta_rate_bps: get("fta_rate_bps").and_then(|s| s.parse::<i32>().ok()),
            staging_category: get("staging_category"),
            effective_from: get("effective_from").unwrap_or_default(),
            effective_to: get("effective_to"),
            verification_status: get("verification_status"),
            notes: get("notes"),
        });
    }
    Ok(rows)
}

pub fn validate_import_rows(rows: &[TariffImportRow]) -> ImportPreviewSummary {
    let mut valid_rows = Vec::new();
    let mut errors = Vec::new();
    let mut seen_keys = HashSet::new();
    let mut duplicate_rows = 0usize;

    for (idx, row) in rows.iter().enumerate() {
        let row_num = (idx + 1) as i32;
        if let Err(msg) =
            validate_classification_code(&row.classification_system, &row.classification_code)
        {
            errors.push(RowValidationError {
                row_number: row_num,
                field_name: Some("classification_code".into()),
                error_code: "INVALID_CLASSIFICATION_CODE".into(),
                error_message: msg,
            });
            continue;
        }
        if row.origin_country.trim().len() != 2
            || !row
                .origin_country
                .trim()
                .chars()
                .all(|c| c.is_ascii_alphabetic())
        {
            errors.push(RowValidationError {
                row_number: row_num,
                field_name: Some("origin_country".into()),
                error_code: "INVALID_COUNTRY_CODE".into(),
                error_message: "origin_country must be ISO-3166-1 alpha-2".into(),
            });
            continue;
        }
        if row.destination_country.trim().is_empty() {
            errors.push(RowValidationError {
                row_number: row_num,
                field_name: Some("destination_country".into()),
                error_code: "MISSING_DESTINATION".into(),
                error_message: "destination_country is required".into(),
            });
            continue;
        }
        if let Err(msg) = validate_date_range(&row.effective_from, row.effective_to.as_deref()) {
            errors.push(RowValidationError {
                row_number: row_num,
                field_name: Some("effective_from".into()),
                error_code: "INVALID_DATE_RANGE".into(),
                error_message: msg,
            });
            continue;
        }
        if let Some(mfn) = row.mfn_rate_bps {
            if mfn < 0 || mfn > 100_000 {
                errors.push(RowValidationError {
                    row_number: row_num,
                    field_name: Some("mfn_rate_bps".into()),
                    error_code: "OUT_OF_RANGE_RATE".into(),
                    error_message: "mfn_rate_bps must be between 0 and 100000".into(),
                });
                continue;
            }
        }

        let dedup_key = format!(
            "{}:{}:{}:{}:{}:{}",
            row.classification_system.trim(),
            row.classification_code.trim(),
            row.origin_country.trim().to_ascii_uppercase(),
            row.destination_country.trim().to_ascii_uppercase(),
            row.rate_type.trim(),
            row.effective_from.trim()
        );
        if !seen_keys.insert(dedup_key) {
            duplicate_rows += 1;
            errors.push(RowValidationError {
                row_number: row_num,
                field_name: None,
                error_code: "DUPLICATE_IN_BATCH".into(),
                error_message:
                    "Duplicate classification/corridor/effective_from key in import batch".into(),
            });
            continue;
        }

        valid_rows.push(row.clone());
    }

    ImportPreviewSummary {
        total_rows: rows.len(),
        valid_rows,
        errors,
        duplicate_rows,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_hs_itc_cn_and_taric_lengths() {
        assert!(validate_classification_code("HS", "610910").is_ok());
        assert!(validate_classification_code("HS", "61091000").is_err());
        assert!(validate_classification_code("EU_CN", "61091000").is_ok());
        assert!(validate_classification_code("ITC_HS", "61091000").is_ok());
        assert!(validate_classification_code("EU_TARIC", "6109100010").is_ok());
        assert!(validate_classification_code("EU_TARIC", "61091000").is_err());
    }

    #[test]
    fn detects_duplicates_and_invalid_dates_in_csv() {
        let csv = "\
classification_system,classification_code,origin_country,destination_country,rate_type,mfn_rate_bps,effective_from,effective_to
EU_CN,61091000,IN,DE,MFN,1200,2026-12-16,
EU_CN,61091000,IN,DE,MFN,1200,2026-12-16,
EU_CN,BADCODE,IN,DE,MFN,1200,2026-12-16,
EU_CN,62052000,IN,DE,MFN,1200,2026-12-16,2026-01-01";
        let parsed = parse_tariff_csv(csv).unwrap();
        let preview = validate_import_rows(&parsed);
        assert_eq!(preview.total_rows, 4);
        assert_eq!(preview.valid_rows.len(), 1);
        assert_eq!(preview.duplicate_rows, 1);
        assert_eq!(preview.errors.len(), 3);
    }

    #[test]
    fn distinguishes_supported_ad_valorem_from_specific_or_compound() {
        assert!(is_supported_ad_valorem_duty("MFN"));
        assert!(is_supported_ad_valorem_duty("AD_VALOREM"));
        assert!(!is_supported_ad_valorem_duty("SPECIFIC"));
        assert!(!is_supported_ad_valorem_duty("COMPOUND"));
    }
}
