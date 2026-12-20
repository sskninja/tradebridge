use serde_json::Value;

pub fn evaluate_business_rule(
    condition_field: &str,
    condition_operator: &str,
    condition_value: &str,
    sample_record: &Value,
) -> Result<bool, String> {
    let field_val = sample_record
        .get(condition_field.trim())
        .ok_or_else(|| format!("Sample record missing field '{condition_field}'"))?;

    if let (Some(actual), Ok(target)) = (field_val.as_f64(), condition_value.trim().parse::<f64>())
    {
        return match condition_operator {
            "GT" => Ok(actual > target),
            "GTE" => Ok(actual >= target),
            "LT" => Ok(actual < target),
            "LTE" => Ok(actual <= target),
            "EQ" => Ok((actual - target).abs() < 1e-9),
            "NEQ" => Ok((actual - target).abs() >= 1e-9),
            other => Err(format!("Unsupported operator: {other}")),
        };
    }

    let actual_str = field_val
        .as_str()
        .map(str::trim)
        .ok_or_else(|| format!("Field '{condition_field}' is not comparable"))?;
    let target_str = condition_value.trim();

    match condition_operator {
        "EQ" => Ok(actual_str == target_str),
        "NEQ" => Ok(actual_str != target_str),
        _ => Err("Numeric operator requires numeric field and threshold".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn evaluates_quotation_threshold_rule() {
        let sample = json!({ "quotation_total_cost": 15000.0, "lead_time_days": 45 });
        assert!(evaluate_business_rule("quotation_total_cost", "GT", "10000", &sample).unwrap());
        assert!(!evaluate_business_rule("quotation_total_cost", "LT", "10000", &sample).unwrap());
        assert!(evaluate_business_rule("lead_time_days", "GTE", "45", &sample).unwrap());
    }
}
