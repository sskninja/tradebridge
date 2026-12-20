use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use super::models::ApplicabilityStatus;

#[derive(Debug, Clone)]
pub struct ProductAttributesInput {
    pub textile_fibre_pct: Option<f64>,
    pub has_animal_origin_parts: Option<bool>,
    pub has_metal_trims: Option<bool>,
    pub has_packaging: Option<bool>,
    pub assessment_date: NaiveDate,
}

#[derive(Debug, Clone)]
pub struct RequirementConditionSpec {
    pub code: String,
    pub effective_from: Option<NaiveDate>,
    pub effective_to: Option<NaiveDate>,
    pub conditions: serde_json::Value,
}

#[derive(Debug, Clone)]
pub struct EvaluatedRequirement {
    pub status: ApplicabilityStatus,
    pub reason: String,
    pub missing_information: Vec<String>,
}

/// Deterministic applicability evaluation.
/// Never converts unknown attributes into positive applicability or legal compliance.
pub fn evaluate_requirement_applicability(
    spec: &RequirementConditionSpec,
    attrs: &ProductAttributesInput,
) -> EvaluatedRequirement {
    if let Some(eff_from) = spec.effective_from {
        if attrs.assessment_date < eff_from {
            return EvaluatedRequirement {
                status: ApplicabilityStatus::NotApplicable,
                reason: format!(
                    "Regulation not yet effective on {} (effective from {}).",
                    attrs.assessment_date, eff_from
                ),
                missing_information: vec![],
            };
        }
    }
    if let Some(eff_to) = spec.effective_to {
        if attrs.assessment_date > eff_to {
            return EvaluatedRequirement {
                status: ApplicabilityStatus::NotApplicable,
                reason: format!("Regulation expired on {}.", eff_to),
                missing_information: vec![],
            };
        }
    }

    if let Some(min_pct) = spec
        .conditions
        .get("min_textile_fibre_pct")
        .and_then(|v| v.as_f64())
    {
        return match attrs.textile_fibre_pct {
            Some(pct) if pct >= min_pct => EvaluatedRequirement {
                status: ApplicabilityStatus::Applicable,
                reason: format!(
                    "Product has {pct:.1}% textile fibres (>= {min_pct:.1}% threshold under Regulation (EU) 1007/2011)."
                ),
                missing_information: vec![],
            },
            Some(pct) => EvaluatedRequirement {
                status: ApplicabilityStatus::NotApplicable,
                reason: format!(
                    "Product has {pct:.1}% textile fibres (< {min_pct:.1}% threshold)."
                ),
                missing_information: vec![],
            },
            None => EvaluatedRequirement {
                status: ApplicabilityStatus::RequiresReview,
                reason: "Textile fibre percentage is missing; cannot confirm >= 80% scope.".into(),
                missing_information: vec!["Material fibre composition percentages".into()],
            },
        };
    }

    if spec
        .conditions
        .get("requires_animal_origin_parts")
        .and_then(|v| v.as_bool())
        == Some(true)
    {
        return match attrs.has_animal_origin_parts {
            Some(true) => EvaluatedRequirement {
                status: ApplicabilityStatus::Applicable,
                reason: "Product contains non-textile parts of animal origin (Art. 12 disclosure required).".into(),
                missing_information: vec![],
            },
            Some(false) => EvaluatedRequirement {
                status: ApplicabilityStatus::NotApplicable,
                reason: "No non-textile parts of animal origin declared.".into(),
                missing_information: vec![],
            },
            None => EvaluatedRequirement {
                status: ApplicabilityStatus::RequiresReview,
                reason: "Presence of non-textile parts of animal origin is unknown.".into(),
                missing_information: vec!["Confirm whether product has leather/bone/horn/animal parts".into()],
            },
        };
    }

    if spec
        .conditions
        .get("requires_metal_trims")
        .and_then(|v| v.as_bool())
        == Some(true)
    {
        return match attrs.has_metal_trims {
            Some(true) => EvaluatedRequirement {
                status: ApplicabilityStatus::Conditional,
                reason: "Metal trims present; REACH Annex XVII Entry 27 applies if in prolonged skin contact.".into(),
                missing_information: vec![],
            },
            Some(false) => EvaluatedRequirement {
                status: ApplicabilityStatus::NotApplicable,
                reason: "No metal trims declared.".into(),
                missing_information: vec![],
            },
            None => EvaluatedRequirement {
                status: ApplicabilityStatus::Unknown,
                reason: "Metal trim presence is unknown; verify buttons, zippers, or rivets.".into(),
                missing_information: vec!["Confirm presence of metal trims".into()],
            },
        };
    }

    if spec
        .conditions
        .get("has_packaging")
        .and_then(|v| v.as_bool())
        == Some(true)
    {
        return match attrs.has_packaging {
            Some(true) => EvaluatedRequirement {
                status: ApplicabilityStatus::Conditional,
                reason: "Packaging placed on EU market triggers PPWR (EU) 2025/40 and national EPR obligations.".into(),
                missing_information: vec![],
            },
            Some(false) => EvaluatedRequirement {
                status: ApplicabilityStatus::NotApplicable,
                reason: "No packaging declared.".into(),
                missing_information: vec![],
            },
            None => EvaluatedRequirement {
                status: ApplicabilityStatus::RequiresReview,
                reason: "Packaging details not specified; confirm retail/transport packaging obligations.".into(),
                missing_information: vec!["Packaging material and importer EPR details".into()],
            },
        };
    }

    EvaluatedRequirement {
        status: ApplicabilityStatus::Applicable,
        reason: "General EU market requirement applies for the destination jurisdiction and date."
            .into(),
        missing_information: vec![],
    }
}

