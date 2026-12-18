//! Bodies of the two-step login and the native (bearer token) endpoints.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;

use super::{SessionResponse, second_factor};
use crate::{
    auth::service::{LoginOutcome, PendingLogin, SecondFactor},
    error::AppResult,
    users::dto::UserResponse,
};

/// Browser login result. `status` tells which shape it is.
#[derive(Serialize, ToSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum LoginResponse {
    /// Logged in; the session cookies are set.
    Authenticated(SessionResponse),
    /// Password accepted; send a code to `POST /api/v1/auth/login/two-factor`.
    TwoFactorRequired(ChallengeResponse),
}

/// Native login result. `status` tells which shape it is.
#[derive(Serialize, ToSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum TokenLoginResponse {
    /// Logged in.
    Authenticated(TokenResponse),
    /// Password accepted; send a code to `POST /api/v1/auth/token/two-factor`.
    TwoFactorRequired(ChallengeResponse),
}

/// A pending login waiting for the second factor.
#[derive(Serialize, ToSchema)]
pub struct ChallengeResponse {
    /// Send back with the code. Valid for a few minutes and a few attempts.
    pub challenge_token: String,
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,
}

impl From<PendingLogin> for ChallengeResponse {
    fn from(pending: PendingLogin) -> Self {
        Self {
            challenge_token: pending.challenge_token,
            expires_at: pending.expires_at,
        }
    }
}

/// Second login step: the challenge plus exactly one of `code` and `recovery_code`.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SecondStepRequest {
    pub challenge_token: String,
    /// Six digits from the authenticator app.
    #[schema(example = "123456")]
    pub code: Option<String>,
    /// One of the recovery codes, e.g. `abcd-efgh-jkmn-pqrs`. Each works once.
    pub recovery_code: Option<String>,
}

impl SecondStepRequest {
    pub fn into_parts(self) -> AppResult<(String, SecondFactor)> {
        let factor = second_factor(self.code, self.recovery_code)?;
        Ok((self.challenge_token, factor))
    }
}

/// Tokens for a native client. Keep the refresh token in OS-protected storage;
/// send the access token as `Authorization: Bearer <access_token>`.
#[derive(Serialize, ToSchema)]
pub struct TokenResponse {
    pub access_token: String,
    /// Exchange at `POST /api/v1/auth/token/refresh` when the access token expires.
    /// Works once; every refresh returns a new one.
    pub refresh_token: String,
    /// Always `Bearer`.
    pub token_type: &'static str,
    #[serde(with = "time::serde::rfc3339")]
    pub access_expires_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub refresh_expires_at: OffsetDateTime,
    pub user: UserResponse,
}

impl From<LoginOutcome> for TokenResponse {
    fn from(outcome: LoginOutcome) -> Self {
        Self {
            access_token: outcome.tokens.session_token,
            refresh_token: outcome.tokens.refresh_token,
            token_type: "Bearer",
            access_expires_at: outcome.access_expires_at,
            refresh_expires_at: outcome.refresh_expires_at,
            user: outcome.user.into(),
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}
