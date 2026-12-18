//! Refresh-token rotation: exchange a refresh token for a brand-new session.
//!
//! Each refresh token works once. Using it again means someone kept a copy:
//! - within a few seconds of the rotation it is most likely two tabs (or two
//!   requests of the app) refreshing at the same time, so the caller gets `409`
//!   and retries with the newest tokens;
//! - later than that it is treated as theft and the whole login is revoked.
//!
//! A refresh token only works on the transport it was issued for: browser
//! refresh tokens come from the cookie and need the CSRF header, native ones
//! come in the request body.

use super::{AuthService, Family, LoginOutcome};
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    auth::{model::ClientKind, repository, session::csrf_matches},
    error::{AppError, AppResult},
    http::extract::ClientInfo,
    infra::{rate_limit::policy, token},
    users,
};

/// How the caller proves the refresh request is theirs, besides the token itself.
pub enum RefreshProof<'a> {
    /// Browser: the token came from a cookie, so the CSRF header must match.
    Web { csrf_header: Option<&'a str> },
    /// Native app: the token came in the body; nothing is sent automatically.
    Native,
}

impl RefreshProof<'_> {
    fn client_kind(&self) -> ClientKind {
        match self {
            Self::Web { .. } => ClientKind::Web,
            Self::Native => ClientKind::Native,
        }
    }
}

impl AuthService {
    pub async fn refresh(
        &self,
        refresh_token: &str,
        proof: RefreshProof<'_>,
        client: &ClientInfo,
    ) -> AppResult<LoginOutcome> {
        self.limit(
            "refresh:ip",
            &client.rate_limit_key(),
            policy::REFRESH_PER_IP,
        )
        .await?;
        if refresh_token.is_empty() || refresh_token.len() > token::MAX_TOKEN_LEN {
            return Err(AppError::Unauthenticated);
        }

        let mut transaction = self.db.begin().await?;
        let candidate =
            repository::find_refresh_candidate(&mut *transaction, &token::hash(refresh_token))
                .await?
                .ok_or(AppError::Unauthenticated)?;

        if candidate.client != proof.client_kind() {
            tracing::warn!(user_id = %candidate.user_id, session = ?candidate.client,
                "refresh token used on the wrong transport");
            return Err(AppError::Unauthenticated);
        }
        if let RefreshProof::Web { csrf_header } = proof
            && !csrf_matches(&candidate.csrf_token_hash, csrf_header)
        {
            tracing::warn!(user_id = %candidate.user_id, "CSRF check failed on refresh");
            return Err(AppError::CsrfFailed);
        }

        if candidate.replaced {
            if candidate.replaced_recently {
                return Err(AppError::conflict(
                    "This session was just refreshed. Retry with the latest tokens.",
                ));
            }
            let revoked = repository::revoke_family(&mut *transaction, candidate.family_id).await?;
            let event = NewAuditEvent::new(
                AuditContext::anonymous(client),
                AuditAction::RefreshTokenReused,
                candidate.user_id,
            )
            .with_details(serde_json::json!({ "revoked": revoked.len() }));
            audit::repository::record(&mut *transaction, &event).await?;
            transaction.commit().await?;
            self.session_cache.invalidate(&revoked).await;
            tracing::warn!(user_id = %candidate.user_id, revoked = revoked.len(),
                "refresh token reused after rotation; login revoked");
            return Err(AppError::Unauthenticated);
        }
        if !candidate.usable {
            return Err(AppError::Unauthenticated);
        }

        let family = Family::Existing {
            id: candidate.family_id,
            expires_at: candidate.family_expires_at,
        };
        let started = self
            .start_session(
                &mut transaction,
                candidate.user_id,
                family,
                candidate.client,
                client,
            )
            .await?;
        let replaced_hash =
            repository::mark_replaced(&mut *transaction, candidate.session_id, started.id).await?;
        let user = users::repository::find_by_id(&mut *transaction, candidate.user_id)
            .await?
            .ok_or(AppError::Unauthenticated)?;
        transaction.commit().await?;
        self.session_cache.invalidate(&[replaced_hash]).await;

        tracing::debug!(user_id = %user.id, client = ?candidate.client, "session refreshed");
        Ok(started.into_outcome(user))
    }
}
