//! Request and response bodies for the epics API.

mod requests;
mod response;

pub use requests::{CreateEpicRequest, ListEpicsQuery, UpdateEpicRequest};
pub use response::EpicResponse;
