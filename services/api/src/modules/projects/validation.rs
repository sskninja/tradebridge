use crate::error::AppError;

use super::models::PoStatus;

pub fn can_transition_po(current: PoStatus, next: PoStatus) -> bool {
    if current == next {
        return true;
    }
    match (current, next) {
        (PoStatus::Draft, PoStatus::Issued | PoStatus::Cancelled) => true,
        (PoStatus::Issued, PoStatus::Acknowledged | PoStatus::Cancelled) => true,
        (PoStatus::Acknowledged, PoStatus::InProduction | PoStatus::Cancelled) => true,
        (PoStatus::InProduction, PoStatus::ReadyForDispatch) => true,
        (PoStatus::ReadyForDispatch, PoStatus::Dispatched) => true,
        (PoStatus::Dispatched, PoStatus::Completed) => true,
        _ => false,
    }
}

/// Decimal-safe line total calculation using integer minor units (cents).
pub fn compute_line_total(quantity: f64, unit_price: f64) -> Result<f64, AppError> {
    if !quantity.is_finite() || quantity <= 0.0 || !unit_price.is_finite() || unit_price < 0.0 {
        return Err(AppError::BadRequest(
            "quantity must be > 0 and unit_price must be >= 0".into(),
        ));
    }
    let qty_scaled = (quantity * 100.0).round() as i128;
    let price_cents = (unit_price * 100.0).round() as i128;
    let total_cents = (qty_scaled * price_cents + 50) / 100;
    Ok((total_cents as f64) / 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn po_status_transitions_are_enforced() {
        assert!(can_transition_po(PoStatus::Draft, PoStatus::Issued));
        assert!(can_transition_po(PoStatus::Issued, PoStatus::Acknowledged));
        assert!(!can_transition_po(PoStatus::Draft, PoStatus::Completed));
        assert!(!can_transition_po(PoStatus::Completed, PoStatus::Cancelled));
    }

    #[test]
    fn line_total_is_decimal_safe() {
        assert_eq!(compute_line_total(100.0, 12.34).unwrap(), 1234.0);
        assert!(compute_line_total(0.0, 10.0).is_err());
    }
}
