//! Shared credential resolution for Axum handlers and Connect RPC calls.
//!
//! Both surfaces accept exactly one transport: the session cookie for the
//! browser, or `Authorization: Bearer` for native clients. CSRF applies only
//! to unsafe cookie requests; the Origin check protects cookie-authenticated
//! RPC calls from cross-site streams.

use axum::http::{HeaderMap, Method, header};
use axum_extra::extract::cookie::CookieJar;

use super::{AuthSession, CSRF_HEADER};
use crate::{
    auth::{model::ClientKind, service::AuthService},
    config::Config,
    error::AppError,
};

/// Which checks a caller needs in addition to a valid session.
#[derive(Debug, Clone, Copy, Default)]
pub struct Checks {
    /// Require the CSRF header for unsafe cookie requests.
    pub csrf: bool,
    /// Require the cookie caller's `Origin` to match `APP_PUBLIC_URL`.
    pub origin: bool,
}

/// Resolves credentials from HTTP headers. The same function serves REST
/// extractors and RPC handlers, so neither can drift from the other.
pub async fn resolve(
    headers: &HeaderMap,
    method: &Method,
    auth: &AuthService,
    config: &Config,
    checks: Checks,
) -> Result<AuthSession, AppError> {
    let (token, transport) = credentials(headers, auth)?;
    if checks.origin && transport == ClientKind::Web && !origin_matches(headers, &config.public_url)
    {
        return Err(AppError::Forbidden);
    }
    let session = auth
        .authenticate(&token, transport)
        .await?
        .ok_or(AppError::Unauthenticated)?;
    if checks.csrf && transport == ClientKind::Web && !method.is_safe() {
        let provided = headers
            .get(CSRF_HEADER)
            .and_then(|value| value.to_str().ok());
        if !session.csrf_matches(provided) {
            tracing::warn!(user_id = %session.user.id, "CSRF check failed");
            return Err(AppError::CsrfFailed);
        }
    }
    Ok(session)
}

/// The access token and its transport. Exactly one of cookie and bearer is
/// allowed, so a token cannot be replayed over the other transport.
fn credentials(headers: &HeaderMap, auth: &AuthService) -> Result<(String, ClientKind), AppError> {
    let cookie = CookieJar::from_headers(headers)
        .get(auth.cookies().session_name())
        .map(|cookie| cookie.value().to_owned());
    let bearer = headers.get(header::AUTHORIZATION).map(|value| {
        value
            .to_str()
            .ok()
            .and_then(|text| {
                text.strip_prefix("Bearer ")
                    .or_else(|| text.strip_prefix("bearer "))
            })
            .map(|token| token.trim().to_owned())
    });

    match (cookie, bearer) {
        (Some(_), Some(_)) => Err(AppError::BadRequest(
            "Send either the session cookie or a bearer token, not both.".into(),
        )),
        (None, Some(Some(token))) if !token.is_empty() => Ok((token, ClientKind::Native)),
        (Some(token), None) => Ok((token, ClientKind::Web)),
        (None, Some(_) | None) => Err(AppError::Unauthenticated),
    }
}

/// Browser-origin comparison. Both values are scheme + host + optional port;
/// paths and query strings are ignored.
fn origin_matches(headers: &HeaderMap, public_url: &str) -> bool {
    let Some(sent) = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    canonical_origin(sent).eq_ignore_ascii_case(canonical_origin(public_url))
}

/// Leaves the scheme, host and port; drops any path, query or fragment.
fn canonical_origin(value: &str) -> &str {
    let authority_start = value.find("://").map_or(0, |index| index + 3);
    let authority = &value[authority_start..];
    let end = authority
        .find(['/', '?', '#'])
        .map_or(value.len(), |index| authority_start + index);
    &value[..end]
}

#[cfg(test)]
mod tests {
    use super::canonical_origin;

    #[test]
    fn origins_ignore_paths_but_keep_the_scheme() {
        assert_eq!(
            canonical_origin("https://app.test/settings?x=1"),
            "https://app.test"
        );
        assert_eq!(
            canonical_origin("http://localhost:3000"),
            "http://localhost:3000"
        );
        assert_ne!(
            canonical_origin("http://app.test"),
            canonical_origin("https://app.test")
        );
    }
}
