//! The request body for putting a task into an epic.

use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    http::extract::present,
};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SetEpicRequest {
    /// An active epic of the task's group, or `null` to take the task out of
    /// its epic. Required.
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<Uuid>, required = true)]
    pub epic_id: Option<Option<Uuid>>,
}

impl SetEpicRequest {
    /// The epic, `None` for no epic. A missing `epic_id` is `422`, so an
    /// empty body never removes an epic by accident.
    pub fn into_epic_id(self) -> AppResult<Option<Uuid>> {
        self.epic_id
            .ok_or_else(|| AppError::field("epic_id", "is required; null removes the epic"))
    }
}
