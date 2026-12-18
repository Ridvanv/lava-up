//! SQL for `task_assignees` and `task_tags`. No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

/// Foreign key that only lets members of the task's group be assigned.
pub const ASSIGNEE_GROUP_MEMBER_FOREIGN_KEY: &str = "task_assignees_group_member_fkey";
/// Foreign key that only allows tags of the task's own workspace.
pub const TAG_SAME_WORKSPACE_FOREIGN_KEY: &str = "task_tags_tag_fkey";

/// Assigns the user. Returns `false` if they already were assigned. Fails
/// with a foreign-key violation ([`ASSIGNEE_GROUP_MEMBER_FOREIGN_KEY`]) if
/// the user is not a member of the task's group.
pub async fn add_assignee(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    group_id: Uuid,
    user_id: Uuid,
    assigned_by: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/tasks/people/add_assignee.sql",
        task_id,
        group_id,
        user_id,
        assigned_by,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Returns `false` if the user was not assigned.
pub async fn remove_assignee(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!("queries/tasks/people/remove_assignee.sql", task_id, user_id,)
        .execute(executor)
        .await?;
    Ok(result.rows_affected() == 1)
}

/// Puts the tag on the task. Returns `false` if it already was.
pub async fn add_tag(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    workspace_id: Uuid,
    tag_id: Uuid,
    added_by: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/tasks/people/add_tag.sql",
        task_id,
        workspace_id,
        tag_id,
        added_by,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Takes the tag off the task. Returns `false` if it was not on it.
pub async fn remove_tag(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    tag_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!("queries/tasks/people/remove_tag.sql", task_id, tag_id,)
        .execute(executor)
        .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn count_tags(executor: impl PgExecutor<'_>, task_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/people/count_tags.sql", task_id,)
        .fetch_one(executor)
        .await
}
