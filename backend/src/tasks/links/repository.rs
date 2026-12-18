//! SQL for `task_links`. No business rules here.
//!
//! "Visible" below means the same as for every task: any group when
//! `sees_all` (admins), otherwise active groups of active workspaces the
//! user is a member of.

use sqlx::{PgExecutor, types::Json};
use uuid::Uuid;

use super::model::{LinkKind, LinkRow, TaskLink};
use crate::{pagination::PageRequest, tasks::model::StatusLabel};

/// Unique index: one link of a kind per pair of tasks, either direction.
pub const PAIR_UNIQUE_INDEX: &str = "task_links_pair_key";

/// The task's links whose other task the user can see, oldest first.
pub async fn of_task(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    user_id: Uuid,
    sees_all: bool,
) -> Result<Vec<TaskLink>, sqlx::Error> {
    sqlx::query_file_as!(
        TaskLink,
        "queries/tasks/links/of_task.sql",
        task_id,
        user_id,
        sees_all,
    )
    .fetch_all(executor)
    .await
}

/// Links touching the group's tasks (on either end) whose two tasks the
/// user can see, optionally of one kind, in creation order after the cursor.
pub async fn of_group(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    kind: Option<LinkKind>,
    user_id: Uuid,
    sees_all: bool,
    page: PageRequest,
) -> Result<Vec<LinkRow>, sqlx::Error> {
    sqlx::query_file_as!(
        LinkRow,
        "queries/tasks/links/of_group.sql",
        group_id,
        kind as Option<LinkKind>,
        user_id,
        sees_all,
        page.after,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}

/// The link's tasks and kind, if it exists.
pub async fn find(executor: impl PgExecutor<'_>, id: Uuid) -> Result<Option<LinkRow>, sqlx::Error> {
    sqlx::query_file_as!(LinkRow, "queries/tasks/links/find.sql", id)
        .fetch_optional(executor)
        .await
}

/// Fails with a unique violation ([`PAIR_UNIQUE_INDEX`]) if the two tasks
/// already have a link of this kind, in either direction.
pub async fn insert(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    source_task_id: Uuid,
    target_task_id: Uuid,
    kind: LinkKind,
    created_by: Uuid,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/links/insert.sql",
        workspace_id,
        source_task_id,
        target_task_id,
        kind as LinkKind,
        created_by,
    )
    .fetch_one(executor)
    .await
}

pub async fn delete(executor: impl PgExecutor<'_>, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/tasks/links/delete.sql", id)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn count_of_task(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/links/count_of_task.sql", task_id)
        .fetch_one(executor)
        .await
}
