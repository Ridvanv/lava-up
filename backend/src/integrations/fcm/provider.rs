use std::{collections::BTreeMap, sync::Arc, time::Duration};

use anyhow::{Context, anyhow};
use serde::Serialize;
use tokio::sync::Mutex;

use super::{
    ServiceAccount,
    auth::{CachedToken, fetch_access_token, is_token_fresh},
};

/// FCM HTTP v1 API origin; tests replace it with a local mock server.
pub const FCM_ENDPOINT: &str = "https://fcm.googleapis.com";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// One data-only message. `Debug` hides the device token.
#[derive(Clone)]
pub struct PushMessage {
    pub token: String,
    pub data: Vec<(String, String)>,
}

impl std::fmt::Debug for PushMessage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PushMessage")
            .field("token", &"<redacted>")
            .field("data", &self.data)
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendOutcome {
    Sent,
    InvalidToken,
    Failed,
}

#[derive(Clone)]
pub struct FcmProvider {
    http: reqwest::Client,
    endpoint: String,
    project_id: String,
    account: ServiceAccount,
    /// Held across a refresh, so concurrent sends share one token request.
    cached: Arc<Mutex<Option<CachedToken>>>,
}

impl FcmProvider {
    pub fn from_file(path: &std::path::Path, project_id: String) -> anyhow::Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        Self::new(ServiceAccount::from_json(&raw)?, project_id, FCM_ENDPOINT)
    }

    /// A provider for an explicit API origin (the token URI comes from the account).
    pub fn new(
        account: ServiceAccount,
        project_id: String,
        endpoint: &str,
    ) -> anyhow::Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .context("cannot build FCM HTTP client")?;
        Ok(Self {
            http,
            endpoint: endpoint.trim_end_matches('/').to_owned(),
            project_id,
            account,
            cached: Arc::new(Mutex::new(None)),
        })
    }

    pub async fn send(&self, message: PushMessage) -> SendOutcome {
        match self.send_inner(message).await {
            Ok(outcome) => outcome,
            Err(error) => {
                tracing::warn!(error = %error, "fcm send failed");
                SendOutcome::Failed
            }
        }
    }

    async fn send_inner(&self, message: PushMessage) -> anyhow::Result<SendOutcome> {
        let access_token = self.access_token().await?;
        let url = format!(
            "{}/v1/projects/{}/messages:send",
            self.endpoint, self.project_id
        );
        let body = FcmSendRequest {
            message: FcmMessage {
                token: message.token,
                data: message.data.into_iter().collect(),
            },
        };
        let response = self
            .http
            .post(url)
            .bearer_auth(access_token)
            .json(&body)
            .send()
            .await
            .context("fcm request failed")?;
        let status = response.status();
        if status.is_success() {
            return Ok(SendOutcome::Sent);
        }
        if status == reqwest::StatusCode::UNAUTHORIZED {
            // Revoked or expired early: fetch a new token on the next send.
            self.cached.lock().await.take();
        }
        let bytes = response.bytes().await.unwrap_or_default();
        if is_invalid_token(status, &bytes) {
            return Ok(SendOutcome::InvalidToken);
        }
        // The body is not logged: provider error details can echo request data.
        Err(anyhow!("fcm returned {status}"))
    }

    /// Fetches an OAuth access token: proves the service account and key are accepted.
    pub async fn check(&self) -> anyhow::Result<()> {
        self.access_token().await.map(|_| ())
    }

    pub fn project_id(&self) -> &str {
        &self.project_id
    }

    async fn access_token(&self) -> anyhow::Result<String> {
        let mut guard = self.cached.lock().await;
        if let Some(cached) = guard.as_ref().filter(|cached| is_token_fresh(cached)) {
            return Ok(cached.access_token.clone());
        }
        let fresh = fetch_access_token(&self.http, &self.account).await?;
        let access_token = fresh.access_token.clone();
        guard.replace(fresh);
        Ok(access_token)
    }
}

/// `UNREGISTERED` (404) means the app was uninstalled or the token rotated;
/// `INVALID_ARGUMENT` (400) for our fixed, data-only payload means the token is malformed.
fn is_invalid_token(status: reqwest::StatusCode, body: &[u8]) -> bool {
    if status == reqwest::StatusCode::NOT_FOUND {
        return true;
    }
    if status != reqwest::StatusCode::BAD_REQUEST {
        return false;
    }
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(body) else {
        return false;
    };
    let mut codes = value
        .pointer("/error/details")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|detail| detail.get("errorCode").and_then(serde_json::Value::as_str));
    codes.any(|code| matches!(code, "UNREGISTERED" | "INVALID_ARGUMENT"))
}

#[derive(Serialize)]
struct FcmSendRequest {
    message: FcmMessage,
}

#[derive(Serialize)]
struct FcmMessage {
    token: String,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    data: BTreeMap<String, String>,
}
