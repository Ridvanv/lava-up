//! Request and response bodies for the auth API.
//!
//! Request types hold passwords, so they deliberately do not derive `Debug`.

mod login;
mod two_factor;

pub use login::{
    ChallengeResponse, LoginResponse, RefreshTokenRequest, SecondStepRequest, TokenLoginResponse,
    TokenResponse,
};
pub use two_factor::{
    ConfirmTwoFactorRequest, EnableTwoFactorRequest, RecoveryCodesResponse, TwoFactorSetupResponse,
};

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{
    model::ClientKind,
    password::Password,
    permission::Permission,
    service::{LoginCommand, SecondFactor},
};
use crate::{
    error::{AppError, AppResult},
    users::{dto::UserResponse, values::Email},
    validation::Validator,
};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct LoginRequest {
    #[schema(example = "jane@example.com")]
    pub email: String,
    pub password: String,
}

impl LoginRequest {
    pub fn into_command(self, client: ClientKind) -> LoginCommand {
        LoginCommand {
            email: self.email,
            password: self.password,
            client,
        }
    }
}

/// Validates the second factor of a request: exactly one of `code` (six digits
/// from the authenticator app; spaces ignored) and `recovery_code`.
pub(crate) fn second_factor(
    code: Option<String>,
    recovery_code: Option<String>,
) -> AppResult<SecondFactor> {
    match (code, recovery_code) {
        (Some(code), None) => totp_code(&code).map(SecondFactor::Code),
        (None, Some(recovery_code)) if !recovery_code.trim().is_empty() => {
            Ok(SecondFactor::RecoveryCode(recovery_code))
        }
        (None, Some(_)) => Err(AppError::field("recovery_code", "must not be empty")),
        (Some(_), Some(_)) | (None, None) => {
            Err(AppError::field("code", "send either code or recovery_code"))
        }
    }
}

/// Six digits from the authenticator app, with any spaces removed.
pub(crate) fn totp_code(code: &str) -> AppResult<String> {
    let digits: String = code.chars().filter(|character| *character != ' ').collect();
    if digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_digit()) {
        Ok(digits)
    } else {
        Err(AppError::field("code", "must be 6 digits"))
    }
}

/// Returned by browser login (when no second factor is needed) and refresh.
#[derive(Serialize, ToSchema)]
pub struct SessionResponse {
    pub user: UserResponse,
    /// Send this value in the `X-CSRF-Token` header on every POST/PUT/PATCH/DELETE.
    /// It is also available in the CSRF cookie.
    pub csrf_token: String,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

impl ChangePasswordRequest {
    pub fn into_parts(self) -> AppResult<(String, Password)> {
        let mut validator = Validator::default();
        let new = validator.check("new_password", Password::parse(self.new_password));
        let Some(new) = new else {
            return Err(validator.into_error());
        };
        Ok((self.current_password, new))
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ForgotPasswordRequest {
    pub email: String,
}

impl ForgotPasswordRequest {
    pub fn into_email(self) -> AppResult<Email> {
        let mut validator = Validator::default();
        let email = validator.check("email", Email::parse(&self.email));
        email.ok_or_else(|| validator.into_error())
    }
}

/// Used for both password reset and account activation: a token from the
/// emailed link plus the new password.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SetPasswordRequest {
    pub token: String,
    pub password: String,
}

impl SetPasswordRequest {
    pub fn into_parts(self) -> AppResult<(String, Password)> {
        let mut validator = Validator::default();
        let password = validator.check("password", Password::parse(self.password));
        let Some(password) = password else {
            return Err(validator.into_error());
        };
        Ok((self.token, password))
    }
}

/// The logged-in user and what their role allows. Clients may use
/// `permissions` to show or hide actions; the backend enforces them regardless.
#[derive(Serialize, ToSchema)]
pub struct MeResponse {
    #[serde(flatten)]
    pub user: UserResponse,
    pub permissions: Vec<Permission>,
    pub two_factor_enabled: bool,
    /// Per-workspace caps and effective permissions for this caller.
    pub workspaces: Vec<crate::access::model::WorkspaceAccess>,
}
