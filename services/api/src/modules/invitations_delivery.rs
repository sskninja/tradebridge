use crate::error::AppError;

/// Minimal replaceable interface for delivering organisation invitations.
/// Swap with an SMTP/Resend/Postmark implementation in a later phase.
pub trait InvitationDelivery: Send + Sync {
    fn send_invitation(
        &self,
        recipient_email: &str,
        organisation_name: &str,
        invite_url: &str,
    ) -> Result<(), AppError>;
}

pub struct DevInvitationDelivery {
    pub expose_dev_link: bool,
}

impl InvitationDelivery for DevInvitationDelivery {
    fn send_invitation(
        &self,
        recipient_email: &str,
        organisation_name: &str,
        invite_url: &str,
    ) -> Result<(), AppError> {
        if self.expose_dev_link {
            tracing::info!(
                recipient = %recipient_email,
                organisation = %organisation_name,
                "development invitation link generated: {invite_url}"
            );
        } else {
            tracing::info!(
                recipient = %recipient_email,
                organisation = %organisation_name,
                "invitation queued for delivery"
            );
        }
        Ok(())
    }
}
