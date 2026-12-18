//! Native-client login and refresh: tokens travel in JSON bodies instead of
//! cookies, and requests authenticate with `Authorization: Bearer <access_token>`.
//! No CSRF token is involved: a browser never attaches a bearer token on its own.
//! Logout, "log out everywhere" and `me` are shared with browsers.

use axum::{Json, extract::State};

use crate::{
    auth::{
        dto::{
            LoginRequest, RefreshTokenRequest, SecondStepRequest, TokenLoginResponse, TokenResponse,
        },
        model::ClientKind,
        service::{AuthService, LoginResult, RefreshProof},
    },
    error::AppResult,
    http::{
        extract::{ApiJson, ClientInfo},
        paths,
    },
};

/// Log in with email and password (native app). Returns tokens
/// (`status: authenticated`) or, with 2FA, a challenge (`status: two_factor_required`)
/// to finish at `/auth/token/two-factor`.
#[utoipa::path(
    post, path = paths::auth::TOKEN, tag = "auth", security(()),
    request_body = LoginRequest,
    responses(
        (status = 200, body = TokenLoginResponse),
        (status = 401, description = "Invalid credentials or account locked"),
        (status = 429, description = "Too many attempts"),
    )
)]
pub async fn token_login(
    State(auth): State<AuthService>,
    client: ClientInfo,
    ApiJson(body): ApiJson<LoginRequest>,
) -> AppResult<Json<TokenLoginResponse>> {
    let response = match auth
        .login(body.into_command(ClientKind::Native), &client)
        .await?
    {
        LoginResult::Authenticated(outcome) => TokenLoginResponse::Authenticated(outcome.into()),
        LoginResult::TwoFactorRequired(pending) => {
            TokenLoginResponse::TwoFactorRequired(pending.into())
        }
    };
    Ok(Json(response))
}

/// Second login step (native app): the challenge plus an authenticator code or a
/// recovery code. Returns tokens.
#[utoipa::path(
    post, path = paths::auth::TOKEN_TWO_FACTOR, tag = "auth", security(()),
    request_body = SecondStepRequest,
    responses(
        (status = 200, body = TokenResponse),
        (status = 401, description = "`invalid_two_factor_code` (retry) or `login_challenge_expired` (log in again)"),
        (status = 422, description = "Malformed code"),
        (status = 429, description = "Too many attempts"),
    )
)]
pub async fn token_two_factor(
    State(auth): State<AuthService>,
    client: ClientInfo,
    ApiJson(body): ApiJson<SecondStepRequest>,
) -> AppResult<Json<TokenResponse>> {
    let (challenge, factor) = body.into_parts()?;
    let outcome = auth
        .complete_login(&challenge, factor, ClientKind::Native, &client)
        .await?;
    Ok(Json(outcome.into()))
}

/// Exchange a refresh token for new tokens (native app). The old refresh token
/// stops working; using it again later signs the whole login out.
#[utoipa::path(
    post, path = paths::auth::TOKEN_REFRESH, tag = "auth", security(()),
    request_body = RefreshTokenRequest,
    responses(
        (status = 200, body = TokenResponse),
        (status = 401, description = "Unknown, expired or revoked refresh token"),
        (status = 409, description = "Already refreshed by a parallel request; retry with the newest tokens"),
        (status = 429, description = "Too many attempts"),
    )
)]
pub async fn token_refresh(
    State(auth): State<AuthService>,
    client: ClientInfo,
    ApiJson(body): ApiJson<RefreshTokenRequest>,
) -> AppResult<Json<TokenResponse>> {
    let outcome = auth
        .refresh(&body.refresh_token, RefreshProof::Native, &client)
        .await?;
    Ok(Json(outcome.into()))
}
