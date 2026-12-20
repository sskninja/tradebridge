use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AgreementLegalStatus {
    Negotiated,
    Signed,
    RatificationPending,
    Ratified,
    ProvisionallyApplied,
    InForce,
    Suspended,
    Terminated,
}

impl AgreementLegalStatus {
    pub fn from_db(s: &str) -> Option<Self> {
        match s {
            "NEGOTIATED" => Some(Self::Negotiated),
            "SIGNED" => Some(Self::Signed),
            "RATIFICATION_PENDING" => Some(Self::RatificationPending),
            "RATIFIED" => Some(Self::Ratified),
            "PROVISIONALLY_APPLIED" => Some(Self::ProvisionallyApplied),
            "IN_FORCE" => Some(Self::InForce),
            "SUSPENDED" => Some(Self::Suspended),
            "TERMINATED" => Some(Self::Terminated),
            _ => None,
        }
    }

    pub fn is_preferential_active(self) -> bool {
        matches!(self, Self::ProvisionallyApplied | Self::InForce)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TariffResultStatus {
    Confirmed,
    Estimated,
    FtaNotYetApplicable,
    RequiresClassificationReview,
    RequiresSourceVerification,
    DataUnavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RateType {
    AdValorem,
    Specific,
    Compound,
    Mixed,
    Preferential,
    Mfn,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TariffSourceInfo {
    pub source_name: String,
    pub source_url: String,
    pub jurisdiction: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TariffRateSummary {
    pub rate_type: String,
    pub rate_value_pct: Option<f64>,
    pub rate_unit: Option<String>,
    pub currency_code: Option<String>,
    pub valid_from: Option<NaiveDate>,
    pub valid_to: Option<NaiveDate>,
    pub staging_category: Option<String>,
    pub verification_status: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct AgreementStatusView {
    pub id: Uuid,
    pub agreement_name: String,
    pub exporting_country: String,
    pub importing_country_or_region: String,
    pub legal_status: String,
    pub signed_at: Option<NaiveDate>,
    pub entered_into_force_at: Option<NaiveDate>,
    pub provisionally_applied_at: Option<NaiveDate>,
    pub last_verified_at: Option<DateTime<Utc>>,
    pub source_name: Option<String>,
    pub source_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TariffLookupResponse {
    pub status: TariffResultStatus,
    pub classification_system: String,
    pub classification_code: String,
    pub origin_country: String,
    pub destination_country: String,
    pub calculation_date: NaiveDate,
    pub agreement_legal_status: Option<AgreementLegalStatus>,
    pub preferential_applicable_now: bool,
    pub effective_date: Option<NaiveDate>,
    pub mfn_rate: Option<TariffRateSummary>,
    pub fta_scheduled_rate: Option<TariffRateSummary>,
    pub sources: Vec<TariffSourceInfo>,
    pub warnings: Vec<String>,
}
