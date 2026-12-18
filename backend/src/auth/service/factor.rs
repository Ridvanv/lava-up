//! Checking a second factor (authenticator code or recovery code) and the
//! account password. Shared by the second login step and 2FA management.

use serde_json::json;
use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

use super::AuthService;
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    auth::{
        password,
        repository::two_factor,
        two_factor::{hash_recovery_code, verify_code},
    },
    error::{AppError, AppResult},
    users,
};

/// What the user typed as their second factor.
pub enum SecondFactor {
    /// Six digits from the authenticator app.
    Code(String),
    /// One of the single-use recovery codes.
    RecoveryCode(String),
}

impl SecondFactor {
    /// The request field this factor came from, for validation errors.
    pub fn field(&self) -> &'static str {
        match self {
            Self::Code(_) => "code",
            Self::RecoveryCode(_) => "recovery_code",
        }
    }
}

/// Result of checking a second factor.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum FactorCheck {
    /// Correct; the code is now used up (its time step or the recovery code).
    Accepted,
    /// Wrong, already used, or not a possible code.
    Rejected,
    /// The user has no enabled 2FA (never set up, or reset meanwhile).
    NotEnabled,
}

impl AuthService {
    /// Checks `factor` against the user's enabled 2FA and consumes it on success.
    /// Locks the user's 2FA row, so two requests can't both use the same code.
    pub(super) async fn check_second_factor(
        &self,
        connection: &mut PgConnection,
        user_id: Uuid,
        factor: &SecondFactor,
        context: AuditContext,
    ) -> AppResult<FactorCheck> {
        let Some(row) = two_factor::find_for_update(&mut *connection, user_id).await? else {
            return Ok(FactorCheck::NotEnabled);
        };
        if !row.enabled {
            return Ok(FactorCheck::NotEnabled);
        }
        match factor {
            SecondFactor::Code(code) => {
                let secret = self.cipher.decrypt(&row.secret_ciphertext, user_id)?;
                let now = OffsetDateTime::now_utc().unix_timestamp();
                let Some(step) = verify_code(&secret, code, now, row.last_used_step)? else {
                    return Ok(FactorCheck::Rejected);
                };
                two_factor::record_used_step(&mut *connection, user_id, step).await?;
            }
            SecondFactor::RecoveryCode(code) => {
                let Some(hash) = hash_recovery_code(code) else {
                    return Ok(FactorCheck::Rejected);
                };
                let Some(remaining) =
                    two_factor::use_recovery_code(&mut *connection, user_id, &hash).await?
                else {
                    return Ok(FactorCheck::Rejected);
                };
                let event = NewAuditEvent::new(context, AuditAction::RecoveryCodeUsed, user_id)
                    .with_details(json!({ "remaining": remaining }));
                audit::repository::record(&mut *connection, &event).await?;
                tracing::info!(%user_id, remaining, "recovery code used");
            }
        }
        Ok(FactorCheck::Accepted)
    }

    /// Confirms the logged-in user's password before a sensitive 2FA change.
    pub(super) async fn confirm_password(&self, user_id: Uuid, password: &str) -> AppResult<()> {
        let stored = users::repository::find_password_hash(&self.db, user_id).await?;
        if password::verify(password, stored.as_deref()).await? {
            Ok(())
        } else {
            Err(AppError::field("password", "is incorrect"))
        }
    }
}
