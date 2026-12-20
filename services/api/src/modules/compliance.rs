use axum::{routing::post, Json, Router};
use serde::{Deserialize, Serialize};

use crate::{auth::AuthUser, AppState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ApplicabilityLabel {
    Mandatory,
    Conditional,
    BuyerSpecific,
    Recommended,
    RequiresVerification,
}

#[derive(Debug, Deserialize)]
pub struct ComplianceCheckInput {
    pub destination_country: String,
    pub textile_fibre_pct: f64,
    pub has_animal_origin_parts: bool,
    pub has_metal_trims: bool,
}

#[derive(Debug, Serialize)]
pub struct ComplianceRequirementItem {
    pub code: &'static str,
    pub title: &'static str,
    pub applicability: ApplicabilityLabel,
    pub rationale: String,
    pub source: &'static str,
}

/// Evaluates verified EU textile compliance requirements without fabricating CBAM/EUDR scope.
pub fn evaluate_textile_compliance(input: &ComplianceCheckInput) -> Vec<ComplianceRequirementItem> {
    let dest = input.destination_country.trim().to_ascii_uppercase();
    let mut items = Vec::new();

    if input.textile_fibre_pct >= 80.0 {
        items.push(ComplianceRequirementItem {
            code: "EU_1007_2011_FIBRE_LABEL",
            title: "Textile Fibre Composition & Language Labelling",
            applicability: ApplicabilityLabel::Mandatory,
            rationale: format!(
                "Applies to products with >= 80% textile fibres by weight placed on the {} market; requires Annex I generic fibre names in descending weight order in the destination official language.",
                dest
            ),
            source: "Regulation (EU) No 1007/2011",
        });
    } else {
        items.push(ComplianceRequirementItem {
            code: "EU_1007_2011_SCOPE_CHECK",
            title: "Textile Labelling Scope Verification",
            applicability: ApplicabilityLabel::RequiresVerification,
            rationale: "Product has < 80% textile fibres by weight; verify whether specific components trigger Regulation (EU) No 1007/2011.".into(),
            source: "Regulation (EU) No 1007/2011",
        });
    }

    if input.has_animal_origin_parts {
        items.push(ComplianceRequirementItem {
            code: "EU_1007_2011_ANIMAL_ORIGIN",
            title: "Non-Textile Parts of Animal Origin Disclosure",
            applicability: ApplicabilityLabel::Mandatory,
            rationale: "Product contains non-textile parts of animal origin (e.g., leather patch, horn/bone buttons); label must state 'Contains non-textile parts of animal origin'.".into(),
            source: "Regulation (EU) No 1007/2011, Art. 12",
        });
    }

    items.push(ComplianceRequirementItem {
        code: "REACH_ANNEX_XVII",
        title: "REACH Chemical Restrictions (Azo Dyes, Formaldehyde, Heavy Metals)",
        applicability: ApplicabilityLabel::Mandatory,
        rationale: "All textile articles placed on the EU market must comply with REACH Annex XVII substance limits; third-party lab testing is standard buyer evidence.".into(),
        source: "Regulation (EC) No 1907/2006 (REACH)",
    });

    if input.has_metal_trims {
        items.push(ComplianceRequirementItem {
            code: "REACH_NICKEL_RELEASE",
            title: "Nickel Release Testing for Metal Trims",
            applicability: ApplicabilityLabel::Conditional,
            rationale: "Metal buttons, zippers, or rivets in prolonged skin contact are subject to REACH Annex XVII Entry 27 nickel release limits.".into(),
            source: "Regulation (EC) No 1907/2006 (REACH Annex XVII, Entry 27)",
        });
    }

    items.push(ComplianceRequirementItem {
        code: "GPSR_2023_988",
        title: "General Product Safety & EU Responsible Person Traceability",
        applicability: ApplicabilityLabel::Mandatory,
        rationale: "Consumer textile products require batch/serial traceability and manufacturer + EU Responsible Person postal/electronic contact details on product or packaging.".into(),
        source: "Regulation (EU) 2023/988 (GPSR)",
    });

    if dest == "DE" {
        items.push(ComplianceRequirementItem {
            code: "DE_VERPACKG_LUCID",
            title: "German Packaging Act (VerpackG / LUCID) Registration Check",
            applicability: ApplicabilityLabel::RequiresVerification,
            rationale: "Retail/shipment packaging placed on the German market typically requires LUCID registration by the German importer / first distributor.".into(),
            source: "Verpackungsgesetz (VerpackG)",
        });
    }

    items
}

async fn check_compliance_handler(
    _user: AuthUser,
    Json(input): Json<ComplianceCheckInput>,
) -> Json<Vec<ComplianceRequirementItem>> {
    Json(evaluate_textile_compliance(&input))
}

pub fn router() -> Router<AppState> {
    Router::new().route("/api/v1/compliance/check", post(check_compliance_handler))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cotton_apparel_with_metal_trims_to_germany_returns_expected_rules() {
        let items = evaluate_textile_compliance(&ComplianceCheckInput {
            destination_country: "DE".into(),
            textile_fibre_pct: 98.0,
            has_animal_origin_parts: false,
            has_metal_trims: true,
        });
        assert!(items.iter().any(|i| i.code == "EU_1007_2011_FIBRE_LABEL"));
        assert!(items.iter().any(|i| i.code == "REACH_NICKEL_RELEASE"));
        assert!(items.iter().any(|i| i.code == "DE_VERPACKG_LUCID"));
        assert!(!items.iter().any(|i| i.code == "EU_1007_2011_ANIMAL_ORIGIN"));
    }
}
