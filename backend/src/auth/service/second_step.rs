//! Login, step two: the challenge from step one plus an authenticator code or a
//! recovery code. A wrong code counts towards the challenge's attempt limit and
//! towards the account lockout, like a wrong password.

use super::{AuthService, Family, LoginOutcome, SecondFactor, factor::FactorCheck, login};
use crate::{
    audit::AuditContext,
    auth::{model::ClientKind, repository},
    error::{AppError, AppResult},
    http::extract::ClientInfo,
    infra::{rate_limit::policy, token},
    users,
};

/// Wrong codes allowed per challenge before the user must log in again.
const MAX_CHALLENGE_ATTEMPTS: i32 = 5;

impl AuthService {
    /// Finishes a login started on `transport`. A challenge only works on the
    /// transport it was issued for.
    pub async fn complete_login(
        &self,
        challenge_token: &str,
        factor: SecondFactor,
        transport: ClientKind,
        client: &ClientInfo,
    ) -> AppResult<LoginOutcome> {
        self.limit(
            "two-factor-login:ip",
            &client.rate_limit_key(),
            policy::TWO_FACTOR_LOGIN_PER_IP,
        )
        .await?;
        if challenge_token.is_empty() || challenge_token.len() > token::MAX_TOKEN_LEN {
            return Err(AppError::LoginChallengeExpired);
        }

        let mut transaction = self.db.begin().await?;
        let challenge =
            repository::find_challenge_for_update(&mut *transaction, &token::hash(challenge_token))
                .await?
                .ok_or(AppError::LoginChallengeExpired)?;
        if !challenge.usable || challenge.client != transport {
            return Err(AppError::LoginChallengeExpired);
        }
        let user_id = challenge.user_id;

        let context = AuditContext::user(user_id, client);
        match self
            .check_second_factor(&mut transaction, user_id, &factor, context)
            .await?
        {
            FactorCheck::Accepted => {}
            FactorCheck::NotEnabled => {
                // 2FA was reset after the password step; a fresh login won't ask for it.
                repository::mark_challenge_used(&mut *transaction, challenge.id).await?;
                transaction.commit().await?;
                return Err(AppError::LoginChallengeExpired);
            }
            FactorCheck::Rejected => {
                repository::record_failed_attempt(
                    &mut *transaction,
                    challenge.id,
                    MAX_CHALLENGE_ATTEMPTS,
                )
                .await?;
                let locked = login::record_failed_login(&mut transaction, user_id, client).await?;
                transaction.commit().await?;
                tracing::warn!(%user_id, attempts = challenge.attempts + 1, locked,
                    "login failed: wrong second factor");
                return Err(AppError::InvalidTwoFactorCode);
            }
        }

        repository::mark_challenge_used(&mut *transaction, challenge.id).await?;
        users::repository::clear_failed_logins(&mut *transaction, user_id).await?;
        let user = users::repository::find_by_id(&mut *transaction, user_id)
            .await?
            .ok_or(AppError::LoginChallengeExpired)?;
        let started = self
            .start_session(&mut transaction, user_id, Family::New, transport, client)
            .await?;
        transaction.commit().await?;

        tracing::info!(%user_id, client = ?transport, method = factor.field(),
            "login succeeded with second factor");
        Ok(started.into_outcome(user))
    }
}
