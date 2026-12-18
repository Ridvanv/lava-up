//! Managing two-factor authentication: setup, turning it on and off, new
//! recovery codes, and the admin reset for lost devices.
//!
//! Every change by the user needs their password plus a valid code, so a stolen
//! session alone can neither lock the owner out nor remove the protection.

use serde_json::json;
use uuid::Uuid;

use super::{AuthService, SecondFactor, factor::FactorCheck};
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    auth::{
        repository::{self, two_factor},
        session::AuthSession,
        two_factor::{Enrollment, TotpSecret, enrollment, generate_recovery_codes, verify_code},
    },
    error::{AppError, AppResult},
    http::extract::ClientInfo,
    infra::{
        mailer::templates::{self, TwoFactorChange},
        rate_limit::policy,
    },
    users::{self, values::mailbox},
};

const ALREADY_ON: &str = "Two-factor authentication is already on.";
const NOT_ON: &str = "Two-factor authentication is not on.";

impl AuthService {
    pub async fn two_factor_enabled(&self, user_id: Uuid) -> AppResult<bool> {
        Ok(two_factor::is_enabled(&self.db, user_id).await?)
    }

    /// Issues a new secret for the authenticator app. Has no effect on login until
    /// confirmed with [`AuthService::enable_two_factor`]; calling it again replaces it.
    pub async fn start_two_factor_setup(&self, session: &AuthSession) -> AppResult<Enrollment> {
        let user = &session.user;
        let secret = TotpSecret::generate()?;
        let ciphertext = self.cipher.encrypt(&secret, user.id)?;
        if !two_factor::upsert_pending(&self.db, user.id, &ciphertext).await? {
            return Err(AppError::conflict(ALREADY_ON));
        }
        Ok(enrollment(&secret, &user.email)?)
    }

    /// Confirms setup with a first code and turns 2FA on. Returns the recovery
    /// codes (shown once). Every other session of the user is signed out, since
    /// those logins did not pass the second factor.
    pub async fn enable_two_factor(
        &self,
        session: &AuthSession,
        password: &str,
        code: &str,
        client: &ClientInfo,
    ) -> AppResult<Vec<String>> {
        let user_id = session.user.id;
        self.limit_two_factor_changes(user_id).await?;
        self.confirm_password(user_id, password).await?;

        let mut transaction = self.db.begin().await?;
        let row = two_factor::find_for_update(&mut *transaction, user_id)
            .await?
            .ok_or(AppError::conflict("Start the two-factor setup first."))?;
        if row.enabled {
            return Err(AppError::conflict(ALREADY_ON));
        }
        let secret = self.cipher.decrypt(&row.secret_ciphertext, user_id)?;
        let now = time::OffsetDateTime::now_utc().unix_timestamp();
        let step = verify_code(&secret, code, now, None)?
            .ok_or_else(|| AppError::field("code", "is incorrect"))?;
        two_factor::enable(&mut *transaction, user_id, step).await?;
        let codes = generate_recovery_codes()?;
        let hashes: Vec<Vec<u8>> = codes.iter().map(|code| code.hash.clone()).collect();
        two_factor::replace_recovery_codes(&mut transaction, user_id, &hashes).await?;
        let revoked =
            repository::revoke_all_sessions(&mut *transaction, user_id, Some(session.family_id))
                .await?;
        let event = NewAuditEvent::new(
            AuditContext::user(user_id, client),
            AuditAction::TwoFactorEnabled,
            user_id,
        )
        .with_details(json!({ "revoked_sessions": revoked.len() }));
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;
        self.session_cache.invalidate(&revoked).await;

        self.notify(&session.user.email, TwoFactorChange::Enabled)?;
        tracing::info!(%user_id, revoked = revoked.len(), "two-factor authentication enabled");
        Ok(codes.into_iter().map(|code| code.code).collect())
    }

    /// Turns 2FA off. Needs the password and a code or a recovery code.
    pub async fn disable_two_factor(
        &self,
        session: &AuthSession,
        password: &str,
        factor: SecondFactor,
        client: &ClientInfo,
    ) -> AppResult<()> {
        let user_id = session.user.id;
        self.limit_two_factor_changes(user_id).await?;
        self.confirm_password(user_id, password).await?;

        let context = AuditContext::user(user_id, client);
        let mut transaction = self.db.begin().await?;
        self.require_factor(&mut transaction, user_id, &factor, context)
            .await?;
        two_factor::remove(&mut transaction, user_id).await?;
        let event = NewAuditEvent::new(context, AuditAction::TwoFactorDisabled, user_id);
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;

        self.notify(&session.user.email, TwoFactorChange::Disabled)?;
        tracing::info!(%user_id, "two-factor authentication disabled");
        Ok(())
    }

    /// Replaces all recovery codes (the old ones stop working). Returns the new ones.
    pub async fn regenerate_recovery_codes(
        &self,
        session: &AuthSession,
        password: &str,
        factor: SecondFactor,
        client: &ClientInfo,
    ) -> AppResult<Vec<String>> {
        let user_id = session.user.id;
        self.limit_two_factor_changes(user_id).await?;
        self.confirm_password(user_id, password).await?;

        let context = AuditContext::user(user_id, client);
        let mut transaction = self.db.begin().await?;
        self.require_factor(&mut transaction, user_id, &factor, context)
            .await?;
        let codes = generate_recovery_codes()?;
        let hashes: Vec<Vec<u8>> = codes.iter().map(|code| code.hash.clone()).collect();
        two_factor::replace_recovery_codes(&mut transaction, user_id, &hashes).await?;
        let event = NewAuditEvent::new(context, AuditAction::RecoveryCodesRegenerated, user_id);
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;

        tracing::info!(%user_id, "recovery codes regenerated");
        Ok(codes.into_iter().map(|code| code.code).collect())
    }

    /// Admin action for a lost authenticator: removes the user's 2FA (password-only login).
    pub async fn reset_two_factor(&self, context: AuditContext, user_id: Uuid) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let user = users::repository::find_by_id(&mut *transaction, user_id)
            .await?
            .ok_or(AppError::NotFound)?;
        if !two_factor::remove(&mut transaction, user_id).await? {
            return Err(AppError::conflict(NOT_ON));
        }
        let event = NewAuditEvent::new(context, AuditAction::TwoFactorReset, user_id);
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;

        self.notify(&user.email, TwoFactorChange::ResetByAdmin)?;
        tracing::info!(%user_id, actor_id = ?context.actor_id, "two-factor authentication reset");
        Ok(())
    }

    /// Fails with `409` if 2FA is off and `422` (on the factor's field) if the
    /// factor is wrong; on success the factor is used up.
    async fn require_factor(
        &self,
        connection: &mut sqlx::PgConnection,
        user_id: Uuid,
        factor: &SecondFactor,
        context: AuditContext,
    ) -> AppResult<()> {
        match self
            .check_second_factor(connection, user_id, factor, context)
            .await?
        {
            FactorCheck::Accepted => Ok(()),
            FactorCheck::NotEnabled => Err(AppError::conflict(NOT_ON)),
            FactorCheck::Rejected => Err(AppError::field(factor.field(), "is incorrect")),
        }
    }

    async fn limit_two_factor_changes(&self, user_id: Uuid) -> AppResult<()> {
        self.limit(
            "two-factor-change:user",
            &user_id.to_string(),
            policy::TWO_FACTOR_MANAGE_PER_USER,
        )
        .await
    }

    fn notify(&self, email: &str, change: TwoFactorChange) -> AppResult<()> {
        self.mailer.send(templates::two_factor_changed(
            mailbox(email, None)?,
            change,
        )?);
        Ok(())
    }
}
