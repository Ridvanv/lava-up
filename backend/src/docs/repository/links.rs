//! SQL for the links from a page to the tasks its body names.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::{docs::model::Backlink, pagination::PageRequest};

/// Replaces the page's task links with `task_ids`.
pub async fn replace(
    connection: &mut PgConnection,
    page_id: Uuid,
    workspace_id: Uuid,
    task_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/docs/links/replace_delete_doc_page_task_links.sql",
        page_id
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query_file!(
        "queries/docs/links/replace_insert_doc_page_task_links.sql",
        page_id,
        workspace_id,
        task_ids,
    )
    .execute(connection)
    .await?;
    Ok(())
}

/// The live pages that link to the task and that the viewer may see.
pub async fn backlinks_of_task(
    executor: impl sqlx::PgExecutor<'_>,
    task_id: Uuid,
    viewer_id: Uuid,
    sees_all: bool,
    page: PageRequest,
) -> Result<Vec<Backlink>, sqlx::Error> {
    sqlx::query_file_as!(
        Backlink,
        "queries/docs/links/backlinks_of_task.sql",
        task_id,
        viewer_id,
        sees_all,
        page.after,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}

/// A task a body names, as the viewer may see it.
pub struct VisibleTask {
    pub group_key: String,
    pub number: i32,
    pub task_id: Uuid,
}

/// The named tasks (`group_keys[i]`-`numbers[i]`) of the workspace that the
/// viewer may see. One query for all of them; a name that matches nothing
/// visible is simply absent from the result.
pub async fn visible_tasks(
    executor: impl sqlx::PgExecutor<'_>,
    workspace_id: Uuid,
    viewer_id: Uuid,
    sees_all: bool,
    group_keys: &[String],
    numbers: &[i32],
) -> Result<Vec<VisibleTask>, sqlx::Error> {
    sqlx::query_file_as!(
        VisibleTask,
        "queries/docs/links/visible_tasks.sql",
        workspace_id,
        group_keys,
        numbers,
        viewer_id,
        sees_all,
    )
    .fetch_all(executor)
    .await
}
