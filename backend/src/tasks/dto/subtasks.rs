//! Query parameters of a task's subtask list.

use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use crate::{
    error::{AppError, AppResult},
    pagination::SortedPageRequest,
    tasks::order::{TaskOrder, TaskSort},
};

/// Paging of a task's subtasks.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct SubtasksQuery {
    /// `children` (default): direct subtasks only. `all`: the whole subtree at
    /// any depth; rebuild the tree from `parent_task_id` and `depth`.
    pub depth: Option<SubtaskDepth>,
    /// List archived subtasks instead.
    pub archived: Option<bool>,
    /// Default `position`.
    pub sort: Option<TaskSort>,
    /// Page size, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from the previous page (of the same sort).
    pub cursor: Option<String>,
}

/// How much of a task's subtree to list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SubtaskDepth {
    /// Direct subtasks only.
    #[default]
    Children,
    /// Every descendant, at any depth.
    All,
}

impl SubtasksQuery {
    /// The order, and the page of that order. Custom field sorts are only
    /// available on a group's task list (`422`).
    pub fn into_page(self) -> AppResult<(TaskOrder, SortedPageRequest)> {
        let sort = self.sort.unwrap_or(TaskSort::Position);
        if sort == TaskSort::Field {
            return Err(AppError::field(
                "sort",
                "custom field sorts are only available on a group's task list",
            ));
        }
        let page = SortedPageRequest::from_query(self.limit, self.cursor.as_deref(), sort.tag())?;
        Ok((TaskOrder::by(sort), page))
    }
}
