//! SQL for `attachments`. No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::Attachment;

/// Attachments with their uploader's name: one (`id`), a task's (its
/// comments' included), or a page's, in creation order (UUIDv7 ids).
async fn select(
    executor: impl PgExecutor<'_>,
    id: Option<Uuid>,
    task_id: Option<Uuid>,
    page_id: Option<Uuid>,
) -> Result<Vec<Attachment>, sqlx::Error> {
    sqlx::query_file_as!(
        Attachment,
        "queries/tasks/attachments/select.sql",
        id,
        task_id,
        page_id,
    )
    .fetch_all(executor)
    .await
}

pub async fn find(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<Attachment>, sqlx::Error> {
    Ok(select(executor, Some(id), None, None)
        .await?
        .into_iter()
        .next())
}

/// The task's files (its comments' files included), oldest first.
pub async fn of_task(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<Vec<Attachment>, sqlx::Error> {
    select(executor, None, Some(task_id), None).await
}

/// The doc page's files, oldest first.
pub async fn of_page(
    executor: impl PgExecutor<'_>,
    page_id: Uuid,
) -> Result<Vec<Attachment>, sqlx::Error> {
    select(executor, None, None, Some(page_id)).await
}

/// Whether the viewer may see the doc page (the database's `doc_is_visible`).
pub async fn page_readable(
    executor: impl PgExecutor<'_>,
    page_id: Uuid,
    viewer_id: Uuid,
    sees_all: bool,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/attachments/page_readable.sql",
        page_id,
        viewer_id,
        sees_all,
    )
    .fetch_one(executor)
    .await
}

/// The number of files on the doc page.
pub async fn count_of_page(
    executor: impl PgExecutor<'_>,
    page_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/attachments/count_of_page.sql", page_id)
        .fetch_one(executor)
        .await
}

/// A new row of `attachments`: a task's file (`task_id`) or a doc page's (`page_id`).
pub struct NewAttachment<'a> {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub task_id: Option<Uuid>,
    pub page_id: Option<Uuid>,
    pub comment_id: Option<Uuid>,
    pub filename: &'a str,
    pub content_type: &'a str,
    pub size_bytes: i64,
    pub checksum_sha256: &'a str,
    pub object_key: &'a str,
    pub uploaded_by: Uuid,
}

pub async fn insert(
    executor: impl PgExecutor<'_>,
    file: &NewAttachment<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/attachments/insert.sql",
        file.id,
        file.workspace_id,
        file.task_id,
        file.page_id,
        file.comment_id,
        file.filename,
        file.content_type,
        file.size_bytes,
        file.checksum_sha256,
        file.object_key,
        file.uploaded_by,
    )
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/attachments/delete.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn count_of_task(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/attachments/count_of_task.sql", task_id)
        .fetch_one(executor)
        .await
}

/// Locks the workspace row for a quota check and returns the total size of
/// its attachments, so concurrent uploads cannot both pass the quota.
pub async fn lock_workspace_usage(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/attachments/lock_workspace_usage.sql",
        workspace_id
    )
    .fetch_one(executor)
    .await
}

/// Object keys of every file of the task and its whole subtree (call before
/// deleting the task; the rows cascade).
pub async fn keys_of_task_tree(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/attachments/keys_of_task_tree.sql", task_id)
        .fetch_all(executor)
        .await
}

/// Object keys of a comment's files (call before deleting the comment).
pub async fn keys_of_comment(
    executor: impl PgExecutor<'_>,
    comment_id: Uuid,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/attachments/keys_of_comment.sql", comment_id)
        .fetch_all(executor)
        .await
}
