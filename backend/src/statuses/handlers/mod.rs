//! HTTP handlers for statuses. Reading needs `work.view`; changes need
//! `statuses.manage`. Which groups a caller can reach is decided by the service.

pub mod board;
pub mod space;
pub mod statuses;

use crate::{
    auth::{
        Authorized,
        require::{ManageStatuses, ViewWork},
    },
    pagination::Paginated,
    statuses::{dto::StatusResponse, model::Status},
};

type Reader = Authorized<ViewWork>;
type Manager = Authorized<ManageStatuses>;

/// A group's statuses as one complete page. A group has at most
/// [`crate::statuses::service::MAX_STATUSES_PER_GROUP`] statuses, so the list
/// is never split and `next_cursor` is always `null`.
fn complete_list(statuses: Vec<Status>) -> Paginated<StatusResponse> {
    Paginated {
        items: statuses.into_iter().map(Into::into).collect(),
        next_cursor: None,
    }
}
