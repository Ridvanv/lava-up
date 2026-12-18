//! Page subscriptions and audience resolution. Visibility is rechecked on
//! every call, and stale subscriptions are removed before each fan-out, so a
//! permission change takes effect on an already-open `Watch` stream.

use sqlx::PgPool;
use uuid::Uuid;

use crate::error::{AppError, AppResult};

/// Upserts one editor connection after checking that the user may still edit
/// the live page. Refreshes `last_seen_at` on every sync, update and awareness
/// call.
pub async fn open(
    db: &PgPool,
    page_id: Uuid,
    workspace_id: Uuid,
    user_id: Uuid,
    connection_id: Uuid,
) -> AppResult<()> {
    let result = sqlx::query_file!(
        "queries/docs/realtime/subscriptions/open.sql",
        page_id,
        workspace_id,
        user_id,
        connection_id,
    )
    .execute(db)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::Forbidden);
    }
    Ok(())
}

/// Removes subscriptions that lost visibility or became archived, returning
/// the users who must be told to stop applying page events.
pub async fn revoke_stale(db: &PgPool, page_id: Uuid) -> AppResult<Vec<Revoked>> {
    let rows = sqlx::query_file_as!(
        Revoked,
        "queries/docs/realtime/subscriptions/revoke_stale.sql",
        page_id,
    )
    .fetch_all(db)
    .await?;
    Ok(rows)
}

/// Current readers of a page, after stale subscriptions have been removed.
pub async fn recipients(db: &PgPool, page_id: Uuid) -> AppResult<Vec<Uuid>> {
    let rows = sqlx::query_file_scalar!(
        "queries/docs/realtime/subscriptions/recipients.sql",
        page_id,
    )
    .fetch_all(db)
    .await?;
    Ok(rows)
}

/// Closes one editor connection.
pub async fn close(
    db: &PgPool,
    page_id: Uuid,
    user_id: Uuid,
    connection_id: Uuid,
) -> AppResult<()> {
    sqlx::query_file!(
        "queries/docs/realtime/subscriptions/close.sql",
        page_id,
        user_id,
        connection_id,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// A subscription that must be ended, with the reason sent on `Watch`.
#[derive(Debug, sqlx::FromRow)]
pub struct Revoked {
    pub user_id: Uuid,
    pub reason: String,
}
