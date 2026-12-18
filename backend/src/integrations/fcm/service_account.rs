use anyhow::{Context, anyhow};
use serde::Deserialize;

/// `Debug` is written by hand so the private key never reaches a log line.
#[derive(Clone, Deserialize)]
pub struct ServiceAccount {
    pub client_email: String,
    pub private_key: String,
    pub token_uri: String,
    pub project_id: Option<String>,
}

impl std::fmt::Debug for ServiceAccount {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ServiceAccount")
            .field("client_email", &self.client_email)
            .field("private_key", &"<redacted>")
            .field("token_uri", &self.token_uri)
            .field("project_id", &self.project_id)
            .finish()
    }
}

impl ServiceAccount {
    pub fn from_json(raw: &str) -> anyhow::Result<Self> {
        let account: Self = serde_json::from_str(raw).context("invalid service account JSON")?;
        account.validate()?;
        Ok(account)
    }

    fn validate(&self) -> anyhow::Result<()> {
        if self.client_email.trim().is_empty() {
            return Err(anyhow!("client_email is required"));
        }
        if self.private_key.trim().is_empty() {
            return Err(anyhow!("private_key is required"));
        }
        if self.token_uri.trim().is_empty() {
            return Err(anyhow!("token_uri is required"));
        }
        super::signing::signing_key(&self.private_key)
            .context("private_key is not a valid RSA PEM")?;
        Ok(())
    }
}

pub fn validate_service_account_json(raw: &str) -> anyhow::Result<()> {
    ServiceAccount::from_json(raw).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::validate_service_account_json;

    #[test]
    fn debug_output_redacts_the_private_key() {
        let account = super::ServiceAccount {
            client_email: "push@example.iam.gserviceaccount.com".into(),
            private_key: "-----BEGIN PRIVATE KEY-----secret".into(),
            token_uri: "https://oauth2.googleapis.com/token".into(),
            project_id: None,
        };
        let printed = format!("{account:?}");
        assert!(!printed.contains("secret"));
        assert!(printed.contains("<redacted>"));
    }

    #[test]
    fn rejects_invalid_json() {
        let err = validate_service_account_json("not json").unwrap_err();
        assert!(err.to_string().contains("invalid service account JSON"));
    }
}
