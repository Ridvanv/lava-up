//! SQL that plans tasks: moving them between sprints and the backlog, and
//! into epics. No business rules here.
//!
//! Only top-level tasks are changed explicitly: the database gives every
//! subtask its parent's sprint and epic (`tasks_follow_parent_plan`).

use sqlx::PgExecutor;
use uuid::Uuid;

/// What decides whether a task may be planned, read in one query for many.
#[derive(Debug, Clone)]
pub struct PlanningState {
    pub id: Uuid,
    pub group_id: Uuid,
    pub is_subtask: bool,
    pub is_archived: bool,
    pub sprint_id: Option<Uuid>,
    /// Its sprint is completed (its record is closed).
    pub in_completed_sprint: bool,
}

/// The planning state of the tasks that exist among `task_ids`.
pub async fn states(
    executor: impl PgExecutor<'_>,
    task_ids: &[Uuid],
) -> Result<Vec<PlanningState>, sqlx::Error> {
    sqlx::query_file_as!(PlanningState, "queries/tasks/planning/states.sql", task_ids,)
        .fetch_all(executor)
        .await
}

/// Whether the task is in a completed sprint (so nothing may join it there).
pub async fn in_completed_sprint(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/planning/in_completed_sprint.sql", task_id,)
        .fetch_one(executor)
        .await
}

/// The sprint's top-level, non-archived tasks whose status is not finished
/// (category `not_started` or `active`), in creation order.
pub async fn unfinished_top_level(
    executor: impl PgExecutor<'_>,
    sprint_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_file_scalar!("queries/tasks/planning/unfinished_top_level.sql", sprint_id,)
        .fetch_all(executor)
        .await
}

/// Records `sprint_changed` (`{from, to}`, `from` being each task's current
/// sprint) for the top-level tasks and, marked `with_parent`, for every task
/// of their subtrees. Call before [`move_top_level`]. Returns how many tasks
/// were recorded.
pub async fn record_sprint_moves(
    executor: impl PgExecutor<'_>,
    task_ids: &[Uuid],
    to_sprint_id: Option<Uuid>,
    actor_id: Option<Uuid>,
    automation_id: Option<Uuid>,
    chain_depth: i32,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query_file!(
        "queries/tasks/planning/record_sprint_moves.sql",
        task_ids,
        actor_id,
        to_sprint_id,
        automation_id,
        chain_depth,
    )
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

/// Puts the top-level tasks into `sprint_id` (`None`: the backlog); their
/// subtasks follow.
pub async fn move_top_level(
    executor: impl PgExecutor<'_>,
    task_ids: &[Uuid],
    sprint_id: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/planning/move_top_level.sql",
        task_ids,
        sprint_id,
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// Records `epic_changed` (`{from, to}`) for the top-level task and, marked
/// `with_parent`, for every task of its subtree, then puts it into
/// `epic_id` (`None`: no epic); its subtasks follow.
pub async fn set_epic(
    executor: impl PgExecutor<'_>,
    task_id: Uuid,
    epic_id: Option<Uuid>,
    actor_id: Option<Uuid>,
    automation_id: Option<Uuid>,
    chain_depth: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/tasks/planning/set_epic.sql",
        task_id,
        epic_id,
        actor_id,
        automation_id,
        chain_depth,
    )
    .execute(executor)
    .await?;
    Ok(())
}

/// Whether an epic may take tasks of a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EpicAvailability {
    /// No such epic in this group.
    Missing,
    Archived,
    Open,
}

/// Whether `epic_id` is an epic of the group, and whether it is archived.
pub async fn epic_availability(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    epic_id: Uuid,
) -> Result<EpicAvailability, sqlx::Error> {
    let archived = sqlx::query_file_scalar!(
        "queries/tasks/planning/epic_availability.sql",
        epic_id,
        group_id,
    )
    .fetch_optional(executor)
    .await?;
    Ok(match archived {
        None => EpicAvailability::Missing,
        Some(true) => EpicAvailability::Archived,
        Some(false) => EpicAvailability::Open,
    })
}
