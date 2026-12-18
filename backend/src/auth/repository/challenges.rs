//! SQL for pending logins (`login_challenges`): password accepted, second factor
//! still missing. No business rules here.

use sqlx::{PgExecutor, postgres::types::PgInterval};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::auth::model::ClientKind;

/// Stores a challenge and returns when it expires.
pub async fn create_challenge(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    token_hash: &[u8],
    client: ClientKind,
    ttl: PgInterval,
) -> Result<OffsetDateTime, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/auth/challenges/create_challenge.sql",
        user_id,
        token_hash,
        client as ClientKind,
        ttl,
    )
    .fetch_one(executor)
    .await
}

/// A challenge, locked for the rest of the transaction so parallel attempts
/// are counted one after another.
pub struct Challenge {
    pub id: Uuid,
    pub user_id: Uuid,
    pub client: ClientKind,
    pub attempts: i32,
    /// Not used, not expired, user active and not locked.
    pub usable: bool,
}

pub async fn find_challenge_for_update(
    executor: impl PgExecutor<'_>,
    token_hash: &[u8],
) -> Result<Option<Challenge>, sqlx::Error> {
    sqlx::query_file_as!(
        Challenge,
        "queries/auth/challenges/find_challenge_for_update.sql",
        token_hash,
    )
    .fetch_optional(executor)
    .await
}

/// Counts a wrong code; at `max_attempts` the challenge is used up.
pub async fn record_failed_attempt(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    max_attempts: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/auth/challenges/record_failed_attempt.sql",
        id,
        max_attempts,
    )
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn mark_challenge_used(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/auth/challenges/mark_challenge_used.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}

/// Deletes up to `batch_size` challenges that expired more than a day ago.
pub async fn delete_stale_challenges(
    executor: impl PgExecutor<'_>,
    batch_size: i64,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/auth/challenges/delete_stale_challenges.sql",
        batch_size,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}
