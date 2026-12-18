//! HTTP handlers for tasks. Reading needs `work.view`; creating, ordering,
//! assigning and archiving need `tasks.manage`; editing fields and tags needs
//! `tasks.update_assigned` (the service then requires `tasks.manage` or an
//! assignment); putting a task into an epic needs `backlog.manage`; deleting
//! needs `tasks.delete`. Which groups a caller can
//! reach is decided by the service.

pub mod board;
pub mod changes;
pub mod collaboration;
pub mod lists;
pub mod planning;
pub mod tasks;

use crate::{
    auth::{
        Authorized,
        require::{DeleteTasks, ManageTasks, UpdateAssignedTasks, ViewWork},
        session::RequiredPermission,
    },
    pagination::{Paginated, SortedPageRequest},
    tasks::{dto::TaskResponse, model::Task, order::TaskOrder, service::TaskEditor},
    workspaces::model::Viewer,
};

type Reader = Authorized<ViewWork>;
type Manager = Authorized<ManageTasks>;
type Editor = Authorized<UpdateAssignedTasks>;
type Deleter = Authorized<DeleteTasks>;

fn viewer<P: RequiredPermission>(caller: &Authorized<P>) -> Viewer {
    caller.viewer()
}

fn editor(caller: &Editor) -> TaskEditor {
    TaskEditor::of(&caller.session)
}

/// One page of a sorted task list, converting to responses with linked groups.
async fn page_of_tasks(
    tasks: &crate::tasks::TaskService,
    rows: Vec<Task>,
    page: SortedPageRequest,
    order: TaskOrder,
    context_group: Option<uuid::Uuid>,
) -> crate::error::AppResult<Paginated<TaskResponse>> {
    let mut out = Paginated::from_sorted_rows(rows, page, |task| order.cursor_of(task));
    out.items = tasks
        .task_responses_in_group_items(out.items, context_group)
        .await?;
    Ok(out)
}
