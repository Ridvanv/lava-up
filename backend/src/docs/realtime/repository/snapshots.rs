//! Snapshot writes and the small bit of author metadata the sync job needs.

use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;

/// Stores a merged snapshot for a page. Safe to repeat for the same sequence.
pub async fn snapshot(
    db: &PgPool,
    page_id: Uuid,
    workspace_id: Uuid,
    sequence: i64,
    state: Vec<u8>,
) -> AppResult<()> {
    let mut transaction = db.begin().await?;
    sqlx::query_file!(
        "queries/docs/realtime/snapshots/snapshot_insert_doc_page_snapshots.sql",
        page_id,
        workspace_id,
        sequence,
        state,
    )
    .execute(&mut *transaction)
    .await?;
    // The snapshot already contains these updates. Removing them keeps loading
    // a long-lived page bounded; the snapshot row keeps the sequence counter.
    sqlx::query_file!(
        "queries/docs/realtime/snapshots/snapshot_delete_doc_page_updates.sql",
        page_id,
        sequence,
    )
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(())
}

/// The author of the newest update, used to check co-edited Markdown links.
pub async fn latest_author(db: &PgPool, page_id: Uuid) -> AppResult<Option<Uuid>> {
    let author =
        sqlx::query_file_scalar!("queries/docs/realtime/snapshots/latest_author.sql", page_id,)
            .fetch_optional(db)
            .await?;
    Ok(author.flatten())
}

/// The last snapshot sequence, or zero when none has been written yet.
pub async fn snapshot_sequence(db: &PgPool, page_id: Uuid) -> AppResult<i64> {
    let sequence = sqlx::query_file_scalar!(
        "queries/docs/realtime/snapshots/snapshot_sequence.sql",
        page_id,
    )
    .fetch_one(db)
    .await?;
    Ok(sequence.unwrap_or(0))
}
