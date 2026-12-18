//! SQL for `doc_pages`: the tree, positions and content.

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::{
    docs::model::{Page, PageRow},
    pagination::sorted::SortedPageRequest,
};

pub async fn find(executor: impl PgExecutor<'_>, id: Uuid) -> Result<Option<Page>, sqlx::Error> {
    sqlx::query_file_as!(Page, "queries/docs/pages/find.sql", id,)
        .fetch_optional(executor)
        .await
}

/// The doc's live pages (archived pages hide their subtrees), parents first in tree order, at
/// most `limit`. For a shared doc's read-only view.
pub async fn live_tree(
    executor: impl PgExecutor<'_>,
    doc_id: Uuid,
    limit: i64,
) -> Result<Vec<Page>, sqlx::Error> {
    sqlx::query_file_as!(Page, "queries/docs/pages/live_tree.sql", doc_id, limit)
        .fetch_all(executor)
        .await
}

/// A live page and its live subpages, the page first, then in tree order.
pub async fn live_subtree(
    executor: impl PgExecutor<'_>,
    page_id: Uuid,
    limit: i64,
) -> Result<Vec<Page>, sqlx::Error> {
    sqlx::query_file_as!(Page, "queries/docs/pages/live_subtree.sql", page_id, limit)
        .fetch_all(executor)
        .await
}

/// The page, locked until the transaction ends.
pub async fn lock(connection: &mut PgConnection, id: Uuid) -> Result<Option<Page>, sqlx::Error> {
    sqlx::query_file_as!(Page, "queries/docs/pages/lock.sql", id,)
        .fetch_optional(connection)
        .await
}

/// The children of `parent` (the top level for `None`) in one doc, live or
/// archived, ordered by position. Sort value: the position.
pub async fn children(
    executor: impl PgExecutor<'_>,
    doc_id: Uuid,
    parent: Option<Uuid>,
    archived: bool,
    page: SortedPageRequest,
) -> Result<Vec<PageRow>, sqlx::Error> {
    let (after_position, after_id) = page
        .after
        .map_or((None, None), |cursor| (Some(cursor.value), Some(cursor.id)));
    sqlx::query_file_as!(
        PageRow,
        "queries/docs/pages/children.sql",
        doc_id,
        parent,
        archived,
        after_position,
        after_id,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}

/// The siblings under `parent` in order: `(id, position)`.
pub async fn siblings(
    executor: impl PgExecutor<'_>,
    doc_id: Uuid,
    parent: Option<Uuid>,
) -> Result<Vec<(Uuid, i32)>, sqlx::Error> {
    let rows = sqlx::query_file!("queries/docs/pages/siblings.sql", doc_id, parent,)
        .fetch_all(executor)
        .await?;
    Ok(rows.into_iter().map(|row| (row.id, row.position)).collect())
}

pub struct NewPage<'a> {
    pub id: Uuid,
    pub doc_id: Uuid,
    pub workspace_id: Uuid,
    pub parent_page_id: Option<Uuid>,
    pub depth: i32,
    pub position: i32,
    pub title: &'a str,
    pub body: &'a str,
    pub plain_text: &'a str,
    pub author: Uuid,
}

pub async fn insert(executor: impl PgExecutor<'_>, new: &NewPage<'_>) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/docs/pages/insert.sql",
        new.id,
        new.doc_id,
        new.workspace_id,
        new.parent_page_id,
        new.depth,
        new.position,
        new.title,
        new.body,
        new.plain_text,
        new.author,
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// The next position after the last sibling.
pub async fn next_position(
    executor: impl PgExecutor<'_>,
    doc_id: Uuid,
    parent: Option<Uuid>,
) -> Result<i32, sqlx::Error> {
    sqlx::query_file_scalar!("queries/docs/pages/next_position.sql", doc_id, parent,)
        .fetch_one(executor)
        .await
}

/// Writes new content and bumps the version. Returns the new version.
pub async fn update_content(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    title: &str,
    body: &str,
    plain_text: &str,
    author: Uuid,
) -> Result<i32, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/docs/pages/update_content.sql",
        id,
        title,
        body,
        plain_text,
        author,
    )
    .fetch_one(executor)
    .await
}

pub async fn set_archived(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    archived: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/docs/pages/set_archived.sql", id, archived,)
        .execute(executor)
        .await?;
    Ok(())
}

/// The attached files of the page, among `ids`.
pub async fn attachments_among(
    executor: impl PgExecutor<'_>,
    page_id: Uuid,
    ids: &[Uuid],
) -> Result<Vec<Uuid>, sqlx::Error> {
    let rows = sqlx::query_file_scalar!("queries/docs/pages/attachments_among.sql", page_id, ids,)
        .fetch_all(executor)
        .await?;
    Ok(rows)
}
