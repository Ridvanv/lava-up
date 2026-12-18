//! SQL for `task_watchers`. No business rules here.

use sqlx::PgExecutor;
use time::OffsetDateTime;
use uuid::Uuid;

/// Foreign key that only lets members of the task's group watch it.
pub const WATCHER_GROUP_MEMBER_FOREIGN_KEY: &str = "task_watchers_group_member_fkey";

/// Someone following a task.
#[derive(Debug, Clone)]
pub struct Watcher {
    pub user_id: Uuid,
    pub display_name: String,
    pub added_at: OffsetDateTime,
}

/// Starts watching. Returns `false` if already watching. Fails with a
/// foreign-key violation ([`WATCHER_GROUP_MEMBER_FOREIGN_KEY`]) for someone
/// outside the task's group.
pub async fn add(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    group_id: Uuid,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!("queries/tasks/watchers/add.sql", task_id, group_id, user_id,)
        .execute(executor)
        .await?;
    Ok(result.rows_affected() == 1)
}

/// Starts watching if the user is a member of the group (automatic watching
/// of creators, assignees and commenters; admins outside the group are
/// skipped). Watching already changes nothing.
pub async fn add_if_member(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    group_id: Uuid,
    user_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/watchers/add_if_member.sql",
        task_id,
        group_id,
        user_id,
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// Returns `false` if the user was not watching.
pub async fn remove(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!("queries/tasks/watchers/remove.sql", task_id, user_id,)
        .execute(executor)
        .await?;
    Ok(result.rows_affected() == 1)
}

/// The task's watchers, alphabetical by display name.
pub async fn list(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<Vec<Watcher>, sqlx::Error> {
    sqlx::query_file_as!(Watcher, "queries/tasks/watchers/list.sql", task_id,)
        .fetch_all(executor)
        .await
}
