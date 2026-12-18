//! The task list query (group lists, subtasks, "my tasks"). No business rules
//! here.

use sqlx::{PgExecutor, types::Json};
use uuid::Uuid;

use crate::{
    pagination::SortedPageRequest,
    tasks::{
        fields::value::FieldFilterValue,
        filter::{ParentFilter, SprintFilter, TaskFilter},
        model::{AssigneeLabel, StatusLabel, Task, TaskFieldValue, TaskKind, TaskPriority},
        order::TaskOrder,
        values::TaskSearch,
    },
    workspaces::tags::model::TagLabel,
};

/// Which tasks a list may contain at all.
#[derive(Debug, Clone, Copy)]
pub struct ListScope {
    /// Only tasks of this group; `None` for every group.
    pub group_id: Option<Uuid>,
    /// Who is looking. Tasks of groups they cannot see are never listed.
    pub user_id: Uuid,
    /// Sees every group (admins); otherwise only active groups of active
    /// workspaces they are a member of.
    pub sees_all: bool,
    /// Include manager-only custom fields in payload/filter/sort.
    pub include_manager_fields: bool,
}

/// One page of tasks in `(sort value, id)` order. The sort value expression
/// must match `TaskOrder::value_of`.
pub async fn list(
    executor: impl PgExecutor<'_>,
    scope: ListScope,
    filter: &TaskFilter,
    order: TaskOrder,
    page: SortedPageRequest,
) -> Result<Vec<Task>, sqlx::Error> {
    let (parent_task_id, top_level, ancestor_id) = match filter.parent {
        ParentFilter::Any => (None, false, None),
        ParentFilter::TopLevel => (None, true, None),
        ParentFilter::Of(parent_id) => (Some(parent_id), false, None),
        ParentFilter::DescendantsOf(ancestor_id) => (None, false, Some(ancestor_id)),
    };
    let (sprint_id, backlog_only) = match filter.sprint {
        SprintFilter::Any => (None, false),
        SprintFilter::Backlog => (None, true),
        SprintFilter::Of(sprint_id) => (Some(sprint_id), false),
    };
    let field_filter_id = filter.field.as_ref().map(|field| field.field_id);
    let (field_match_key, field_label_option) =
        match filter.field.as_ref().and_then(|field| field.value.as_ref()) {
            Some(FieldFilterValue::MatchKey(key)) => (Some(key.as_str()), None),
            Some(FieldFilterValue::LabelOption(option_id)) => (None, Some(*option_id)),
            None => (None, None),
        };
    sqlx::query_file_as!(
        Task,
        "queries/tasks/listing/list.sql",
        order.sort.as_str(),
        scope.group_id,
        scope.user_id,
        scope.sees_all,
        filter.archived,
        filter.status_id,
        filter.assignee_id,
        filter.kind as Option<TaskKind>,
        filter.priority as Option<TaskPriority>,
        filter.tag_id,
        filter.start.from,
        filter.start.to,
        filter.due.from,
        filter.due.to,
        parent_task_id,
        top_level,
        page.after.map(|cursor| cursor.value),
        page.after.map(|cursor| cursor.id),
        page.fetch_limit(),
        ancestor_id,
        order.field_id,
        field_filter_id,
        field_match_key,
        field_label_option,
        sprint_id,
        backlog_only,
        filter.epic_id,
        filter.search.as_ref().map(TaskSearch::as_str),
        filter.window.map(|window| window.from),
        filter.window.map(|window| window.to),
        scope.include_manager_fields,
    )
    .fetch_all(executor)
    .await
}
