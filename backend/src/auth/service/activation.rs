//! Account activation: an invited user sets their first password.

use super::{AuthService, hash_client_token};
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    auth::password::{self, Password},
    error::{AppError, AppResult},
    http::extract::ClientInfo,
    infra::rate_limit::policy,
    users::{self, model::TokenPurpose},
};

impl AuthService {
    /// Sets the first password of an invited user, activating the account.
    pub async fn activate(
        &self,
        activation_token: &str,
        new: Password,
        client: &ClientInfo,
    ) -> AppResult<()> {
        self.limit(
            "token:ip",
            &client.rate_limit_key(),
            policy::TOKEN_REDEEM_PER_IP,
        )
        .await?;
        let token_hash = hash_client_token(activation_token)?;
        let new_hash = password::hash(&new).await?;

        let mut transaction = self.db.begin().await?;
        let user_id = users::repository::consume_token(
            &mut *transaction,
            &token_hash,
            TokenPurpose::Activation,
        )
        .await?
        .ok_or(AppError::InvalidToken)?;
        users::repository::activate(&mut *transaction, user_id, &new_hash)
            .await?
            .ok_or(AppError::InvalidToken)?;
        let event = NewAuditEvent::new(
            AuditContext::anonymous(client),
            AuditAction::UserActivated,
            user_id,
        );
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;

        tracing::info!(%user_id, "account activated");
        Ok(())
    }
}
