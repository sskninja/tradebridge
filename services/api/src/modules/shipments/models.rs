use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TransportMode {
    Sea,
    Air,
    Road,
    Rail,
    Multimodal,
    Other,
}

impl TransportMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sea => "SEA",
            Self::Air => "AIR",
            Self::Road => "ROAD",
            Self::Rail => "RAIL",
            Self::Multimodal => "MULTIMODAL",
            Self::Other => "OTHER",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ShipmentStatus {
    Draft,
    Booked,
    ReadyForDispatch,
    Dispatched,
    InTransit,
    ArrivedAtDestination,
    CustomsClearance,
    OutForDelivery,
    Delivered,
    Exception,
    Cancelled,
}

impl ShipmentStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Booked => "BOOKED",
            Self::ReadyForDispatch => "READY_FOR_DISPATCH",
            Self::Dispatched => "DISPATCHED",
            Self::InTransit => "IN_TRANSIT",
            Self::ArrivedAtDestination => "ARRIVED_AT_DESTINATION",
            Self::CustomsClearance => "CUSTOMS_CLEARANCE",
            Self::OutForDelivery => "OUT_FOR_DELIVERY",
            Self::Delivered => "DELIVERED",
            Self::Exception => "EXCEPTION",
            Self::Cancelled => "CANCELLED",
        }
    }

    pub fn from_db(s: &str) -> Option<Self> {
        match s {
            "DRAFT" => Some(Self::Draft),
            "BOOKED" => Some(Self::Booked),
            "READY_FOR_DISPATCH" => Some(Self::ReadyForDispatch),
            "DISPATCHED" => Some(Self::Dispatched),
            "IN_TRANSIT" => Some(Self::InTransit),
            "ARRIVED_AT_DESTINATION" => Some(Self::ArrivedAtDestination),
            "CUSTOMS_CLEARANCE" => Some(Self::CustomsClearance),
            "OUT_FOR_DELIVERY" => Some(Self::OutForDelivery),
            "DELIVERED" => Some(Self::Delivered),
            "EXCEPTION" => Some(Self::Exception),
            "CANCELLED" => Some(Self::Cancelled),
            _ => None,
        }
    }
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipmentView {
    pub id: Uuid,
    pub organisation_id: Option<Uuid>,
    pub purchase_order_id: Option<Uuid>,
    pub shipment_reference: Option<String>,
    pub transport_mode: String,
    pub shipment_status: String,
    pub origin_country: Option<String>,
    pub origin_location: Option<String>,
    pub destination_country: Option<String>,
    pub destination_location: Option<String>,
    pub carrier_name: Option<String>,
    pub tracking_reference: Option<String>,
    pub bill_of_lading_number: Option<String>,
    pub air_waybill_number: Option<String>,
    pub container_reference: Option<String>,
    pub estimated_departure_at: Option<DateTime<Utc>>,
    pub estimated_arrival_at: Option<DateTime<Utc>>,
    pub actual_arrival_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipmentItemView {
    pub id: Uuid,
    pub shipment_id: Uuid,
    pub description: String,
    pub quantity_shipped: f64,
    pub unit: String,
    pub package_count: Option<i32>,
    pub gross_weight: Option<f64>,
    pub net_weight: Option<f64>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipmentEventView {
    pub id: Uuid,
    pub shipment_id: Uuid,
    pub event_type: String,
    pub event_status: Option<String>,
    pub event_description: String,
    pub location: Option<String>,
    pub occurred_at: DateTime<Utc>,
    pub source: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipmentCostView {
    pub id: Uuid,
    pub shipment_id: Uuid,
    pub cost_category: String,
    pub amount: f64,
    pub currency: String,
    pub description: Option<String>,
    pub recorded_date: NaiveDate,
    pub is_estimated: bool,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ShipmentExceptionView {
    pub id: Uuid,
    pub shipment_id: Uuid,
    pub exception_type: String,
    pub description: String,
    pub severity: String,
    pub resolution_status: String,
    pub resolution_notes: Option<String>,
    pub reported_at: DateTime<Utc>,
}