// Legacy /api/v1/compliance/check compatibility
#[derive(Debug, Deserialize)]
pub struct LegacyComplianceCheckInput {
    pub destination_country: String,
    pub textile_fibre_pct: f64,
    pub has_animal_origin_parts: bool,
    pub has_metal_trims: bool,
}

#[derive(Debug, Serialize)]
pub struct LegacyComplianceItem {
    pub code: &'static str,
    pub title: &'static str,
    pub applicability: &'static str,
    pub rationale: String,
    pub source: &'static str,
}

pub fn legacy_check(input: &LegacyComplianceCheckInput) -> Vec<LegacyComplianceItem> {
    let dest = input.destination_country.trim().to_ascii_uppercase();
    let mut items = vec![
        LegacyComplianceItem {
            code: "EU_1007_2011_FIBRE_LABEL",
            title: "Textile Fibre Composition & Language Labelling",
            applicability: if input.textile_fibre_pct >= 80.0 {
                "MANDATORY"
            } else {
                "REQUIRES_VERIFICATION"
            },
            rationale: format!("Applies to products with >= 80% textile fibres placed in {dest}."),
            source: "Regulation (EU) No 1007/2011",
        },
        LegacyComplianceItem {
            code: "REACH_ANNEX_XVII",
            title: "REACH Chemical Restrictions",
            applicability: "MANDATORY",
            rationale: "Applies to textile articles placed on the EU market.".to_string(),
            source: "Regulation (EC) No 1907/2006 (REACH)",
        },
        LegacyComplianceItem {
            code: "GPSR_2023_988",
            title: "General Product Safety & EU Responsible Person",
            applicability: "MANDATORY",
            rationale: "Requires batch traceability and EU Responsible Person details.".to_string(),
            source: "Regulation (EU) 2023/988 (GPSR)",
        },
    ];
    if input.has_metal_trims {
        items.push(LegacyComplianceItem {
            code: "REACH_NICKEL_RELEASE",
            title: "Nickel Release Testing for Metal Trims",
            applicability: "CONDITIONAL",
            rationale: "Metal trims in prolonged skin contact are subject to REACH Entry 27."
                .to_string(),
            source: "Regulation (EC) No 1907/2006 (Entry 27)",
        });
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fibre_labelling_requires_80_pct_and_flags_missing() {
        let spec = RequirementConditionSpec {
            code: "EU_1007_2011_FIBRE_LABELLING".into(),
            effective_from: Some(NaiveDate::from_ymd_opt(2012, 5, 8).unwrap()),
            effective_to: None,
            conditions: serde_json::json!({ "min_textile_fibre_pct": 80 }),
        };
        let d = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();

        let high = evaluate_requirement_applicability(
            &spec,
            &ProductAttributesInput {
                textile_fibre_pct: Some(100.0),
                has_animal_origin_parts: Some(false),
                has_metal_trims: Some(false),
                has_packaging: Some(true),
                assessment_date: d,
            },
        );
        assert_eq!(high.status, ApplicabilityStatus::Applicable);

        let missing = evaluate_requirement_applicability(
            &spec,
            &ProductAttributesInput {
                textile_fibre_pct: None,
                has_animal_origin_parts: None,
                has_metal_trims: None,
                has_packaging: None,
                assessment_date: d,
            },
        );
        assert_eq!(missing.status, ApplicabilityStatus::RequiresReview);
        assert!(!missing.missing_information.is_empty());
    }

    #[test]
    fn respects_effective_date_before_regulation_start() {
        let spec = RequirementConditionSpec {
            code: "EU_PPWR_2025_40".into(),
            effective_from: Some(NaiveDate::from_ymd_opt(2025, 2, 11).unwrap()),
            effective_to: None,
            conditions: serde_json::json!({ "has_packaging": true }),
        };
        let early = evaluate_requirement_applicability(
            &spec,
            &ProductAttributesInput {
                textile_fibre_pct: Some(100.0),
                has_animal_origin_parts: Some(false),
                has_metal_trims: Some(false),
                has_packaging: Some(true),
                assessment_date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            },
        );
        assert_eq!(early.status, ApplicabilityStatus::NotApplicable);
    }
}
