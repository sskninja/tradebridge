use crate::error::AppError;

/// Minimal replaceable interface for delivering organisation invitations.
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
        if let Ok(api_key) = std::env::var("RESEND_API_KEY") {
            if !api_key.trim().is_empty() {
                let from_email = std::env::var("RESEND_FROM_EMAIL")
                    .unwrap_or_else(|_| "TradeBridge <onboarding@resend.dev>".to_string());
                let to = recipient_email.to_string();
                let org = organisation_name.to_string();
                let url = invite_url.to_string();

                tokio::spawn(async move {
                    let client = reqwest::Client::new();
                    let body = serde_json::json!({
                        "from": from_email,
                        "to": [to],
                        "subject": format!("You are invited to join {org} on TradeBridge"),
                        "html": format!(
                            "<p>You have been invited to join <strong>{org}</strong> on TradeBridge.</p><p><a href=\"{url}\">Accept Invitation</a></p>"
                        )
                    });

                    match client
                        .post("https://api.resend.com/emails")
                        .bearer_auth(api_key.trim())
                        .json(&body)
                        .send()
                        .await
                    {
                        Ok(res) if res.status().is_success() => {
                            tracing::info!(organisation = %org, "invitation email sent via Resend");
                        }
                        Ok(res) => {
                            let status = res.status();
                            let err_text = res.text().await.unwrap_or_default();
                            tracing::error!(%status, body = %err_text, "Resend email delivery failed");
                        }
                        Err(err) => {
                            tracing::error!(error = %err, "Resend HTTP request failed");
                        }
                    }
                });
                return Ok(());
            }
        }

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
                "invitation queued for delivery (RESEND_API_KEY not configured)"
            );
        }
        Ok(())
    }
}

pub fn send_org_created_email(recipient_email: &str, organisation_name: &str, country_code: &str) {
    let Ok(api_key) = std::env::var("RESEND_API_KEY") else {
        return;
    };
    if api_key.trim().is_empty() || recipient_email.trim().is_empty() {
        return;
    }
    let from_email = std::env::var("RESEND_FROM_EMAIL")
        .unwrap_or_else(|_| "TradeBridge <onboarding@resend.dev>".to_string());
    let to = recipient_email.trim().to_string();
    let org = organisation_name.to_string();
    let cc = country_code.to_string();

    tokio::spawn(async move {
        let client = reqwest::Client::new();
        let body = serde_json::json!({
            "from": from_email,
            "to": [to],
            "subject": format!("Workspace created: {org} on TradeBridge"),
            "html": format!(
                "<p>Your organisation <strong>{org}</strong> ({cc}) has been created on TradeBridge.</p><p>You can now add products, create trade projects, and invite team members.</p>"
            )
        });

        match client
            .post("https://api.resend.com/emails")
            .bearer_auth(api_key.trim())
            .json(&body)
            .send()
            .await
        {
            Ok(res) if res.status().is_success() => {
                tracing::info!(organisation = %org, "organisation creation email sent via Resend");
            }
            Ok(res) => {
                let status = res.status();
                let err_text = res.text().await.unwrap_or_default();
                tracing::error!(%status, body = %err_text, "Resend org creation email failed");
            }
            Err(err) => {
                tracing::error!(error = %err, "Resend HTTP request failed");
            }
        }
    });
}
