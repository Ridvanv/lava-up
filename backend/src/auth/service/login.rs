//! Login, step one: email and password. Users with 2FA get a short-lived
//! challenge instead of a session and finish in `second_step`.

use std::time::Duration;

use serde_json::json;
use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

use super::{AuthService, Family, LoginOutcome};
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    auth::{
        model::ClientKind,
        password,
        repository::{self, two_factor},
    },
    db,
    error::{AppError, AppResult},
    http::extract::ClientInfo,
    infra::{rate_limit::policy, token},
    users::{self, model::UserStatus},
};

/// Failed logins in a row (wrong password or wrong 2FA code) before the account is locked.
const MAX_FAILED_LOGINS: i32 = 5;
const LOCKOUT_DURATION: Duration = Duration::from_secs(15 * 60);
/// How long the user has to enter the second factor after a correct password.
pub(super) const CHALLENGE_TTL: Duration = Duration::from_secs(5 * 60);

pub struct LoginCommand {
    pub email: String,
    pub password: String,
    /// Which transport the resulting session is for.
    pub client: ClientKind,
}

/// Outcome of the first login step.
pub enum LoginResult {
    /// No 2FA: the session is ready.
    Authenticated(LoginOutcome),
    /// 2FA is on: send the code with this challenge to the second-step endpoint.
    TwoFactorRequired(PendingLogin),
}

pub struct PendingLogin {
    /// Plaintext challenge token for the client; only its hash is stored.
    pub challenge_token: String,
    pub expires_at: OffsetDateTime,
}

impl AuthService {
    /// Every failure returns the same `InvalidCredentials` error, and a password
    /// hash is always checked, so responses don't reveal whether an account exists.
    pub async fn login(
        &self,
        command: LoginCommand,
        client: &ClientInfo,
    ) -> AppResult<LoginResult> {
        self.limit("login:ip", &client.rate_limit_key(), policy::LOGIN_PER_IP)
            .await?;
        // No valid password is this long; refuse before spending time hashing it.
        if command.password.chars().count() > password::MAX_CHARS {
            return Err(AppError::InvalidCredentials);
        }

        let email = command.email.trim().to_lowercase();
        let candidate = users::repository::find_login_candidate(&self.db, &email).await?;
        let stored_hash = candidate
            .as_ref()
            .and_then(|account| account.password_hash.as_deref());
        let verified = password::verify(&command.password, stored_hash).await?;

        let Some(candidate) = candidate else {
            return Err(AppError::InvalidCredentials);
        };
        if candidate.status != UserStatus::Active || candidate.is_locked {
            tracing::warn!(user_id = %candidate.id, status = ?candidate.status,
                locked = candidate.is_locked, "login refused");
            return Err(AppError::InvalidCredentials);
        }
        if !verified {
            let mut transaction = self.db.begin().await?;
            record_failed_login(&mut transaction, candidate.id, client).await?;
            transaction.commit().await?;
            tracing::warn!(user_id = %candidate.id, "login failed: wrong password");
            return Err(AppError::InvalidCredentials);
        }

        let mut transaction = self.db.begin().await?;
        if two_factor::is_enabled(&mut *transaction, candidate.id).await? {
            let pending = start_challenge(&mut transaction, candidate.id, command.client).await?;
            transaction.commit().await?;
            tracing::info!(user_id = %candidate.id, "password accepted; waiting for second factor");
            return Ok(LoginResult::TwoFactorRequired(pending));
        }

        users::repository::clear_failed_logins(&mut *transaction, candidate.id).await?;
        let user = users::repository::find_by_id(&mut *transaction, candidate.id)
            .await?
            .ok_or(AppError::InvalidCredentials)?;
        let started = self
            .start_session(
                &mut transaction,
                user.id,
                Family::New,
                command.client,
                client,
            )
            .await?;
        transaction.commit().await?;

        tracing::info!(user_id = %user.id, client = ?command.client, "login succeeded");
        Ok(LoginResult::Authenticated(started.into_outcome(user)))
    }
}

async fn start_challenge(
    connection: &mut PgConnection,
    user_id: Uuid,
    client: ClientKind,
) -> AppResult<PendingLogin> {
    let challenge = token::generate()?;
    let expires_at = repository::create_challenge(
        connection,
        user_id,
        &challenge.hash,
        client,
        db::interval(CHALLENGE_TTL),
    )
    .await?;
    Ok(PendingLogin {
        challenge_token: challenge.token,
        expires_at,
    })
}

/// Counts a failed attempt (wrong password or wrong second factor); the attempt
/// that locks the account is audited. Runs inside the caller's transaction.
pub(super) async fn record_failed_login(
    connection: &mut PgConnection,
    user_id: Uuid,
    client: &ClientInfo,
) -> AppResult<bool> {
    let locked = users::repository::record_failed_login(
        &mut *connection,
        user_id,
        MAX_FAILED_LOGINS,
        db::interval(LOCKOUT_DURATION),
    )
    .await?;
    if locked {
        let event = NewAuditEvent::new(
            AuditContext::anonymous(client),
            AuditAction::AccountLocked,
            user_id,
        )
        .with_details(json!({ "minutes": LOCKOUT_DURATION.as_secs() / 60 }));
        audit::repository::record(&mut *connection, &event).await?;
    }
    Ok(locked)
}
