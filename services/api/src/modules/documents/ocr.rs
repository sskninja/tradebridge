use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtractionOutcomeStatus {
    NotConfigured,
    Completed,
    Failed,
}

impl ExtractionOutcomeStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotConfigured => "NOT_CONFIGURED",
            Self::Completed => "COMPLETED",
            Self::Failed => "FAILED",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ExtractionResult {
    pub provider_name: &'static str,
    pub status: ExtractionOutcomeStatus,
    pub extracted_fields: serde_json::Value,
    pub error_message: Option<String>,
}

/// Replaceable OCR extraction interface.
/// Never generates mock extracted fields in production.
pub trait ExtractionProvider: Send + Sync {
    fn extract(
        &self,
        document_type: &str,
        storage_path: &str,
        mime_type: &str,
    ) -> Result<ExtractionResult, AppError>;
}

pub struct UnconfiguredExtractionProvider;

impl ExtractionProvider for UnconfiguredExtractionProvider {
    fn extract(
        &self,
        _document_type: &str,
        _storage_path: &str,
        _mime_type: &str,
    ) -> Result<ExtractionResult, AppError> {
        Ok(ExtractionResult {
            provider_name: "unconfigured",
            status: ExtractionOutcomeStatus::NotConfigured,
            extracted_fields: serde_json::json!({}),
            error_message: Some(
                "No OCR provider is configured in this environment. Document storage and manual review remain available.".into(),
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unconfigured_provider_returns_not_configured_without_mock_fields() {
        let provider = UnconfiguredExtractionProvider;
        let res = provider
            .extract("COMMERCIAL_INVOICE", "org/inv.pdf", "application/pdf")
            .unwrap();
        assert_eq!(res.status, ExtractionOutcomeStatus::NotConfigured);
        assert_eq!(res.extracted_fields, serde_json::json!({}));
        assert!(res.error_message.is_some());
    }
}
