//! Query parameters of the task lists, parsed into filters, a sort and a page.

use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use super::dates::{date_range, date_window};
use crate::{
    error::AppResult,
    pagination::SortedPageRequest,
    tasks::{
        filter::{ParentFilter, RequestedFieldFilter, SprintFilter, TaskFilter},
        model::{TaskKind, TaskPriority},
        order::{TaskOrder, TaskSort},
        values::TaskSearch,
    },
    validation::Validator,
};

/// A validated list request.
pub struct TaskListRequest {
    pub filter: TaskFilter,
    /// Resolved against the group's fields by the service.
    pub field_filter: Option<RequestedFieldFilter>,
    pub order: TaskOrder,
    pub page: SortedPageRequest,
}

/// Filters of a group's task list. Dates are `YYYY-MM-DD`, ranges inclusive.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListTasksQuery {
    pub status_id: Option<Uuid>,
    /// Only tasks assigned to this user.
    pub assignee_id: Option<Uuid>,
    pub kind: Option<TaskKind>,
    pub priority: Option<TaskPriority>,
    pub tag_id: Option<Uuid>,
    pub start_from: Option<String>,
    pub start_to: Option<String>,
    pub due_from: Option<String>,
    pub due_to: Option<String>,
    /// Calendar and timeline window (`YYYY-MM-DD`, both or neither): only
    /// tasks whose start–due span overlaps it. A task with one date spans
    /// that day; undated tasks are left out.
    pub window_from: Option<String>,
    pub window_to: Option<String>,
    /// Only subtasks of this task.
    pub parent_task_id: Option<Uuid>,
    /// Only tasks without a parent (cannot be combined with `parent_task_id`).
    pub top_level: Option<bool>,
    /// Only tasks in this sprint.
    pub sprint_id: Option<Uuid>,
    /// Only tasks in no sprint: the group's backlog (cannot be combined with
    /// `sprint_id`). With `top_level=true` and the default sort, this is the
    /// backlog in its manual order.
    pub backlog: Option<bool>,
    /// Only tasks of this epic.
    pub epic_id: Option<Uuid>,
    /// Only tasks whose title or key contains this text, ignoring case.
    pub q: Option<String>,
    /// List archived tasks instead.
    pub archived: Option<bool>,
    /// Only tasks with a value for this custom field of the group.
    pub field_id: Option<Uuid>,
    /// With `field_id`: only tasks whose value equals this (text ignoring
    /// case; dates `YYYY-MM-DD`; checkbox `true`/`false`; dropdown, user and
    /// labels: an option or user id, labels matching any chosen option).
    pub field_value: Option<String>,
    /// Default `position`. `field` sorts by `sort_field_id`.
    pub sort: Option<TaskSort>,
    /// With `sort=field`: a number, date, checkbox or dropdown field of the group.
    pub sort_field_id: Option<Uuid>,
    /// Page size, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from the previous page (of the same sort).
    pub cursor: Option<String>,
}

impl ListTasksQuery {
    pub fn into_request(self) -> AppResult<TaskListRequest> {
        let mut validator = Validator::default();
        let parent = match (self.parent_task_id, self.top_level.unwrap_or(false)) {
            (Some(_), true) => validator.check(
                "top_level",
                Err("cannot be combined with parent_task_id".into()),
            ),
            (Some(parent_id), false) => Some(ParentFilter::Of(parent_id)),
            (None, true) => Some(ParentFilter::TopLevel),
            (None, false) => Some(ParentFilter::Any),
        };
        let sprint = match (self.sprint_id, self.backlog.unwrap_or(false)) {
            (Some(_), true) => {
                validator.check("backlog", Err("cannot be combined with sprint_id".into()))
            }
            (Some(sprint_id), false) => Some(SprintFilter::Of(sprint_id)),
            (None, true) => Some(SprintFilter::Backlog),
            (None, false) => Some(SprintFilter::Any),
        };
        let search = self.q.as_deref().map_or(Some(None), |raw| {
            validator.check("q", TaskSearch::parse(raw))
        });
        let start = date_range(
            &mut validator,
            ("start_from", self.start_from.as_deref()),
            ("start_to", self.start_to.as_deref()),
        );
        let due = date_range(
            &mut validator,
            ("due_from", self.due_from.as_deref()),
            ("due_to", self.due_to.as_deref()),
        );
        let window = date_window(
            &mut validator,
            self.window_from.as_deref(),
            self.window_to.as_deref(),
        );
        let sort = self.sort.unwrap_or(TaskSort::Position);
        let order = match (sort, self.sort_field_id) {
            (TaskSort::Field, Some(field_id)) => Some(TaskOrder {
                sort,
                field_id: Some(field_id),
            }),
            (TaskSort::Field, None) => validator.check(
                "sort_field_id",
                Err("is required when sort is field".into()),
            ),
            (_, Some(_)) => {
                validator.check("sort_field_id", Err("is only used with sort=field".into()))
            }
            (_, None) => Some(TaskOrder::by(sort)),
        };
        let field_filter = match (self.field_id, self.field_value) {
            (Some(field_id), value) => Some(Some(RequestedFieldFilter { field_id, value })),
            (None, Some(_)) => validator.check("field_value", Err("needs field_id".into())),
            (None, None) => Some(None),
        };
        let page = SortedPageRequest::parse(
            self.limit,
            self.cursor.as_deref(),
            sort.tag(),
            &mut validator,
        );
        let (Some(parent), Some(sprint), Some(search), Some(start), Some(due)) =
            (parent, sprint, search, start, due)
        else {
            return Err(validator.into_error());
        };
        let (Some(window), Some(order), Some(field_filter), Some(page)) =
            (window, order, field_filter, page)
        else {
            return Err(validator.into_error());
        };
        let filter = TaskFilter {
            status_id: self.status_id,
            assignee_id: self.assignee_id,
            kind: self.kind,
            priority: self.priority,
            tag_id: self.tag_id,
            start,
            due,
            window,
            parent,
            sprint,
            epic_id: self.epic_id,
            search,
            archived: self.archived.unwrap_or(false),
            field: None,
        };
        Ok(TaskListRequest {
            filter,
            field_filter,
            order,
            page,
        })
    }
}
