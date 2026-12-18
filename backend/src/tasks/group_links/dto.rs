use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::model::TaskGroupLink;

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateTaskGroupLinkRequest {
    pub group_id: Uuid,
}

#[derive(Serialize, ToSchema)]
pub struct TaskGroupLinkResponse {
    pub task_id: Uuid,
    pub group_id: Uuid,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

impl From<TaskGroupLink> for TaskGroupLinkResponse {
    fn from(v: TaskGroupLink) -> Self {
        Self {
            task_id: v.task_id,
            group_id: v.group_id,
            created_at: v.created_at,
        }
    }
}
