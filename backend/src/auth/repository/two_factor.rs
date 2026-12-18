//! SQL for TOTP enrollment (`user_two_factor`) and recovery codes. No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

/// A user's TOTP state, locked for the rest of the transaction.
pub struct TwoFactorRow {
    pub secret_ciphertext: Vec<u8>,
    pub enabled: bool,
    pub last_used_step: Option<i64>,
}

/// Stores a new pending secret, replacing an earlier pending one.
/// Returns `false` (and changes nothing) when 2FA is already enabled.
pub async fn upsert_pending(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    secret_ciphertext: &[u8],
) -> Result<bool, sqlx::Error> {
    let stored = sqlx::query_file_scalar!(
        "queries/auth/two_factor/upsert_pending.sql",
        user_id,
        secret_ciphertext,
    )
    .fetch_optional(executor)
    .await?;
    Ok(stored.is_some())
}

pub async fn find_for_update(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<Option<TwoFactorRow>, sqlx::Error> {
    sqlx::query_file_as!(
        TwoFactorRow,
        "queries/auth/two_factor/find_for_update.sql",
        user_id,
    )
    .fetch_optional(executor)
    .await
}

pub async fn is_enabled(executor: impl PgExecutor<'_>, user_id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!("queries/auth/two_factor/is_enabled.sql", user_id,)
        .fetch_one(executor)
        .await
}

/// Turns a pending enrollment on, recording the step of the confirming code.
pub async fn enable(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    step: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/auth/two_factor/enable.sql", user_id, step,)
        .execute(executor)
        .await?;
    Ok(())
}

/// Remembers the step of an accepted code so it can't be used again.
pub async fn record_used_step(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    step: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/auth/two_factor/record_used_step.sql",
        user_id,
        step,
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// Removes the TOTP secret and every recovery code. Returns `true` if 2FA was enabled.
pub async fn remove(executor: &mut sqlx::PgConnection, user_id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_file!(
        "queries/auth/two_factor/remove_delete_recovery_codes.sql",
        user_id
    )
    .execute(&mut *executor)
    .await?;
    let removed = sqlx::query_file_scalar!(
        "queries/auth/two_factor/remove_delete_user_two_factor.sql",
        user_id,
    )
    .fetch_optional(&mut *executor)
    .await?;
    Ok(removed.unwrap_or(false))
}

/// Replaces all recovery codes of the user with `hashes`.
pub async fn replace_recovery_codes(
    executor: &mut sqlx::PgConnection,
    user_id: Uuid,
    hashes: &[Vec<u8>],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/auth/two_factor/remove_delete_recovery_codes.sql",
        user_id
    )
    .execute(&mut *executor)
    .await?;
    sqlx::query_file!(
        "queries/auth/two_factor/replace_recovery_codes_insert_recovery_codes.sql",
        user_id,
        hashes,
    )
    .execute(&mut *executor)
    .await?;
    Ok(())
}

/// Marks an unused recovery code as used. Returns how many unused codes remain,
/// or `None` if the code does not match an unused code of this user.
pub async fn use_recovery_code(
    executor: &mut sqlx::PgConnection,
    user_id: Uuid,
    code_hash: &[u8],
) -> Result<Option<i64>, sqlx::Error> {
    let used = sqlx::query_file_scalar!(
        "queries/auth/two_factor/use_recovery_code_update_recovery_codes.sql",
        user_id,
        code_hash,
    )
    .fetch_optional(&mut *executor)
    .await?;
    if used.is_none() {
        return Ok(None);
    }
    let remaining = sqlx::query_file_scalar!(
        "queries/auth/two_factor/use_recovery_code_select_recovery_codes.sql",
        user_id,
    )
    .fetch_one(&mut *executor)
    .await?;
    Ok(Some(remaining))
}
