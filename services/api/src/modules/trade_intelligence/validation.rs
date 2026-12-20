use crate::{error::AppError, modules::countries::is_valid_iso_alpha2};

pub const SUPPORTED_CLASSIFICATION_SYSTEMS: &[&str] = &["HS", "ITC_HS", "EU_CN", "EU_TARIC"];

pub fn validate_country(code: &str, field: &str) -> Result<String, AppError> {
    let upper = code.trim().to_ascii_uppercase();
    if !is_valid_iso_alpha2(&upper) {
        return Err(AppError::BadRequest(format!(
            "{field} must be a valid ISO 3166-1 alpha-2 code"
        )));
    }
    Ok(upper)
}

pub fn validate_classification_system(sys: &str) -> Result<String, AppError> {
    let upper = sys.trim().to_ascii_uppercase();
    if !SUPPORTED_CLASSIFICATION_SYSTEMS.contains(&upper.as_str()) {
        return Err(AppError::BadRequest(
            "classification_system must be HS, ITC_HS, EU_CN, or EU_TARIC".into(),
        ));
    }
    Ok(upper)
}

pub fn validate_currency_code(code: &str) -> Result<String, AppError> {
    let upper = code.trim().to_ascii_uppercase();
    if upper.len() != 3 || !upper.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err(AppError::BadRequest(
            "currency_code must be a 3-letter ISO currency code".into(),
        ));
    }
    Ok(upper)
}

/// Converts major-unit decimal (e.g. 1250.50) to integer minor units (cents) safely.
pub fn to_minor_units(amount: f64, field: &str) -> Result<i64, AppError> {
    if !amount.is_finite() || amount < 0.0 {
        return Err(AppError::BadRequest(format!(
            "{field} must be a non-negative finite number"
        )));
    }
    Ok((amount * 100.0).round() as i64)
}

/// Converts integer minor units (cents) back to major units with 2 decimal places.
pub fn from_minor_units(cents: i64) -> f64 {
    (cents as f64) / 100.0
}
