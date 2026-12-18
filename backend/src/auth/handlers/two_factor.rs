//! Two-factor authentication for the logged-in user (browser or native app).

use axum::{Json, extract::State, http::StatusCode};

use crate::{
    auth::{
        dto::{
            ConfirmTwoFactorRequest, EnableTwoFactorRequest, RecoveryCodesResponse,
            TwoFactorSetupResponse,
        },
        service::AuthService,
        session::AuthSession,
    },
    error::AppResult,
    http::{
        extract::{ApiJson, ClientInfo},
        paths,
    },
};

/// Start setting up 2FA: returns a secret and an `otpauth://` URI for the
/// authenticator app. Calling it again replaces a setup that was not confirmed.
#[utoipa::path(
    post, path = paths::auth::TWO_FACTOR_SETUP, tag = "two-factor",
    responses(
        (status = 200, body = TwoFactorSetupResponse),
        (status = 401), (status = 403, description = "CSRF check failed"),
        (status = 409, description = "2FA is already on"),
    )
)]
pub async fn setup(
    State(auth): State<AuthService>,
    session: AuthSession,
) -> AppResult<Json<TwoFactorSetupResponse>> {
    Ok(Json(auth.start_two_factor_setup(&session).await?.into()))
}

/// Turn 2FA on with the password and the first code from the app. Returns the
/// recovery codes (shown only now). Other sessions of the user are signed out.
#[utoipa::path(
    post, path = paths::auth::TWO_FACTOR_ENABLE, tag = "two-factor",
    request_body = EnableTwoFactorRequest,
    responses(
        (status = 200, body = RecoveryCodesResponse),
        (status = 401), (status = 403),
        (status = 409, description = "No setup started, or 2FA already on"),
        (status = 422, description = "Wrong password or code"),
        (status = 429),
    )
)]
pub async fn enable(
    State(auth): State<AuthService>,
    session: AuthSession,
    client: ClientInfo,
    ApiJson(body): ApiJson<EnableTwoFactorRequest>,
) -> AppResult<Json<RecoveryCodesResponse>> {
    let (password, code) = body.into_parts()?;
    let recovery_codes = auth
        .enable_two_factor(&session, &password, &code, &client)
        .await?;
    Ok(Json(RecoveryCodesResponse { recovery_codes }))
}

/// Turn 2FA off with the password and a code or a recovery code.
#[utoipa::path(
    post, path = paths::auth::TWO_FACTOR_DISABLE, tag = "two-factor",
    request_body = ConfirmTwoFactorRequest,
    responses(
        (status = 204), (status = 401), (status = 403),
        (status = 409, description = "2FA is not on"),
        (status = 422, description = "Wrong password or code"),
        (status = 429),
    )
)]
pub async fn disable(
    State(auth): State<AuthService>,
    session: AuthSession,
    client: ClientInfo,
    ApiJson(body): ApiJson<ConfirmTwoFactorRequest>,
) -> AppResult<StatusCode> {
    let (password, factor) = body.into_parts()?;
    auth.disable_two_factor(&session, &password, factor, &client)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Replace all recovery codes (password plus a code or a recovery code).
/// The old codes stop working.
#[utoipa::path(
    post, path = paths::auth::RECOVERY_CODES, tag = "two-factor",
    request_body = ConfirmTwoFactorRequest,
    responses(
        (status = 200, body = RecoveryCodesResponse),
        (status = 401), (status = 403),
        (status = 409, description = "2FA is not on"),
        (status = 422, description = "Wrong password or code"),
        (status = 429),
    )
)]
pub async fn regenerate_recovery_codes(
    State(auth): State<AuthService>,
    session: AuthSession,
    client: ClientInfo,
    ApiJson(body): ApiJson<ConfirmTwoFactorRequest>,
) -> AppResult<Json<RecoveryCodesResponse>> {
    let (password, factor) = body.into_parts()?;
    let recovery_codes = auth
        .regenerate_recovery_codes(&session, &password, factor, &client)
        .await?;
    Ok(Json(RecoveryCodesResponse { recovery_codes }))
}
