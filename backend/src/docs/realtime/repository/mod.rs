//! SQL for the co-editing update log. Sequence numbers are assigned under a
//! page row lock, so concurrent editors never reuse a position.

mod snapshots;

pub use snapshots::{latest_author, snapshot, snapshot_sequence};

use sqlx::PgPool;
use uuid::Uuid;

use super::PageContext;
use crate::{error::AppResult, jobs, users::model::Role};

/// Stored state needed to answer a sync request.
#[derive(Debug, Default)]
pub struct State {
    pub snapshot: Option<Vec<u8>>,
    pub updates: Vec<Vec<u8>>,
    pub sequence: i64,
}

/// Loads a page and checks the caller can see it. Archived pages are visible
/// for reading but cannot be subscribed to or changed.
pub async fn page(db: &PgPool, page_id: Uuid, user_id: Uuid) -> AppResult<Option<PageContext>> {
    let found = sqlx::query_file_as!(
        PageContext,
        "queries/docs/realtime/page.sql",
        page_id,
        user_id,
    )
    .fetch_optional(db)
    .await?;
    Ok(found)
}

/// Loads page metadata without a viewer, for the background sync job.
pub async fn page_any(db: &PgPool, page_id: Uuid) -> AppResult<Option<PageContext>> {
    let found = sqlx::query_file_as!(PageContext, "queries/docs/realtime/page_any.sql", page_id,)
        .fetch_optional(db)
        .await?;
    Ok(found)
}

/// All pages of a doc, for ending their subscriptions when a doc is archived.
pub async fn doc_pages(db: &PgPool, doc_id: Uuid) -> AppResult<Vec<Uuid>> {
    let rows = sqlx::query_file_scalar!("queries/docs/realtime/doc_pages.sql", doc_id)
        .fetch_all(db)
        .await?;
    Ok(rows)
}

/// The author's global role (workspace caps narrow permissions from it).
pub async fn global_role(db: &PgPool, user_id: Uuid) -> AppResult<Role> {
    sqlx::query_file_scalar!("queries/docs/realtime/global_role.sql", user_id)
        .fetch_one(db)
        .await
        .map_err(Into::into)
}

/// Whether an author holds the admin permission that sees every task.
pub async fn sees_all(db: &PgPool, user_id: Uuid) -> AppResult<bool> {
    let found = sqlx::query_file_scalar!("queries/docs/realtime/sees_all.sql", user_id,)
        .fetch_one(db)
        .await?;
    Ok(found.unwrap_or(false))
}

/// Reads the newest snapshot and every update after it.
pub async fn state(db: &PgPool, page_id: Uuid) -> AppResult<State> {
    let snapshot = sqlx::query_file_scalar!(
        "queries/docs/realtime/state_select_doc_page_snapshots.sql",
        page_id,
    )
    .fetch_optional(db)
    .await?;
    let rows = sqlx::query_file_scalar!("queries/docs/realtime/state_select_from.sql", page_id,)
        .fetch_all(db)
        .await?;
    // Compaction removes merged updates, so the snapshot also carries the
    // sequence counter forward.
    let sequence = sqlx::query_file_scalar!(
        "queries/docs/realtime/state_select_doc_page_updates.sql",
        page_id,
    )
    .fetch_one(db)
    .await?
    .unwrap_or(0);
    Ok(State {
        snapshot,
        updates: rows,
        sequence,
    })
}

/// Seeds a page's first update from its Markdown body, once.
pub async fn seed(
    db: &PgPool,
    page_id: Uuid,
    workspace_id: Uuid,
    update: Vec<u8>,
) -> AppResult<i64> {
    sqlx::query_file!(
        "queries/docs/realtime/seed.sql",
        page_id,
        workspace_id,
        update,
        Uuid::nil(),
    )
    .execute(db)
    .await?;
    Ok(1)
}

/// Appends one validated update and queues the Markdown check in the same
/// transaction as the insert.
pub async fn append(
    db: &PgPool,
    page_id: Uuid,
    workspace_id: Uuid,
    author_id: Option<Uuid>,
    connection_id: Uuid,
    update: Vec<u8>,
) -> AppResult<i64> {
    let mut transaction = db.begin().await?;
    sqlx::query_file!("queries/docs/realtime/append_select_doc_pages.sql", page_id)
        .fetch_optional(&mut *transaction)
        .await?;
    // Snapshot compaction deletes merged rows, so the counter lives in both
    // tables. Never reuse a sequence that a snapshot already covers.
    let sequence = sqlx::query_file_scalar!(
        "queries/docs/realtime/append_select_doc_page_updates.sql",
        page_id,
    )
    .fetch_one(&mut *transaction)
    .await?
    .unwrap_or(1);
    sqlx::query_file!(
        "queries/docs/realtime/append_insert_doc_page_updates.sql",
        page_id,
        workspace_id,
        sequence,
        update,
        author_id,
        connection_id,
    )
    .execute(&mut *transaction)
    .await?;
    let key = format!("doc-page-sync:{page_id}:{sequence}");
    jobs::enqueue(
        &mut *transaction,
        &jobs::Job::DocPageSync(jobs::DocPageSyncJob { page_id }),
        &key,
        Some(PageContext::sync_at()),
    )
    .await?;
    transaction.commit().await?;
    Ok(sequence)
}
