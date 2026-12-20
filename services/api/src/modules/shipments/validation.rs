use crate::error::AppError;

use super::models::ShipmentStatus;

pub fn can_transition_shipment(current: ShipmentStatus, next: ShipmentStatus) -> bool {
    if current == next {
        return true;
    }
    match current {
        ShipmentStatus::Delivered | ShipmentStatus::Cancelled => false,
        _ => true,
    }
}

pub fn validate_cost_amount(amount: f64) -> Result<(), AppError> {
    if !amount.is_finite() || amount < 0.0 {
        return Err(AppError::BadRequest(
            "cost amount must be a non-negative finite number".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_shipment_statuses_cannot_transition() {
        assert!(!can_transition_shipment(
            ShipmentStatus::Delivered,
            ShipmentStatus::InTransit
        ));
        assert!(!can_transition_shipment(
            ShipmentStatus::Cancelled,
            ShipmentStatus::Booked
        ));
        assert!(can_transition_shipment(
            ShipmentStatus::Booked,
            ShipmentStatus::InTransit
        ));
    }

    #[test]
    fn rejects_negative_cost() {
        assert!(validate_cost_amount(-5.0).is_err());
        assert!(validate_cost_amount(250.0).is_ok());
    }
}
