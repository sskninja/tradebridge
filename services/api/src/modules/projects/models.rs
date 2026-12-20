use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PoStatus {
    Draft,
    Issued,
    Acknowledged,
    InProduction,
    ReadyForDispatch,
    Dispatched,
    Completed,
    Cancelled,
}

impl PoStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Issued => "ISSUED",
            Self::Acknowledged => "ACKNOWLEDGED",
            Self::InProduction => "IN_PRODUCTION",
            Self::ReadyForDispatch => "READY_FOR_DISPATCH",
            Self::Dispatched => "DISPATCHED",
            Self::Completed => "COMPLETED",
            Self::Cancelled => "CANCELLED",
        }
    }

    pub fn from_db(s: &str) -> Option<Self> {
        match s {
            "DRAFT" => Some(Self::Draft),
            "ISSUED" => Some(Self::Issued),
            "ACKNOWLEDGED" => Some(Self::Acknowledged),
            "IN_PRODUCTION" => Some(Self::InProduction),
            "READY_FOR_DISPATCH" => Some(Self::ReadyForDispatch),
            "DISPATCHED" => Some(Self::Dispatched),
            "COMPLETED" => Some(Self::Completed),
            "CANCELLED" => Some(Self::Cancelled),
            _ => None,
        }
    }
}

#[derive(Debug, Serialize, FromRow)]
pub struct TradeProjectView {
    pub id: Uuid,
    pub owner_organisation_id: Uuid,
    pub project_reference: Option<String>,
    pub title: String,
    pub project_type: String,
    pub trade_direction: String,
    pub source_country: Option<String>,
    pub destination_country: Option<String>,
    pub currency: String,
    pub status: String,
    pub target_delivery_date: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ProjectProductLine {
    pub id: Uuid,
    pub project_id: Uuid,
    pub product_id: Option<Uuid>,
    pub description: String,
    pub quantity: f64,
    pub unit: String,
    pub target_unit_price: Option<f64>,
    pub currency: String,
    pub origin_requirement: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ProjectParticipantView {
    pub id: Uuid,
    pub project_id: Uuid,
    pub organisation_id: Uuid,
    pub organisation_name: Option<String>,
    pub role: String,
    pub invitation_status: String,
    pub invited_at: DateTime<Utc>,
    pub accepted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct RfqView {
    pub id: Uuid,
    pub project_id: Uuid,
    pub buyer_organisation_id: Uuid,
    pub supplier_organisation_id: Uuid,
    pub rfq_reference: String,
    pub response_deadline: Option<NaiveDate>,
    pub currency: String,
    pub delivery_destination: Option<String>,
    pub incoterm: Option<String>,
    pub payment_terms: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct QuotationView {
    pub id: Uuid,
    pub rfq_id: Uuid,
    pub project_id: Uuid,
    pub buyer_organisation_id: Uuid,
    pub supplier_organisation_id: Uuid,
    pub quotation_reference: String,
    pub version_number: i32,
    pub valid_until: Option<NaiveDate>,
    pub currency: String,
    pub payment_terms: Option<String>,
    pub incoterm: Option<String>,
    pub lead_time_days: Option<i32>,
    pub moq: Option<i32>,
    pub shipping_estimate: Option<f64>,
    pub total_amount: f64,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct PurchaseOrderView {
    pub id: Uuid,
    pub project_id: Uuid,
    pub buyer_organisation_id: Option<Uuid>,
    pub supplier_organisation_id: Option<Uuid>,
    pub quotation_id: Option<Uuid>,
    pub reference_no: String,
    pub currency: String,
    pub total_amount: f64,
    pub incoterm: Option<String>,
    pub delivery_destination: Option<String>,
    pub payment_terms: Option<String>,
    pub promised_delivery_date: Option<NaiveDate>,
    pub status: String,
    pub issued_at: Option<DateTime<Utc>>,
    pub acknowledged_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}
