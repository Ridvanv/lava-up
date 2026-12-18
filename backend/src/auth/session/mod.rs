//! The authenticated caller, session cookies, the session cache and permission guards.

mod cache;
mod cookies;
mod extractor;
mod guard;
mod resolve;

pub use cache::{SESSION_CACHE_TTL, SessionCache};
pub use cookies::SessionCookies;
pub use guard::{Authorized, RequiredPermission, require};
pub use resolve::{Checks, resolve};

use uuid::Uuid;

use crate::{
    auth::{model::ClientKind, permission::Permission},
    infra::token,
    users::model::Role,
};

/// Header the client sends on state-changing requests (value of the CSRF cookie).
pub const CSRF_HEADER: &str = "x-csrf-token";

/// The user behind the current request. Extract it in a handler to require login.
#[derive(Debug, Clone)]
pub struct AuthSession {
    pub session_id: Uuid,
    /// All sessions created from one login share a family (see refresh rotation).
    pub family_id: Uuid,
    /// Browser (cookie) or native app (bearer token).
    pub client: ClientKind,
    pub user: SessionUser,
    csrf_token_hash: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct SessionUser {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
    pub role: Role,
}

impl AuthSession {
    pub(crate) fn new(
        session_id: Uuid,
        family_id: Uuid,
        client: ClientKind,
        user: SessionUser,
        csrf_token_hash: Vec<u8>,
    ) -> Self {
        Self {
            session_id,
            family_id,
            client,
            user,
            csrf_token_hash,
        }
    }

    pub fn has_permission(&self, permission: Permission) -> bool {
        permission.is_granted_to(self.user.role)
    }

    fn csrf_matches(&self, provided: Option<&str>) -> bool {
        csrf_matches(&self.csrf_token_hash, provided)
    }
}

/// Synchronizer-token check: `provided` must hash to the session's CSRF hash.
/// Comparing SHA-256 digests means timing reveals nothing about the token.
pub(crate) fn csrf_matches(expected_hash: &[u8], provided: Option<&str>) -> bool {
    provided.is_some_and(|value| {
        value.len() <= token::MAX_TOKEN_LEN && token::hash(value) == expected_hash
    })
}
