//! Bodies of the 2FA management endpoints.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{second_factor, totp_code};
use crate::{
    auth::{service::SecondFactor, two_factor::Enrollment},
    error::AppResult,
};

/// Add the account to an authenticator app, then confirm with `enable`.
#[derive(Serialize, ToSchema)]
pub struct TwoFactorSetupResponse {
    /// Base32 secret, for typing in by hand.
    pub secret: String,
    /// `otpauth://totp/...` URI; show it as a QR code.
    pub otpauth_uri: String,
}

impl From<Enrollment> for TwoFactorSetupResponse {
    fn from(enrollment: Enrollment) -> Self {
        Self {
            secret: enrollment.secret,
            otpauth_uri: enrollment.otpauth_uri,
        }
    }
}

/// Turns 2FA on: the account password and the first code from the app.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EnableTwoFactorRequest {
    pub password: String,
    #[schema(example = "123456")]
    pub code: String,
}

impl EnableTwoFactorRequest {
    pub fn into_parts(self) -> AppResult<(String, String)> {
        Ok((self.password, totp_code(&self.code)?))
    }
}

/// The account password plus exactly one of `code` and `recovery_code`.
/// Used to turn 2FA off and to get new recovery codes.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfirmTwoFactorRequest {
    pub password: String,
    #[schema(example = "123456")]
    pub code: Option<String>,
    pub recovery_code: Option<String>,
}

impl ConfirmTwoFactorRequest {
    pub fn into_parts(self) -> AppResult<(String, SecondFactor)> {
        let factor = second_factor(self.code, self.recovery_code)?;
        Ok((self.password, factor))
    }
}

/// Single-use recovery codes. Shown only now: the server keeps only hashes.
#[derive(Serialize, ToSchema)]
pub struct RecoveryCodesResponse {
    pub recovery_codes: Vec<String>,
}
