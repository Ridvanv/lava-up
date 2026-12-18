//! Password change, password reset and account activation.

use axum::{extract::State, http::StatusCode};

use crate::{
    auth::{
        dto::{ChangePasswordRequest, ForgotPasswordRequest, SetPasswordRequest},
        service::AuthService,
        session::AuthSession,
    },
    error::AppResult,
    http::{
        extract::{ApiJson, ClientInfo},
        paths,
    },
};

/// Change the password. Other sessions are signed out; this one stays.
#[utoipa::path(
    post, path = paths::auth::PASSWORD_CHANGE, tag = "auth",
    request_body = ChangePasswordRequest,
    responses((status = 204), (status = 401), (status = 403), (status = 422), (status = 429))
)]
pub async fn change_password(
    State(auth): State<AuthService>,
    session: AuthSession,
    client: ClientInfo,
    ApiJson(body): ApiJson<ChangePasswordRequest>,
) -> AppResult<StatusCode> {
    let (current, new) = body.into_parts()?;
    auth.change_password(&session, &current, new, &client)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Request a password reset link. Always returns 202, whether or not the email exists.
#[utoipa::path(
    post, path = paths::auth::PASSWORD_FORGOT, tag = "auth", security(()),
    request_body = ForgotPasswordRequest,
    responses((status = 202), (status = 422), (status = 429))
)]
pub async fn forgot_password(
    State(auth): State<AuthService>,
    client: ClientInfo,
    ApiJson(body): ApiJson<ForgotPasswordRequest>,
) -> AppResult<StatusCode> {
    auth.forgot_password(body.into_email()?, &client).await?;
    Ok(StatusCode::ACCEPTED)
}

/// Set a new password using the token from a reset email. Signs out all sessions.
#[utoipa::path(
    post, path = paths::auth::PASSWORD_RESET, tag = "auth", security(()),
    request_body = SetPasswordRequest,
    responses((status = 204), (status = 400, description = "Invalid or expired token"),
              (status = 422), (status = 429))
)]
pub async fn reset_password(
    State(auth): State<AuthService>,
    client: ClientInfo,
    ApiJson(body): ApiJson<SetPasswordRequest>,
) -> AppResult<StatusCode> {
    let (token, password) = body.into_parts()?;
    auth.reset_password(&token, password, &client).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Activate an invited account by setting its first password.
#[utoipa::path(
    post, path = paths::auth::ACTIVATE, tag = "auth", security(()),
    request_body = SetPasswordRequest,
    responses((status = 204), (status = 400, description = "Invalid or expired token"),
              (status = 422), (status = 429))
)]
pub async fn activate(
    State(auth): State<AuthService>,
    client: ClientInfo,
    ApiJson(body): ApiJson<SetPasswordRequest>,
) -> AppResult<StatusCode> {
    let (token, password) = body.into_parts()?;
    auth.activate(&token, password, &client).await?;
    Ok(StatusCode::NO_CONTENT)
}
