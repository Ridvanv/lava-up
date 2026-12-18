//! SQL for `page:` links in page bodies.

use sqlx::PgConnection;
use uuid::Uuid;

/// Replaces the page's page links with `target_page_ids`.
pub async fn replace(
    connection: &mut PgConnection,
    page_id: Uuid,
    workspace_id: Uuid,
    target_page_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/docs/page_links/replace_delete_doc_page_page_links.sql",
        page_id
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query_file!(
        "queries/docs/page_links/replace_insert_doc_page_page_links.sql",
        page_id,
        workspace_id,
        target_page_ids
    )
    .execute(&mut *connection)
    .await?;
    Ok(())
}

/// Visible page ids in workspace that viewer can see.
pub async fn visible_pages(
    executor: impl sqlx::PgExecutor<'_>,
    workspace_id: Uuid,
    viewer_id: Uuid,
    sees_all: bool,
    page_ids: &[Uuid],
) -> Result<Vec<Uuid>, sqlx::Error> {
    let rows = sqlx::query_file_scalar!(
        "queries/docs/page_links/visible_pages.sql",
        workspace_id,
        page_ids,
        viewer_id,
        sees_all
    )
    .fetch_all(executor)
    .await?;
    Ok(rows)
}
