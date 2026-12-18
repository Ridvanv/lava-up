//! Single-use account tokens (activation, password reset). Only hashes are stored.

use sqlx::{PgConnection, PgExecutor, postgres::types::PgInterval};
use uuid::Uuid;

use crate::users::model::TokenPurpose;

/// Replaces any unused token of the same purpose, so only the newest link works.
pub async fn insert_token(
    connection: &mut PgConnection,
    user_id: Uuid,
    purpose: TokenPurpose,
    token_hash: &[u8],
    valid_for: PgInterval,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/users/tokens/insert_token_delete_user_tokens.sql",
        user_id,
        purpose as TokenPurpose,
    )
    .execute(&mut *connection)
    .await?;

    sqlx::query_file!(
        "queries/users/tokens/insert_token_insert_user_tokens.sql",
        user_id,
        purpose as TokenPurpose,
        token_hash,
        valid_for,
    )
    .execute(&mut *connection)
    .await?;
    Ok(())
}

/// Marks a valid token as used and returns its user. Atomic: a token works only once.
pub async fn consume_token(
    executor: impl PgExecutor<'_>,
    token_hash: &[u8],
    purpose: TokenPurpose,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/users/tokens/consume_token.sql",
        token_hash,
        purpose as TokenPurpose,
    )
    .fetch_optional(executor)
    .await
}

pub async fn delete_tokens_for_user(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/users/tokens/delete_tokens_for_user.sql", user_id)
        .execute(executor)
        .await?;
    Ok(())
}

/// Deletes up to `batch` tokens used or expired more than a day ago.
/// Small batches keep locks short; call repeatedly until it returns less than `batch`.
pub async fn delete_stale_tokens(
    executor: impl PgExecutor<'_>,
    batch: i64,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query_file!("queries/users/tokens/delete_stale_tokens.sql", batch,)
        .execute(executor)
        .await?;
    Ok(result.rows_affected())
}
