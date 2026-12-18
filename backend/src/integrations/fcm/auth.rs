use std::time::{Duration, Instant};

use anyhow::Context;
use serde::{Deserialize, Serialize};

use super::{
    ServiceAccount,
    signing::{sign_jwt, signing_key},
};

const TOKEN_SCOPE: &str = "https://www.googleapis.com/auth/firebase.messaging";
const TOKEN_SKEW: Duration = Duration::from_secs(60);
const MIN_TOKEN_TTL: Duration = Duration::from_secs(60);

#[derive(Clone)]
pub(super) struct CachedToken {
    pub access_token: String,
    pub expires_at: Instant,
}

pub(super) fn build_assertion(account: &ServiceAccount) -> anyhow::Result<String> {
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    let claims = AssertionClaims {
        iss: &account.client_email,
        scope: TOKEN_SCOPE,
        aud: &account.token_uri,
        iat: now,
        exp: now + 3600,
    };
    let key = signing_key(&account.private_key).context("invalid service account private key")?;
    sign_jwt(&key, &claims)
}

pub(super) async fn fetch_access_token(
    http: &reqwest::Client,
    account: &ServiceAccount,
) -> anyhow::Result<CachedToken> {
    let assertion = build_assertion(account)?;
    let body = format!(
        "grant_type={}&assertion={}",
        urlencoding("urn:ietf:params:oauth:grant-type:jwt-bearer"),
        urlencoding(&assertion)
    );
    let response = http
        .post(&account.token_uri)
        .header(
            reqwest::header::CONTENT_TYPE,
            "application/x-www-form-urlencoded",
        )
        .body(body)
        .send()
        .await
        .context("token request failed")?;
    let status = response.status();
    if !status.is_success() {
        // The body is not included: it is not needed and may echo the assertion.
        anyhow::bail!("token endpoint returned {status}");
    }
    let body: TokenResponse = response
        .json()
        .await
        .with_context(|| format!("token response {status}"))?;
    let ttl = Duration::from_secs(body.expires_in.max(MIN_TOKEN_TTL.as_secs()));
    Ok(CachedToken {
        access_token: body.access_token,
        expires_at: Instant::now() + ttl,
    })
}

pub(super) fn is_token_fresh(cached: &CachedToken) -> bool {
    cached.expires_at > Instant::now() + TOKEN_SKEW
}

#[derive(Serialize)]
struct AssertionClaims<'a> {
    iss: &'a str,
    scope: &'a str,
    aud: &'a str,
    iat: i64,
    exp: i64,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    #[serde(default = "default_exp")]
    expires_in: u64,
}

fn default_exp() -> u64 {
    3600
}

fn urlencoding(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(char::from(byte))
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}
