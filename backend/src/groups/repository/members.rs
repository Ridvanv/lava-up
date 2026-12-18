//! SQL for `group_members`. No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::{
    groups::model::GroupMember,
    pagination::PageRequest,
    users::model::{Role, UserStatus},
};

/// Foreign key that only lets workspace members into the workspace's groups.
pub const WORKSPACE_MEMBER_FOREIGN_KEY: &str = "group_members_workspace_member_fkey";

/// Adds a direct member (or makes someone who was only in through a team a direct one).
/// Returns `false` if they already were a direct member. Fails with a
/// foreign-key violation ([`WORKSPACE_MEMBER_FOREIGN_KEY`]) if the user is not
/// a member of the group's workspace.
pub async fn add(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    workspace_id: Uuid,
    user_id: Uuid,
    added_by: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/groups/members/add.sql",
        group_id,
        workspace_id,
        user_id,
        added_by,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Removes a member. Returns `false` if they were not one.
pub async fn remove(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!("queries/groups/members/remove.sql", group_id, user_id,)
        .execute(executor)
        .await?;
    Ok(result.rows_affected() == 1)
}

/// Members ordered by user id, after the cursor (one extra row fetched).
pub async fn list(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    page: PageRequest,
) -> Result<Vec<GroupMember>, sqlx::Error> {
    sqlx::query_file_as!(
        GroupMember,
        "queries/groups/members/list.sql",
        group_id,
        page.after,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}

/// Whether a team on the group holds the user.
pub async fn via_team(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!("queries/groups/members/via_team.sql", group_id, user_id)
        .fetch_one(executor)
        .await
}

/// Keeps the member, but only through their team. Returns `false` if they were not a direct
/// member.
pub async fn make_indirect(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/groups/members/make_indirect.sql",
        group_id,
        user_id
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}
