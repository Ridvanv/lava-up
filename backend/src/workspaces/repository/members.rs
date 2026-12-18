//! SQL for `workspace_members`. No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::{
    pagination::PageRequest,
    users::model::{Role, UserStatus},
    workspaces::model::WorkspaceMember,
};

/// Adds a member. Returns `false` if they already were one.
pub async fn add(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    user_id: Uuid,
    added_by: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/workspaces/members/add.sql",
        workspace_id,
        user_id,
        added_by,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Whether the user is a member of the workspace.
pub async fn contains(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/workspaces/members/contains.sql",
        workspace_id,
        user_id,
    )
    .fetch_one(executor)
    .await
}

/// Removes a member (and, through the database's `ON DELETE CASCADE`, their
/// memberships of the workspace's groups). Returns `false` if they were not one.
pub async fn remove(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/workspaces/members/remove.sql",
        workspace_id,
        user_id,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Members ordered by user id, after the cursor (one extra row fetched).
pub async fn list(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    page: PageRequest,
) -> Result<Vec<WorkspaceMember>, sqlx::Error> {
    sqlx::query_file_as!(
        WorkspaceMember,
        "queries/workspaces/members/list.sql",
        workspace_id,
        page.after,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}
