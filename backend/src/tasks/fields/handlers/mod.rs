//! HTTP handlers for custom fields. Reading needs `work.view`; defining
//! fields and options needs `statuses.manage`; setting values needs
//! `tasks.update_assigned` (the service then applies the task's edit rule).

pub mod fields;
pub mod options;
pub mod space;
pub mod task_values;

use crate::{
    auth::{
        Authorized,
        require::{ManageStatuses, UpdateAssignedTasks, ViewWork},
        session::RequiredPermission,
    },
    pagination::Paginated,
    tasks::fields::{dto::FieldResponse, model::Field},
    workspaces::model::Viewer,
};

type Reader = Authorized<ViewWork>;
type Manager = Authorized<ManageStatuses>;
type Editor = Authorized<UpdateAssignedTasks>;

fn viewer<P: RequiredPermission>(caller: &Authorized<P>) -> Viewer {
    caller.viewer()
}

/// A group's fields as one complete page. A group has at most
/// [`crate::tasks::fields::model::MAX_FIELDS_PER_GROUP`] fields, so the list
/// is never split and `next_cursor` is always `null`.
fn complete_list(fields: Vec<Field>) -> Paginated<FieldResponse> {
    Paginated {
        items: fields.into_iter().map(Into::into).collect(),
        next_cursor: None,
    }
}
