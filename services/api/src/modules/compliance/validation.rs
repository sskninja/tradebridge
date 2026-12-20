use crate::{error::AppError, modules::countries::is_valid_iso_alpha2};

pub fn validate_country(code: &str, field: &str) -> Result<String, AppError> {
    let upper = code.trim().to_ascii_uppercase();
    if !is_valid_iso_alpha2(&upper) {
        return Err(AppError::BadRequest(format!(
            "{field} must be a valid ISO 3166-1 alpha-2 code"
        )));
    }
    Ok(upper)
}
