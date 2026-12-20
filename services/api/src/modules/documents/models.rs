use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DocumentType {
    CommercialInvoice,
    ProformaInvoice,
    PackingList,
    PurchaseOrder,
    BillOfLading,
    AirWaybill,
    CertificateOfOrigin,
    SupplierDeclaration,
    ProductSpecification,
    TestReport,
    CustomsDeclaration,
    Other,
}

impl DocumentType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CommercialInvoice => "COMMERCIAL_INVOICE",
            Self::ProformaInvoice => "PROFORMA_INVOICE",
            Self::PackingList => "PACKING_LIST",
            Self::PurchaseOrder => "PURCHASE_ORDER",
            Self::BillOfLading => "BILL_OF_LADING",
            Self::AirWaybill => "AIR_WAYBILL",
            Self::CertificateOfOrigin => "CERTIFICATE_OF_ORIGIN",
            Self::SupplierDeclaration => "SUPPLIER_DECLARATION",
            Self::ProductSpecification => "PRODUCT_SPECIFICATION",
            Self::TestReport => "TEST_REPORT",
            Self::CustomsDeclaration => "CUSTOMS_DECLARATION",
            Self::Other => "OTHER",
        }
    }
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentView {
    pub id: Uuid,
    pub organisation_id: Uuid,
    pub product_id: Option<Uuid>,
    pub original_filename: Option<String>,
    pub display_name: Option<String>,
    pub document_type: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub checksum: Option<String>,
    pub storage_bucket: String,
    pub storage_path: String,
    pub current_version_id: Option<Uuid>,
    pub processing_status: String,
    pub expiry_date: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentVersionView {
    pub id: Uuid,
    pub document_id: Uuid,
    pub version_number: i32,
    pub storage_path: String,
    pub checksum: Option<String>,
    pub file_size_bytes: Option<i64>,
    pub mime_type: Option<String>,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentExtractionView {
    pub id: Uuid,
    pub document_id: Uuid,
    pub version_id: Uuid,
    pub provider_name: String,
    pub extraction_status: String,
    pub extracted_fields: serde_json::Value,
    pub user_corrections: serde_json::Value,
    pub review_status: String,
    pub reviewed_by: Option<Uuid>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DocumentDetailResponse {
    pub document: DocumentView,
    pub versions: Vec<DocumentVersionView>,
    pub latest_extraction: Option<DocumentExtractionView>,
    pub malware_scan_note: &'static str,
}
