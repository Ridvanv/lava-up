//! Password and login-attempt state on the `users` table.

use sqlx::{PgExecutor, postgres::types::PgInterval};
use uuid::Uuid;

use crate::users::model::UserStatus;

/// What the login flow needs to know about an account.
pub struct LoginCandidate {
    pub id: Uuid,
    pub password_hash: Option<String>,
    pub status: UserStatus,
    pub is_locked: bool,
}

pub async fn find_login_candidate(
    executor: impl PgExecutor<'_>,
    email: &str,
) -> Result<Option<LoginCandidate>, sqlx::Error> {
    sqlx::query_file_as!(
        LoginCandidate,
        "queries/users/credentials/find_login_candidate.sql",
        email,
    )
    .fetch_optional(executor)
    .await
}

/// Counts a failed login; after `max_attempts` the account is locked for `lock_for`.
/// Returns `true` when this attempt locked the account.
pub async fn record_failed_login(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    max_attempts: i32,
    lock_for: PgInterval,
) -> Result<bool, sqlx::Error> {
    let locked = sqlx::query_file_scalar!(
        "queries/users/credentials/record_failed_login.sql",
        id,
        max_attempts,
        lock_for,
    )
    .fetch_optional(executor)
    .await?;
    Ok(locked.unwrap_or(false))
}

pub async fn clear_failed_logins(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/users/credentials/clear_failed_logins.sql", id,)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn find_password_hash(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    let row = sqlx::query_file_scalar!("queries/users/credentials/find_password_hash.sql", id)
        .fetch_optional(executor)
        .await?;
    Ok(row.flatten())
}

/// Sets the first password of an invited user and activates the account.
/// Returns the email, or `None` if the user is not in the `invited` state.
pub async fn activate(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    password_hash: &str,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/users/credentials/activate.sql", id, password_hash,)
        .fetch_optional(executor)
        .await
}

/// Replaces the password of an active user and clears any lockout.
/// Returns the email, or `None` if the user is not active.
pub async fn set_password(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    password_hash: &str,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/users/credentials/set_password.sql",
        id,
        password_hash,
    )
    .fetch_optional(executor)
    .await
}
