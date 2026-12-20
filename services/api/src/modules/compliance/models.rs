use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ApplicabilityStatus {
    Applicable,
    NotApplicable,
    Conditional,
    RequiresReview,
    Unknown,
}

impl ApplicabilityStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Applicable => "APPLICABLE",
            Self::NotApplicable => "NOT_APPLICABLE",
            Self::Conditional => "CONDITIONAL",
            Self::RequiresReview => "REQUIRES_REVIEW",
            Self::Unknown => "UNKNOWN",
        }
    }
}

#[derive(Debug, Serialize, FromRow)]
pub struct ComplianceRequirementView {
    pub id: Uuid,
    pub requirement_code: Option<String>,
    pub requirement_name: Option<String>,
    pub description: Option<String>,
    pub requirement_category: Option<String>,
    pub requirement_type: Option<String>,
    pub jurisdiction: Option<String>,
    pub source_location: Option<String>,
    pub effective_from: Option<NaiveDate>,
    pub effective_to: Option<NaiveDate>,
    pub verification_status: String,
    pub source_name: Option<String>,
    pub source_url: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ComplianceAssessmentView {
    pub id: Uuid,
    pub product_id: Uuid,
    pub destination_country: Option<String>,
    pub assessment_status: String,
    pub overall_readiness: String,
    pub assessment_date: NaiveDate,
    pub summary: Option<String>,
    pub reviewed_by: Option<Uuid>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ComplianceAssessmentItemView {
    pub id: Uuid,
    pub assessment_id: Uuid,
    pub requirement_id: Uuid,
    pub requirement_code: Option<String>,
    pub requirement_name: Option<String>,
    pub requirement_type: Option<String>,
    pub applicability_status: String,
    pub compliance_status: String,
    pub applicability_reason: Option<String>,
    pub missing_information: serde_json::Value,
    pub notes: Option<String>,
    pub source_url: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ComplianceEvidenceView {
    pub id: Uuid,
    pub assessment_item_id: Uuid,
    pub document_id: Option<Uuid>,
    pub evidence_type: String,
    pub evidence_reference: Option<String>,
    pub issued_by: Option<String>,
    pub issued_at: Option<NaiveDate>,
    pub expires_at: Option<NaiveDate>,
    pub verification_status: String,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ProductTestRecordView {
    pub id: Uuid,
    pub product_id: Uuid,
    pub assessment_id: Option<Uuid>,
    pub test_name: String,
    pub test_standard: Option<String>,
    pub testing_laboratory: Option<String>,
    pub laboratory_accreditation_reference: Option<String>,
    pub test_date: Option<NaiveDate>,
    pub test_result: Option<String>,
    pub result_summary: Option<String>,
    pub document_id: Option<Uuid>,
    pub expires_at: Option<NaiveDate>,
    pub verification_status: String,
    pub created_at: DateTime<Utc>,
}
