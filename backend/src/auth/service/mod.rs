//! Authentication use cases.

mod accounts;
mod activation;
mod dev_admin;
mod factor;
mod login;
mod password;
mod refresh;
mod roles;
mod second_step;
mod sessions;
mod two_factor;

use std::sync::Arc;

use sqlx::{PgConnection, PgPool};
use time::OffsetDateTime;
use uuid::Uuid;

pub use factor::SecondFactor;
pub use login::{LoginCommand, LoginResult, PendingLogin};
pub use refresh::RefreshProof;

use super::{
    model::ClientKind,
    repository::{self, NewSession},
    session::{SessionCache, SessionCookies},
    two_factor::SecretCipher,
};
use crate::{
    config::SessionConfig,
    db,
    error::{AppError, AppResult},
    http::extract::ClientInfo,
    infra::{
        mailer::Mailer,
        rate_limit::{self, RateLimit, RateLimiter},
        token,
    },
    users::{UserService, model::User},
};

#[derive(Clone)]
pub struct AuthService {
    db: PgPool,
    mailer: Arc<dyn Mailer>,
    limiter: Arc<dyn RateLimiter>,
    users: UserService,
    session_cache: SessionCache,
    session_config: SessionConfig,
    cookies: SessionCookies,
    cipher: SecretCipher,
}

/// Plaintext tokens for a new session. Sent to the client (cookies or JSON body),
/// never stored.
pub struct SessionTokens {
    pub session_token: String,
    pub refresh_token: String,
    pub csrf_token: String,
}

/// A completed login or refresh: the user, the new tokens and when they expire.
pub struct LoginOutcome {
    pub user: User,
    pub tokens: SessionTokens,
    pub access_expires_at: OffsetDateTime,
    pub refresh_expires_at: OffsetDateTime,
}

/// Which login a new session belongs to.
enum Family {
    /// A fresh login: new family, new maximum-lifetime deadline.
    New,
    /// A refresh: same family and same deadline as the session being replaced.
    Existing {
        id: Uuid,
        expires_at: OffsetDateTime,
    },
}

/// The session row that was created and the tokens to hand to the client.
struct StartedSession {
    id: Uuid,
    tokens: SessionTokens,
    access_expires_at: OffsetDateTime,
    refresh_expires_at: OffsetDateTime,
}

impl StartedSession {
    fn into_outcome(self, user: User) -> LoginOutcome {
        LoginOutcome {
            user,
            tokens: self.tokens,
            access_expires_at: self.access_expires_at,
            refresh_expires_at: self.refresh_expires_at,
        }
    }
}

impl AuthService {
    pub fn new(
        db: PgPool,
        mailer: Arc<dyn Mailer>,
        limiter: Arc<dyn RateLimiter>,
        users: UserService,
        session_cache: SessionCache,
        session_config: SessionConfig,
        cipher: SecretCipher,
    ) -> Self {
        let cookies = SessionCookies::new(&session_config);
        Self {
            db,
            mailer,
            limiter,
            users,
            session_cache,
            session_config,
            cookies,
            cipher,
        }
    }

    pub fn cookies(&self) -> &SessionCookies {
        &self.cookies
    }

    async fn limit(&self, scope: &'static str, key: &str, limit: RateLimit) -> AppResult<()> {
        rate_limit::enforce(&*self.limiter, scope, key, limit).await
    }

    async fn start_session(
        &self,
        connection: &mut PgConnection,
        user_id: Uuid,
        family: Family,
        client_kind: ClientKind,
        client: &ClientInfo,
    ) -> AppResult<StartedSession> {
        let session = token::generate()?;
        let refresh = token::generate()?;
        let csrf = token::generate()?;
        let (family_id, family_expires_at) = match family {
            Family::New => (Uuid::now_v7(), None),
            Family::Existing { id, expires_at } => (id, Some(expires_at)),
        };
        let created = repository::create_session(
            connection,
            NewSession {
                family_id,
                user_id,
                client: client_kind,
                token_hash: &session.hash,
                csrf_token_hash: &csrf.hash,
                refresh_token_hash: &refresh.hash,
                ip: client.ip,
                user_agent: client.user_agent.as_deref(),
                access_ttl: db::interval(self.session_config.access_ttl),
                refresh_ttl: db::interval(self.session_config.refresh_ttl),
                family_expires_at,
                max_lifetime: db::interval(self.session_config.max_lifetime),
            },
        )
        .await?;
        Ok(StartedSession {
            id: created.id,
            access_expires_at: created.expires_at,
            refresh_expires_at: created.refresh_expires_at,
            tokens: SessionTokens {
                session_token: session.token,
                refresh_token: refresh.token,
                csrf_token: csrf.token,
            },
        })
    }
}

/// Hashes a token from an emailed link, rejecting values no real token can have.
fn hash_client_token(value: &str) -> AppResult<Vec<u8>> {
    if value.is_empty() || value.len() > token::MAX_TOKEN_LEN {
        return Err(AppError::InvalidToken);
    }
    Ok(token::hash(value))
}
