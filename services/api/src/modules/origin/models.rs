use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OriginEligibilityStatus {
    NotAssessed,
    PotentiallyQualifying,
    DoesNotQualify,
    InsufficientInformation,
    RequiresHumanReview,
    NotApplicable,
}

impl OriginEligibilityStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotAssessed => "NOT_ASSESSED",
            Self::PotentiallyQualifying => "POTENTIALLY_QUALIFYING",
            Self::DoesNotQualify => "DOES_NOT_QUALIFY",
            Self::InsufficientInformation => "INSUFFICIENT_INFORMATION",
            Self::RequiresHumanReview => "REQUIRES_HUMAN_REVIEW",
            Self::NotApplicable => "NOT_APPLICABLE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TariffEligibilityStatus {
    NotAssessed,
    PreferentialRateAvailable,
    FuturePreferentialRate,
    PreferentialRateNotAvailable,
    DataUnavailable,
}

impl TariffEligibilityStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotAssessed => "NOT_ASSESSED",
            Self::PreferentialRateAvailable => "PREFERENTIAL_RATE_AVAILABLE",
            Self::FuturePreferentialRate => "FUTURE_PREFERENTIAL_RATE",
            Self::PreferentialRateNotAvailable => "PREFERENTIAL_RATE_NOT_AVAILABLE",
            Self::DataUnavailable => "DATA_UNAVAILABLE",
        }
    }
}

#[derive(Debug, Serialize, FromRow)]
pub struct OriginRuleView {
    pub id: Uuid,
    pub agreement_id: Option<Uuid>,
    pub classification_system: String,
    pub classification_code: Option<String>,
    pub product_description: Option<String>,
    pub rule_type: String,
    pub rule_text: String,
    pub source_location: Option<String>,
    pub verification_status: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ProcessingStep {
    pub id: Uuid,
    pub product_id: Uuid,
    pub process_name: String,
    pub process_description: Option<String>,
    pub performed_in_country: Option<String>,
    pub performed_by: Option<String>,
    pub processing_date: Option<NaiveDate>,
    pub supporting_notes: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct SupplierDeclaration {
    pub id: Uuid,
    pub supplier_name: Option<String>,
    pub supplier_country: Option<String>,
    pub supplier_reference: Option<String>,
    pub declaration_type: String,
    pub declaration_period_start: Option<NaiveDate>,
    pub declaration_period_end: Option<NaiveDate>,
    pub verification_status: String,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct OriginAssessmentView {
    pub id: Uuid,
    pub product_id: Uuid,
    pub agreement_id: Option<Uuid>,
    pub origin_rule_id: Option<Uuid>,
    pub origin_country: Option<String>,
    pub destination_country: Option<String>,
    pub assessment_status: String,
    pub tariff_eligibility_status: String,
    pub origin_eligibility_status: String,
    pub missing_information: serde_json::Value,
    pub assessment_summary: Option<String>,
    pub assessment_version: i32,
    pub review_status: String,
    pub reviewed_by: Option<Uuid>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct AssessmentEvidenceView {
    pub id: Uuid,
    pub assessment_id: Uuid,
    pub evidence_type: String,
    pub related_document_id: Option<Uuid>,
    pub related_material_id: Option<Uuid>,
    pub related_processing_step_id: Option<Uuid>,
    pub description: Option<String>,
    pub verification_status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct AssessmentResultRow {
    pub id: Uuid,
    pub assessment_id: Uuid,
    pub rule_component: String,
    pub result_status: String,
    pub explanation: String,
    pub created_at: DateTime<Utc>,
}
