//! SQL for `task_comments` and `comment_mentions`. No business rules here.

use sqlx::{PgConnection, PgExecutor, types::Json};
use uuid::Uuid;

use super::model::{Comment, FileLabel, MentionLabel};
use crate::pagination::PageRequest;

/// Comments in creation order (UUIDv7 ids): one comment (`id`), or a task's
/// comments after the cursor. Fetches one extra row for paging.
async fn select(
    executor: impl PgExecutor<'_>,
    id: Option<Uuid>,
    task_id: Option<Uuid>,
    page: PageRequest,
) -> Result<Vec<Comment>, sqlx::Error> {
    sqlx::query_file_as!(
        Comment,
        "queries/tasks/comments/select.sql",
        id,
        task_id,
        page.after,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}

pub async fn find(executor: impl PgExecutor<'_>, id: Uuid) -> Result<Option<Comment>, sqlx::Error> {
    let one = PageRequest {
        limit: 1,
        after: None,
    };
    Ok(select(executor, Some(id), None, one)
        .await?
        .into_iter()
        .next())
}

/// A page of the task's comments, oldest first.
pub async fn list(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    page: PageRequest,
) -> Result<Vec<Comment>, sqlx::Error> {
    select(executor, None, Some(task_id), page).await
}

pub async fn insert(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    author_id: Option<Uuid>,
    body: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/comments/insert.sql",
        task_id,
        author_id,
        body,
    )
    .fetch_one(executor)
    .await
}

pub async fn update_body(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    body: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/comments/update_body.sql", id, body,)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/comments/delete.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}

/// Replaces the comment's mentions with those of `user_ids` who can see the
/// task: members of its group, and active admins (who see every group).
/// Unknown users and users without access are left out. Two statements:
/// parts of one statement would not see each other's changes.
pub async fn set_mentions(
    connection: &mut PgConnection,
    comment_id: Uuid,
    group_id: Uuid,
    user_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/comments/set_mentions_delete_comment_mentions.sql",
        comment_id
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query_file!(
        "queries/tasks/comments/set_mentions_insert_comment_mentions.sql",
        comment_id,
        group_id,
        user_ids,
    )
    .execute(connection)
    .await?;
    Ok(())
}
