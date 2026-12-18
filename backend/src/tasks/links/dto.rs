//! Request, query and response types for task links.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::model::{LinkKind, LinkRelation, LinkRow, TaskLink};
use crate::{
    error::AppResult,
    pagination::{self, PageRequest},
    tasks::dto::TaskStatusResponse,
};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateLinkRequest {
    /// The other task: one you can see, in the same workspace.
    pub task_id: Uuid,
    /// How this task relates to the other one.
    pub relation: LinkRelation,
}

/// A link of a task, seen from that task.
#[derive(Serialize, ToSchema)]
pub struct TaskLinkResponse {
    pub id: Uuid,
    pub relation: LinkRelation,
    pub task: LinkedTaskResponse,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

/// The other task of a link.
#[derive(Serialize, ToSchema)]
pub struct LinkedTaskResponse {
    pub id: Uuid,
    #[schema(example = "WEB-142")]
    pub key: String,
    pub title: String,
    pub group_id: Uuid,
    pub status: TaskStatusResponse,
    /// Set while the other task is archived.
    #[serde(with = "time::serde::rfc3339::option")]
    pub archived_at: Option<OffsetDateTime>,
}

impl From<TaskLink> for TaskLinkResponse {
    fn from(link: TaskLink) -> Self {
        let status = link.other_status.0;
        Self {
            id: link.id,
            relation: LinkRelation::seen_from(link.kind, link.is_source),
            task: LinkedTaskResponse {
                id: link.other_task_id,
                key: link.other_key,
                title: link.other_title,
                group_id: link.other_group_id,
                status: TaskStatusResponse {
                    id: status.id,
                    name: status.name,
                    color: status.color,
                    category: status.category,
                },
                archived_at: link.other_archived_at,
            },
            created_at: link.created_at,
        }
    }
}

/// A link between two tasks; for `blocks`, the source must be done first.
#[derive(Serialize, ToSchema)]
pub struct LinkResponse {
    pub id: Uuid,
    pub kind: LinkKind,
    pub source_task_id: Uuid,
    pub target_task_id: Uuid,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

impl From<LinkRow> for LinkResponse {
    fn from(link: LinkRow) -> Self {
        Self {
            id: link.id,
            kind: link.kind,
            source_task_id: link.source_task_id,
            target_task_id: link.target_task_id,
            created_at: link.created_at,
        }
    }
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct GroupLinksQuery {
    /// Only links of this kind (`blocks` for timeline dependencies).
    pub kind: Option<LinkKind>,
    /// Page size, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from the previous page.
    pub cursor: Option<String>,
}

impl GroupLinksQuery {
    pub fn into_parts(self) -> AppResult<(Option<LinkKind>, PageRequest)> {
        Ok((
            self.kind,
            pagination::page(self.limit, self.cursor.as_deref())?,
        ))
    }
}
