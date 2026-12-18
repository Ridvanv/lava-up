//! SQL for `user:` mentions in page bodies.

use sqlx::PgConnection;
use uuid::Uuid;

/// Replaces the page's user mentions with `user_ids`.
pub async fn replace(
    connection: &mut PgConnection,
    page_id: Uuid,
    workspace_id: Uuid,
    user_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/docs/user_links/replace_delete_doc_page_user_links.sql",
        page_id
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query_file!(
        "queries/docs/user_links/replace_insert_doc_page_user_links.sql",
        page_id,
        workspace_id,
        user_ids
    )
    .execute(&mut *connection)
    .await?;
    Ok(())
}

/// Visible users in the workspace for mention validation.
pub async fn visible_users(
    executor: impl sqlx::PgExecutor<'_>,
    workspace_id: Uuid,
    user_ids: &[Uuid],
) -> Result<Vec<Uuid>, sqlx::Error> {
    let rows = sqlx::query_file_scalar!(
        "queries/docs/user_links/visible_users.sql",
        user_ids,
        workspace_id
    )
    .fetch_all(executor)
    .await?;
    Ok(rows)
}

/// Current user ids mentioned by the page.
pub async fn list(
    executor: impl sqlx::PgExecutor<'_>,
    page_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let rows = sqlx::query_file_scalar!("queries/docs/user_links/list.sql", page_id)
        .fetch_all(executor)
        .await?;
    Ok(rows)
}
