//! SQL for `group_tags`. No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

/// Foreign key that only allows tags of the group's own workspace.
pub const SAME_WORKSPACE_FOREIGN_KEY: &str = "group_tags_tag_fkey";

/// Puts the tag on the group. Returns `false` if it already was.
pub async fn add(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    workspace_id: Uuid,
    tag_id: Uuid,
    added_by: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/groups/tags/add.sql",
        group_id,
        workspace_id,
        tag_id,
        added_by,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Takes the tag off the group. Returns `false` if it was not on it.
pub async fn remove(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    tag_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!("queries/groups/tags/remove.sql", group_id, tag_id,)
        .execute(executor)
        .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn count(executor: impl PgExecutor<'_>, group_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/groups/tags/count.sql", group_id,)
        .fetch_one(executor)
        .await
}
