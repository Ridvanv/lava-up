//! SQL for the planning list. No business rules here.

use sqlx::PgExecutor;
use time::Date;

use crate::sprints::model::SprintStatus;
use uuid::Uuid;

pub struct MemberRow {
    pub user_id: Uuid,
    pub display_name: String,
    pub weekly_capacity_minutes: i32,
    pub work_days: i16,
}

pub struct ItemRow {
    pub id: Uuid,
    pub planned_month: Option<Date>,
    pub estimate_minutes: i64,
    pub tracked_seconds: i64,
}

/// The workspace's planning group, if it has one (`None` also when the workspace is missing).
pub async fn group_of(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    Ok(
        sqlx::query_file_scalar!("queries/workspaces/planning/group_of.sql", workspace_id)
            .fetch_optional(executor)
            .await?
            .flatten(),
    )
}

/// Makes the group the workspace's planning list. `false` if it already had one.
pub async fn set_group(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    group_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/workspaces/planning/set_group.sql",
        workspace_id,
        group_id
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Keys and names of every group in the workspace, archived ones included.
pub async fn taken_keys(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<Vec<(String, String)>, sqlx::Error> {
    let rows = sqlx::query_file!("queries/workspaces/planning/taken_keys.sql", workspace_id)
        .fetch_all(executor)
        .await?;
    Ok(rows.into_iter().map(|row| (row.key, row.name)).collect())
}

pub async fn members(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<Vec<MemberRow>, sqlx::Error> {
    sqlx::query_file_as!(
        MemberRow,
        "queries/workspaces/planning/members.sql",
        workspace_id
    )
    .fetch_all(executor)
    .await
}

/// The planning list's top-level tasks; with `search` (lowercased) only those whose title, key,
/// sprint name or sprint project name contains it.
pub async fn items(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    search: Option<&str>,
) -> Result<Vec<ItemRow>, sqlx::Error> {
    sqlx::query_file_as!(
        ItemRow,
        "queries/workspaces/planning/items.sql",
        group_id,
        search
    )
    .fetch_all(executor)
    .await
}

/// Returns `false` if the user is not a member of the workspace.
pub async fn set_capacity(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    user_id: Uuid,
    minutes: i32,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/workspaces/planning/set_capacity.sql",
        workspace_id,
        user_id,
        minutes
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub struct TeamRow {
    pub id: Uuid,
    pub name: String,
    pub planning_group_id: Option<Uuid>,
}

/// The team space, if there is one (not archived).
pub async fn team(executor: impl PgExecutor<'_>) -> Result<Option<TeamRow>, sqlx::Error> {
    sqlx::query_file_as!(TeamRow, "queries/workspaces/planning/team.sql")
        .fetch_optional(executor)
        .await
}

/// Whether the workspace is the team space (`false` when it does not exist).
pub async fn is_team(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<bool, sqlx::Error> {
    Ok(
        sqlx::query_file_scalar!("queries/workspaces/planning/is_team.sql", workspace_id)
            .fetch_optional(executor)
            .await?
            .unwrap_or(false),
    )
}

pub async fn mark_team(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/workspaces/planning/mark_team.sql", workspace_id)
        .execute(executor)
        .await?;
    Ok(())
}

/// Adds every user who is not deactivated to the workspace.
pub async fn add_everyone(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    added_by: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/workspaces/planning/add_everyone.sql",
        workspace_id,
        added_by
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// Gives every sprint without a planning task one in the planning list. Returns how many.
pub async fn adopt_sprints(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    workspace_id: Uuid,
    actor_id: Option<Uuid>,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/workspaces/planning/adopt_sprints.sql",
        group_id,
        workspace_id,
        actor_id
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub struct PrepRow {
    pub id: Uuid,
    pub title: String,
    pub planned_sprint_id: Option<Uuid>,
    pub description: Option<String>,
}

/// A top-level, unarchived task of the planning list.
pub async fn prep_task(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    group_id: Uuid,
) -> Result<Option<PrepRow>, sqlx::Error> {
    sqlx::query_file_as!(
        PrepRow,
        "queries/workspaces/planning/prep_task.sql",
        task_id,
        group_id
    )
    .fetch_optional(executor)
    .await
}

/// Links the task to its sprint. `false` if it already had one.
pub async fn link_sprint(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    sprint_id: Uuid,
    start_date: Date,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/workspaces/planning/link_sprint.sql",
        task_id,
        sprint_id,
        start_date
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub struct SprintRow {
    pub task_id: Uuid,
    pub id: Uuid,
    pub name: String,
    pub status: SprintStatus,
    pub start_date: Date,
    pub end_date: Date,
    pub group_id: Uuid,
    pub group_name: String,
    pub workspace_id: Uuid,
    pub workspace_name: String,
}

/// The sprints behind the given planning tasks.
pub async fn sprints(
    executor: impl PgExecutor<'_>,
    task_ids: &[Uuid],
) -> Result<Vec<SprintRow>, sqlx::Error> {
    sqlx::query_file_as!(
        SprintRow,
        "queries/workspaces/planning/sprints.sql",
        task_ids
    )
    .fetch_all(executor)
    .await
}
