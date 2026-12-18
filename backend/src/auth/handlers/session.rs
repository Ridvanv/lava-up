//! Browser login (two steps when 2FA is on), refresh, logout and the current user.
//! Logout and `me` also work for native clients (bearer token).

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use axum_extra::extract::cookie::CookieJar;

use crate::{
    auth::{
        dto::{LoginRequest, LoginResponse, MeResponse, SecondStepRequest, SessionResponse},
        model::ClientKind,
        permission::permissions_for,
        service::{AuthService, LoginOutcome, LoginResult, RefreshProof},
        session::{AuthSession, CSRF_HEADER},
    },
    error::{AppError, AppResult},
    http::{
        extract::{ApiJson, ClientInfo},
        paths,
    },
    users::UserService,
};

/// Log in with email and password (browser). Without 2FA this sets the session,
/// refresh and CSRF cookies (`status: authenticated`). With 2FA it returns a
/// challenge instead (`status: two_factor_required`); finish at `/auth/login/two-factor`.
#[utoipa::path(
    post, path = paths::auth::LOGIN, tag = "auth", security(()),
    request_body = LoginRequest,
    responses(
        (status = 200, body = LoginResponse),
        (status = 401, description = "Invalid credentials or account locked"),
        (status = 429, description = "Too many attempts"),
    )
)]
pub async fn login(
    State(auth): State<AuthService>,
    client: ClientInfo,
    jar: CookieJar,
    ApiJson(body): ApiJson<LoginRequest>,
) -> AppResult<(CookieJar, Json<LoginResponse>)> {
    match auth
        .login(body.into_command(ClientKind::Web), &client)
        .await?
    {
        LoginResult::Authenticated(outcome) => {
            let (jar, Json(session)) = issue_session(&auth, jar, outcome);
            Ok((jar, Json(LoginResponse::Authenticated(session))))
        }
        LoginResult::TwoFactorRequired(pending) => {
            Ok((jar, Json(LoginResponse::TwoFactorRequired(pending.into()))))
        }
    }
}

/// Second login step (browser): the challenge plus an authenticator code or a
/// recovery code. Sets the session cookies.
#[utoipa::path(
    post, path = paths::auth::LOGIN_TWO_FACTOR, tag = "auth", security(()),
    request_body = SecondStepRequest,
    responses(
        (status = 200, body = SessionResponse),
        (status = 401, description = "`invalid_two_factor_code` (retry) or `login_challenge_expired` (log in again)"),
        (status = 422, description = "Malformed code"),
        (status = 429, description = "Too many attempts"),
    )
)]
pub async fn login_two_factor(
    State(auth): State<AuthService>,
    client: ClientInfo,
    jar: CookieJar,
    ApiJson(body): ApiJson<SecondStepRequest>,
) -> AppResult<(CookieJar, Json<SessionResponse>)> {
    let (challenge, factor) = body.into_parts()?;
    let outcome = auth
        .complete_login(&challenge, factor, ClientKind::Web, &client)
        .await?;
    Ok(issue_session(&auth, jar, outcome))
}

/// Exchange the refresh cookie for a new session (call when the access session
/// expires). The old refresh token stops working. Requires the `X-CSRF-Token` header.
/// Native clients use `/auth/token/refresh` instead.
#[utoipa::path(
    post, path = paths::auth::REFRESH, tag = "auth", security(()),
    responses(
        (status = 200, body = SessionResponse),
        (status = 401, description = "Missing, expired or revoked refresh token"),
        (status = 403, description = "CSRF check failed"),
        (status = 409, description = "Already refreshed by a parallel request; retry"),
    )
)]
pub async fn refresh(
    State(auth): State<AuthService>,
    client: ClientInfo,
    headers: HeaderMap,
    jar: CookieJar,
) -> AppResult<(CookieJar, Json<SessionResponse>)> {
    let refresh_token = jar
        .get(auth.cookies().refresh_name())
        .map(|cookie| cookie.value().to_owned())
        .ok_or(AppError::Unauthenticated)?;
    let csrf_header = headers
        .get(CSRF_HEADER)
        .and_then(|value| value.to_str().ok());
    let outcome = auth
        .refresh(&refresh_token, RefreshProof::Web { csrf_header }, &client)
        .await?;
    Ok(issue_session(&auth, jar, outcome))
}

/// End this login: the session and its refresh token stop working.
#[utoipa::path(
    post, path = paths::auth::LOGOUT, tag = "auth",
    responses((status = 204), (status = 401), (status = 403, description = "CSRF check failed"))
)]
pub async fn logout(
    State(auth): State<AuthService>,
    session: AuthSession,
    jar: CookieJar,
) -> AppResult<(CookieJar, StatusCode)> {
    auth.logout(&session).await?;
    Ok((auth.cookies().clear(jar), StatusCode::NO_CONTENT))
}

/// End every login of the current user, on all devices.
#[utoipa::path(
    post, path = paths::auth::LOGOUT_ALL, tag = "auth",
    responses((status = 204), (status = 401), (status = 403))
)]
pub async fn logout_all(
    State(auth): State<AuthService>,
    session: AuthSession,
    client: ClientInfo,
    jar: CookieJar,
) -> AppResult<(CookieJar, StatusCode)> {
    auth.logout_everywhere(&session, &client).await?;
    Ok((auth.cookies().clear(jar), StatusCode::NO_CONTENT))
}

/// The logged-in user, their permissions and whether 2FA is on.
#[utoipa::path(
    get, path = paths::auth::ME, tag = "auth",
    responses((status = 200, body = MeResponse), (status = 401))
)]
pub async fn me(
    State(users): State<UserService>,
    State(auth): State<AuthService>,
    State(access): State<crate::access::AccessService>,
    session: AuthSession,
) -> AppResult<Json<MeResponse>> {
    let user = users
        .find(session.user.id)
        .await?
        .ok_or(AppError::Unauthenticated)?;
    let permissions = permissions_for(user.role);
    let two_factor_enabled = auth.two_factor_enabled(user.id).await?;
    let access = access.access(&session).await?;
    Ok(Json(MeResponse {
        user: user.into(),
        permissions,
        two_factor_enabled,
        workspaces: access.workspaces,
    }))
}

/// Sets the session cookies and builds the response body.
fn issue_session(
    auth: &AuthService,
    jar: CookieJar,
    outcome: LoginOutcome,
) -> (CookieJar, Json<SessionResponse>) {
    let body = SessionResponse {
        user: outcome.user.into(),
        csrf_token: outcome.tokens.csrf_token.clone(),
    };
    (auth.cookies().set(jar, outcome.tokens), Json(body))
}
