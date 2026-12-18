//! SQL for `workspace_tags` (tags on the workspace itself). No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

/// Puts the tag on the workspace. Returns `false` if it already was.
pub async fn add(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    tag_id: Uuid,
    added_by: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/workspaces/tags/applied/add.sql",
        workspace_id,
        tag_id,
        added_by,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Takes the tag off the workspace. Returns `false` if it was not on it.
pub async fn remove(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    tag_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/workspaces/tags/applied/remove.sql",
        workspace_id,
        tag_id,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn count(executor: impl PgExecutor<'_>, workspace_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/workspaces/tags/applied/count.sql", workspace_id,)
        .fetch_one(executor)
        .await
}
