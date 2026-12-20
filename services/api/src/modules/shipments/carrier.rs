use crate::error::AppError;

/// Lightweight replaceable carrier tracking adapter interface.
/// Inactive until a real carrier integration is configured.
pub trait CarrierTrackingAdapter: Send + Sync {
    fn provider_name(&self) -> &'static str;
    fn lookup_tracking(&self, tracking_reference: &str) -> Result<Option<String>, AppError>;
}

pub struct ManualTrackingAdapter;

impl CarrierTrackingAdapter for ManualTrackingAdapter {
    fn provider_name(&self) -> &'static str {
        "manual"
    }

    fn lookup_tracking(&self, _tracking_reference: &str) -> Result<Option<String>, AppError> {
        Ok(None)
    }
}
