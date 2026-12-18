//! Query parameters of "my tasks".

use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use super::queries::{ListTasksQuery, TaskListRequest};
use crate::{
    error::{AppError, AppResult},
    tasks::{model::TaskPriority, order::TaskSort},
};

/// Filters of "my tasks" (the caller's assigned tasks in every group).
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct MyTasksQuery {
    pub status_id: Option<Uuid>,
    pub priority: Option<TaskPriority>,
    pub tag_id: Option<Uuid>,
    pub start_from: Option<String>,
    pub start_to: Option<String>,
    pub due_from: Option<String>,
    pub due_to: Option<String>,
    /// Calendar window (both or neither); see the group task list.
    pub window_from: Option<String>,
    pub window_to: Option<String>,
    /// Only tasks without a parent.
    pub top_level: Option<bool>,
    /// List archived tasks instead.
    pub archived: Option<bool>,
    /// Default `due_date`.
    pub sort: Option<TaskSort>,
    /// Page size, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from the previous page (of the same sort).
    pub cursor: Option<String>,
}

impl MyTasksQuery {
    pub fn into_request(self) -> AppResult<TaskListRequest> {
        let sort = self.sort.unwrap_or(TaskSort::DueDate);
        if sort == TaskSort::Field {
            return Err(AppError::field(
                "sort",
                "custom field sorts are only available on a group's task list",
            ));
        }
        ListTasksQuery {
            status_id: self.status_id,
            assignee_id: None,
            kind: None,
            priority: self.priority,
            tag_id: self.tag_id,
            start_from: self.start_from,
            start_to: self.start_to,
            due_from: self.due_from,
            due_to: self.due_to,
            window_from: self.window_from,
            window_to: self.window_to,
            parent_task_id: None,
            top_level: self.top_level,
            sprint_id: None,
            backlog: None,
            epic_id: None,
            q: None,
            archived: self.archived,
            field_id: None,
            field_value: None,
            sort: Some(sort),
            sort_field_id: None,
            limit: self.limit,
            cursor: self.cursor,
        }
        .into_request()
    }
}
