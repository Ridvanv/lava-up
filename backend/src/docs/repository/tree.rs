//! SQL for the page tree: moving a page and its subtree, the sibling positions,
//! and the checks that keep the tree a tree.

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

/// Moves the page under `parent` at `depth`, and its subtree by the same depth change.
pub async fn move_page(
    connection: &mut PgConnection,
    id: Uuid,
    parent: Option<Uuid>,
    depth: i32,
) -> Result<(), sqlx::Error> {
    let old_depth =
        sqlx::query_file_scalar!("queries/docs/tree/move_page_select_doc_pages.sql", id)
            .fetch_one(&mut *connection)
            .await?;
    sqlx::query_file!(
        "queries/docs/tree/move_page_update_doc_pages.sql",
        id,
        parent,
        depth,
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query_file!(
        "queries/docs/tree/move_page_update_doc_pages_2.sql",
        id,
        depth - old_depth,
    )
    .execute(connection)
    .await?;
    Ok(())
}

/// Gives the siblings their positions in the given order (1, 2, ...).
pub async fn set_positions(
    connection: &mut PgConnection,
    ids: &[Uuid],
    positions: &[i32],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/docs/tree/set_positions.sql", ids, positions,)
        .execute(connection)
        .await?;
    Ok(())
}

/// Whether `candidate` is `root` or one of its descendants.
pub async fn is_in_subtree(
    executor: impl PgExecutor<'_>,
    root: Uuid,
    candidate: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!("queries/docs/tree/is_in_subtree.sql", root, candidate,)
        .fetch_one(executor)
        .await
}

/// How many levels the page's subtree goes below it (0 for a leaf).
pub async fn height_below(executor: impl PgExecutor<'_>, id: Uuid) -> Result<i32, sqlx::Error> {
    sqlx::query_file_scalar!("queries/docs/tree/height_below.sql", id,)
        .fetch_one(executor)
        .await
}
