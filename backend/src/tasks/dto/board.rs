//! Query parameters and the response of the board.

use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::TaskResponse;
use crate::{
    error::AppResult,
    pagination::{Paginated, SortedPageRequest},
    progress::ProgressResponse,
    statuses::dto::StatusResponse,
    tasks::{
        filter::SprintFilter,
        model::TaskKind,
        order::{TaskOrder, TaskSort},
        repository::board::BoardFilter,
        service::{Board, BoardColumn},
    },
    validation::Validator,
};

/// Which tasks the board shows (non-archived tasks of the group).
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct BoardQuery {
    /// Only tasks in this sprint (the sprint board).
    pub sprint_id: Option<Uuid>,
    /// Only tasks in no sprint (cannot be combined with `sprint_id`).
    pub backlog: Option<bool>,
    pub epic_id: Option<Uuid>,
    pub assignee_id: Option<Uuid>,
    pub tag_id: Option<Uuid>,
    pub kind: Option<TaskKind>,
    /// Show subtasks as cards too (default: only top-level tasks).
    pub include_subtasks: Option<bool>,
    /// Cards per column, 1 to 100, default 50.
    pub limit: Option<i64>,
}

impl BoardQuery {
    pub fn into_parts(self) -> AppResult<(BoardFilter, SortedPageRequest)> {
        let mut validator = Validator::default();
        let sprint = match (self.sprint_id, self.backlog.unwrap_or(false)) {
            (Some(_), true) => {
                validator.check("backlog", Err("cannot be combined with sprint_id".into()))
            }
            (Some(sprint_id), false) => Some(SprintFilter::Of(sprint_id)),
            (None, true) => Some(SprintFilter::Backlog),
            (None, false) => Some(SprintFilter::Any),
        };
        let page = SortedPageRequest::parse(
            self.limit,
            None,
            TaskOrder::by(TaskSort::Position).tag(),
            &mut validator,
        );
        let (Some(sprint), Some(page)) = (sprint, page) else {
            return Err(validator.into_error());
        };
        let filter = BoardFilter {
            sprint,
            epic_id: self.epic_id,
            assignee_id: self.assignee_id,
            tag_id: self.tag_id,
            kind: self.kind,
            include_subtasks: self.include_subtasks.unwrap_or(false),
        };
        Ok((filter, page))
    }
}

/// A group's tasks in one column per status, with totals and progress.
#[derive(Serialize, ToSchema)]
pub struct BoardResponse {
    /// The group's active statuses in board order, then any archived status
    /// that tasks on the board still have.
    pub columns: Vec<BoardColumnResponse>,
    /// Of every task on the board (not only the cards returned).
    pub progress: ProgressResponse,
}

#[derive(Serialize, ToSchema)]
pub struct BoardColumnResponse {
    pub status: StatusResponse,
    /// All matching tasks in the column, and their story points.
    pub task_count: i64,
    pub points: i64,
    /// The first cards by position.
    pub items: Vec<TaskResponse>,
    /// More cards: `GET /groups/{id}/tasks` with `status_id` set to this
    /// column, the same filters (`top_level=true` unless `include_subtasks`),
    /// `sort=position` and this cursor. `null` when all cards are here.
    pub next_cursor: Option<String>,
}

impl BoardResponse {
    pub async fn from_board(
        tasks: &crate::tasks::TaskService,
        board: Board,
        page: SortedPageRequest,
        group_id: Uuid,
    ) -> AppResult<Self> {
        let order = TaskOrder::by(TaskSort::Position);
        let mut columns = Vec::with_capacity(board.columns.len());
        for column in board.columns {
            columns.push(
                BoardColumnResponse::from_column(tasks, column, page, order, group_id).await?,
            );
        }
        Ok(Self {
            columns,
            progress: board.progress.into(),
        })
    }
}

impl BoardColumnResponse {
    async fn from_column(
        tasks: &crate::tasks::TaskService,
        column: BoardColumn,
        page: SortedPageRequest,
        order: TaskOrder,
        group_id: Uuid,
    ) -> AppResult<Self> {
        let cards: Paginated<TaskResponse> =
            Paginated::from_sorted_rows(column.tasks, page, |task| order.cursor_of(task));
        let items = tasks
            .task_responses_in_group_items(cards.items, Some(group_id))
            .await?;
        Ok(Self {
            status: column.status.into(),
            task_count: column.task_count,
            points: column.points,
            items,
            next_cursor: cards.next_cursor,
        })
    }
}
