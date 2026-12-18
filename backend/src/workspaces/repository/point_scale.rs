//! SQL for a workspace's story point scale.

use sqlx::PgExecutor;
use uuid::Uuid;

/// The workspace's point values (ascending), or `None` if it does not exist.
pub async fn point_scale(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<Option<Vec<i32>>, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/workspaces/point_scale/point_scale.sql",
        workspace_id
    )
    .fetch_optional(executor)
    .await
}

pub async fn set_point_scale(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    values: &[i32],
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/workspaces/point_scale/set_point_scale.sql",
        workspace_id,
        values,
    )
    .execute(executor)
    .await?;
    Ok(())
}
