//! HTTP handlers for checklists. Reading needs `work.view`; changes need
//! `tasks.update_assigned` (the service then requires `tasks.manage`, an
//! assignment to the task, or, for one item, being its assignee).

pub mod checklists;
pub mod items;

use crate::{
    auth::{
        Authorized,
        require::{UpdateAssignedTasks, ViewWork},
    },
    pagination::Paginated,
    tasks::checklists::{dto::ChecklistResponse, model::ChecklistWithItems},
};

type Reader = Authorized<ViewWork>;
type Editor = Authorized<UpdateAssignedTasks>;

/// A task's checklists as one complete page. A task has at most
/// [`crate::tasks::checklists::model::MAX_CHECKLISTS_PER_TASK`] checklists, so
/// the list is never split and `next_cursor` is always `null`.
fn complete_list(rows: Vec<ChecklistWithItems>) -> Paginated<ChecklistResponse> {
    Paginated {
        items: rows.into_iter().map(Into::into).collect(),
        next_cursor: None,
    }
}
