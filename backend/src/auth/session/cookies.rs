//! Session, refresh and CSRF cookies.
//!
//! - Session cookie: short-lived access token. `HttpOnly`, `SameSite=Lax`, `Path=/`.
//! - Refresh cookie: long-lived. `HttpOnly`, `SameSite=Lax`, `Path=/`, so page
//!   requests carry it and the web server can refresh an expired session during
//!   server rendering. The refresh endpoint still requires the CSRF header.
//! - CSRF cookie: readable by the web app, which echoes it in the `X-CSRF-Token` header.
//! - With `Secure` on, names get the `__Host-` / `__Secure-` prefixes so browsers
//!   reject them over plain HTTP or when set by another subdomain.

use std::time::Duration;

use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};

use crate::{auth::service::SessionTokens, config::SessionConfig};

#[derive(Debug, Clone)]
pub struct SessionCookies {
    secure: bool,
    access_ttl: Duration,
    refresh_ttl: Duration,
}

#[derive(Clone, Copy)]
struct CookieSpec {
    name: &'static str,
    path: &'static str,
    http_only: bool,
    same_site: SameSite,
}

impl SessionCookies {
    pub fn new(config: &SessionConfig) -> Self {
        Self {
            secure: config.cookie_secure,
            access_ttl: config.access_ttl,
            refresh_ttl: config.refresh_ttl,
        }
    }

    pub fn session_name(&self) -> &'static str {
        self.session_spec().name
    }

    pub fn refresh_name(&self) -> &'static str {
        self.refresh_spec().name
    }

    pub fn set(&self, jar: CookieJar, tokens: SessionTokens) -> CookieJar {
        jar.add(Self::build(
            self.session_spec(),
            tokens.session_token,
            self.access_ttl,
            self.secure,
        ))
        .add(Self::build(
            self.refresh_spec(),
            tokens.refresh_token,
            self.refresh_ttl,
            self.secure,
        ))
        .add(Self::build(
            self.csrf_spec(),
            tokens.csrf_token,
            self.refresh_ttl,
            self.secure,
        ))
    }

    pub fn clear(&self, jar: CookieJar) -> CookieJar {
        [self.session_spec(), self.refresh_spec(), self.csrf_spec()]
            .into_iter()
            .fold(jar, |jar, spec| {
                jar.remove(Self::build(
                    spec,
                    String::new(),
                    Duration::ZERO,
                    self.secure,
                ))
            })
    }

    fn session_spec(&self) -> CookieSpec {
        CookieSpec {
            name: if self.secure {
                "__Host-lavaup_session"
            } else {
                "lavaup_session"
            },
            path: "/",
            http_only: true,
            same_site: SameSite::Lax,
        }
    }

    fn refresh_spec(&self) -> CookieSpec {
        CookieSpec {
            name: if self.secure {
                "__Host-lavaup_refresh"
            } else {
                "lavaup_refresh"
            },
            path: "/",
            http_only: true,
            same_site: SameSite::Lax,
        }
    }

    fn csrf_spec(&self) -> CookieSpec {
        CookieSpec {
            name: if self.secure {
                "__Host-lavaup_csrf"
            } else {
                "lavaup_csrf"
            },
            path: "/",
            http_only: false,
            same_site: SameSite::Lax,
        }
    }

    fn build(spec: CookieSpec, value: String, max_age: Duration, secure: bool) -> Cookie<'static> {
        let max_age_seconds = i64::try_from(max_age.as_secs()).unwrap_or(i64::MAX);
        Cookie::build((spec.name, value))
            .path(spec.path)
            .http_only(spec.http_only)
            .secure(secure)
            .same_site(spec.same_site)
            .max_age(time::Duration::seconds(max_age_seconds))
            .build()
    }
}
