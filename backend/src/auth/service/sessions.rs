//! Resolving an access token to a session, and logging out.

use serde_json::json;

use super::AuthService;
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    auth::{
        model::ClientKind,
        repository,
        session::{AuthSession, SessionUser},
    },
    error::AppResult,
    http::extract::ClientInfo,
    infra::token,
};

impl AuthService {
    /// Resolves an access token presented over `transport`. `None` if it is
    /// unknown, revoked or expired, if the user is no longer active, or if the
    /// token belongs to the other transport (a native token sent as a cookie, or
    /// a browser session sent as a bearer token). Lookups are cached briefly.
    pub async fn authenticate(
        &self,
        session_token: &str,
        transport: ClientKind,
    ) -> AppResult<Option<AuthSession>> {
        if session_token.len() > token::MAX_TOKEN_LEN {
            return Ok(None);
        }
        let token_hash = token::hash(session_token);
        let found = self
            .session_cache
            .find_or_load(&token_hash, || {
                repository::find_active_session(&self.db, &token_hash)
            })
            .await?;
        let Some(row) = found else {
            return Ok(None);
        };
        if row.client != transport {
            tracing::warn!(user_id = %row.user_id, session = ?row.client, ?transport,
                "session token used on the wrong transport");
            return Ok(None);
        }

        let user = SessionUser {
            id: row.user_id,
            email: row.email,
            display_name: row.display_name,
            role: row.role,
        };
        Ok(Some(AuthSession::new(
            row.session_id,
            row.family_id,
            row.client,
            user,
            row.csrf_token_hash,
        )))
    }

    /// Ends this login: the access session and its refresh token stop working.
    pub async fn logout(&self, session: &AuthSession) -> AppResult<()> {
        let revoked = repository::revoke_family(&self.db, session.family_id).await?;
        self.session_cache.invalidate(&revoked).await;
        tracing::info!(user_id = %session.user.id, "logged out");
        Ok(())
    }

    /// Ends every login of the user, on all devices.
    pub async fn logout_everywhere(
        &self,
        session: &AuthSession,
        client: &ClientInfo,
    ) -> AppResult<()> {
        let user_id = session.user.id;
        let mut transaction = self.db.begin().await?;
        let revoked = repository::revoke_all_sessions(&mut *transaction, user_id, None).await?;
        let push_invalidated =
            crate::push::repository::invalidate_all_for_user(&mut *transaction, user_id).await?;
        let event = NewAuditEvent::new(
            AuditContext::user(user_id, client),
            AuditAction::SessionsRevoked,
            user_id,
        )
        .with_details(json!({ "revoked": revoked.len(), "reason": "logout_everywhere", "push_devices_invalidated": push_invalidated }));
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;

        self.session_cache.invalidate(&revoked).await;
        tracing::info!(%user_id, revoked = revoked.len(), "logged out everywhere");
        Ok(())
    }
}
