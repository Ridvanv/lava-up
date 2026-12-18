//! Resolves the caller's credentials into an `AuthSession` and enforces CSRF.
//!
//! Browsers send the session cookie; native apps send `Authorization: Bearer`.
//! CSRF only applies to cookies: a browser attaches cookies to cross-site
//! requests automatically, but never an `Authorization` header.

use std::sync::Arc;

use axum::{
    extract::{FromRef, FromRequestParts},
    http::request::Parts,
};

use super::{AuthSession, Checks, resolve};
use crate::{auth::service::AuthService, config::Config};

impl<S> FromRequestParts<S> for AuthSession
where
    AuthService: FromRef<S>,
    Arc<Config>: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = crate::error::AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        // Resolve once per request even if several extractors need the session.
        if let Some(session) = parts.extensions.get::<Self>() {
            return Ok(session.clone());
        }

        let auth = AuthService::from_ref(state);
        let config = Arc::<Config>::from_ref(state);
        let session = resolve(
            &parts.headers,
            &parts.method,
            &auth,
            &config,
            Checks {
                csrf: true,
                origin: false,
            },
        )
        .await?;
        parts.extensions.insert(session.clone());
        Ok(session)
    }
}
