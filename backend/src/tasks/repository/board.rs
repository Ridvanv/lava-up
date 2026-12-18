//! The board query: a group's tasks ranked within their status column, with
//! each column's totals, in one statement. No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::tasks::filter::SprintFilter;

/// Which of a group's non-archived tasks the board shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoardFilter {
    pub sprint: SprintFilter,
    pub epic_id: Option<Uuid>,
    pub assignee_id: Option<Uuid>,
    pub tag_id: Option<Uuid>,
    pub kind: Option<crate::tasks::model::TaskKind>,
    /// Show subtasks as cards too; otherwise only top-level tasks.
    pub include_subtasks: bool,
}

/// A task's place on the board and its column's totals.
#[derive(Debug, Clone, Copy)]
pub struct BoardEntry {
    pub id: Uuid,
    pub status_id: Uuid,
    /// All matching tasks in the column, and their story points.
    pub column_tasks: i64,
    pub column_points: i64,
}

/// The first `per_column` tasks of each status column (by position, then
/// creation), with every column's task count and points. Columns without
/// tasks have no rows.
pub async fn entries(
    executor: impl PgExecutor<'_>,
    group_id: Uuid,
    filter: BoardFilter,
    per_column: i64,
) -> Result<Vec<BoardEntry>, sqlx::Error> {
    let (sprint_id, backlog_only) = match filter.sprint {
        SprintFilter::Any => (None, false),
        SprintFilter::Backlog => (None, true),
        SprintFilter::Of(sprint_id) => (Some(sprint_id), false),
    };
    sqlx::query_file_as!(
        BoardEntry,
        "queries/tasks/board/entries.sql",
        group_id,
        filter.include_subtasks,
        sprint_id,
        backlog_only,
        filter.epic_id,
        filter.assignee_id,
        filter.tag_id,
        filter.kind as Option<crate::tasks::model::TaskKind>,
        per_column,
    )
    .fetch_all(executor)
    .await
}
