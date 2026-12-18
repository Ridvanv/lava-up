//! Reading, creating and changing rows of `tasks`. No business rules here.
//!
//! A task is always loaded with its key, status, assignees, tags and subtask
//! count in the same query, so lists never run a query per task.

use sqlx::{PgExecutor, types::Json};
use time::Date;
use uuid::Uuid;

use crate::{
    tasks::model::{AssigneeLabel, StatusLabel, Task, TaskFieldValue, TaskKind, TaskPriority},
    workspaces::tags::model::TagLabel,
};

pub async fn find(executor: impl PgExecutor<'_>, id: Uuid) -> Result<Option<Task>, sqlx::Error> {
    find_with_visibility(executor, id, false).await
}

pub async fn find_with_visibility(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    include_manager_fields: bool,
) -> Result<Option<Task>, sqlx::Error> {
    Ok(
        find_many_with_visibility(executor, &[id], include_manager_fields)
            .await?
            .pop(),
    )
}

pub async fn find_many(
    executor: impl PgExecutor<'_>,
    ids: &[Uuid],
) -> Result<Vec<Task>, sqlx::Error> {
    find_many_with_visibility(executor, ids, false).await
}

/// The tasks among `ids` that exist, in no particular order.
pub async fn find_many_with_visibility(
    executor: impl PgExecutor<'_>,
    ids: &[Uuid],
    include_manager_fields: bool,
) -> Result<Vec<Task>, sqlx::Error> {
    sqlx::query_file_as!(
        Task,
        "queries/tasks/tasks/find_many_with_visibility.sql",
        ids,
        include_manager_fields,
    )
    .fetch_all(executor)
    .await
}

/// The task with this key (`group_key`-`number`) in a workspace.
pub async fn find_by_key(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    group_key: &str,
    number: i32,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/tasks/find_by_key.sql",
        workspace_id,
        group_key,
        number,
    )
    .fetch_optional(executor)
    .await
}

/// The group a task belongs to (tasks never change group).
pub async fn group_of(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/tasks/group_of.sql", id)
        .fetch_optional(executor)
        .await
}

/// Hands out the group's next task number. Atomic: the counter row stays
/// locked until the transaction ends.
pub async fn next_number(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
) -> Result<i32, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/tasks/next_number.sql", group_id,)
        .fetch_one(executor)
        .await
}

/// A new row of `tasks`.
pub struct NewTask<'a> {
    pub group_id: Uuid,
    pub workspace_id: Uuid,
    pub number: i32,
    pub parent_task_id: Option<Uuid>,
    pub title: &'a str,
    pub description: Option<&'a str>,
    pub kind: TaskKind,
    pub status_id: Uuid,
    pub priority: Option<TaskPriority>,
    pub story_points: Option<i32>,
    pub start_date: Option<Date>,
    pub due_date: Option<Date>,
    pub position: i64,
    pub created_by: Option<Uuid>,
}

pub async fn insert(
    executor: impl PgExecutor<'_>,
    task: &NewTask<'_>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/tasks/tasks/insert.sql",
        task.group_id,
        task.workspace_id,
        task.number,
        task.parent_task_id,
        task.title,
        task.description,
        task.kind as TaskKind,
        task.status_id,
        task.priority as Option<TaskPriority>,
        task.start_date,
        task.due_date,
        task.position,
        task.created_by,
        task.story_points,
    )
    .fetch_one(executor)
    .await
}
