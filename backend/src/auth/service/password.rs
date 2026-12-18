//! Password change and password reset.

use serde_json::json;

use super::{AuthService, hash_client_token};
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    auth::{password, password::Password, repository, session::AuthSession},
    error::{AppError, AppResult},
    http::extract::ClientInfo,
    infra::{mailer::templates, rate_limit::policy},
    users::{
        self,
        model::{TokenPurpose, UserStatus},
        service::{PASSWORD_RESET_TOKEN_TTL, issue_token},
        values::{Email, mailbox},
    },
};

impl AuthService {
    /// Changes the password and signs out every other session.
    pub async fn change_password(
        &self,
        session: &AuthSession,
        current: &str,
        new: Password,
        client: &ClientInfo,
    ) -> AppResult<()> {
        let user_id = session.user.id;
        self.limit(
            "password-change:user",
            &user_id.to_string(),
            policy::PASSWORD_CHANGE_PER_USER,
        )
        .await?;

        let stored = users::repository::find_password_hash(&self.db, user_id).await?;
        if !password::verify(current, stored.as_deref()).await? {
            return Err(AppError::field("current_password", "is incorrect"));
        }
        let new_hash = password::hash(&new).await?;

        let mut transaction = self.db.begin().await?;
        let email = users::repository::set_password(&mut *transaction, user_id, &new_hash)
            .await?
            .ok_or(AppError::Unauthenticated)?;
        let revoked =
            repository::revoke_all_sessions(&mut *transaction, user_id, Some(session.family_id))
                .await?;
        let event = NewAuditEvent::new(
            AuditContext::user(user_id, client),
            AuditAction::PasswordChanged,
            user_id,
        )
        .with_details(json!({ "revoked_sessions": revoked.len() }));
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;
        self.session_cache.invalidate(&revoked).await;

        self.mailer
            .send(templates::password_changed(mailbox(&email, None)?)?);
        tracing::info!(%user_id, revoked = revoked.len(), "password changed");
        Ok(())
    }

    /// Always succeeds from the caller's point of view, so it can't be used to
    /// discover which emails have accounts. A link is only sent to active users.
    pub async fn forgot_password(&self, email: Email, client: &ClientInfo) -> AppResult<()> {
        self.limit(
            "forgot:ip",
            &client.rate_limit_key(),
            policy::FORGOT_PASSWORD_PER_IP,
        )
        .await?;
        // Per-address limit stops mailbox flooding; exceeding it is silent on purpose.
        if self
            .limit(
                "forgot:email",
                email.as_str(),
                policy::FORGOT_PASSWORD_PER_EMAIL,
            )
            .await
            .is_err()
        {
            return Ok(());
        }

        let Some(user) = users::repository::find_by_email(&self.db, email.as_str()).await? else {
            return Ok(());
        };
        if user.status != UserStatus::Active {
            return Ok(());
        }

        let mut connection = self.db.acquire().await?;
        let reset_token = issue_token(
            &mut connection,
            user.id,
            TokenPurpose::PasswordReset,
            PASSWORD_RESET_TOKEN_TTL,
        )
        .await?;
        let link = self.users.link("reset-password", &reset_token);
        let to = mailbox(&user.email, Some(&user.display_name))?;
        let minutes = PASSWORD_RESET_TOKEN_TTL.as_secs() / 60;
        self.mailer
            .send(templates::password_reset(to, &link, minutes)?);
        tracing::info!(user_id = %user.id, "password reset requested");
        Ok(())
    }

    /// Sets a new password from a reset link and signs out every session.
    pub async fn reset_password(
        &self,
        reset_token: &str,
        new: Password,
        client: &ClientInfo,
    ) -> AppResult<()> {
        self.limit(
            "token:ip",
            &client.rate_limit_key(),
            policy::TOKEN_REDEEM_PER_IP,
        )
        .await?;
        let token_hash = hash_client_token(reset_token)?;
        let new_hash = password::hash(&new).await?;

        // The token is consumed inside the transaction, so a failure leaves it usable.
        let mut transaction = self.db.begin().await?;
        let user_id = users::repository::consume_token(
            &mut *transaction,
            &token_hash,
            TokenPurpose::PasswordReset,
        )
        .await?
        .ok_or(AppError::InvalidToken)?;
        let email = users::repository::set_password(&mut *transaction, user_id, &new_hash)
            .await?
            .ok_or(AppError::InvalidToken)?;
        let revoked = repository::revoke_all_sessions(&mut *transaction, user_id, None).await?;
        let event = NewAuditEvent::new(
            AuditContext::anonymous(client),
            AuditAction::PasswordReset,
            user_id,
        )
        .with_details(json!({ "revoked_sessions": revoked.len() }));
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;
        self.session_cache.invalidate(&revoked).await;

        self.mailer
            .send(templates::password_changed(mailbox(&email, None)?)?);
        tracing::info!(%user_id, revoked = revoked.len(), "password reset completed");
        Ok(())
    }
}
