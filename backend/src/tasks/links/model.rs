//! Task link domain types.

use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::tasks::model::StatusLabel;

/// Most links one task may have.
pub const MAX_LINKS_PER_TASK: i64 = 100;

/// Stored kinds. Stored as the `task_link_kind` Postgres enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "tasks.task_link_kind", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum LinkKind {
    /// The source must be done before the target.
    Blocks,
    RelatesTo,
}

/// A link as seen from one of its tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum LinkRelation {
    /// This task blocks the other one.
    Blocks,
    /// The other task blocks this one.
    BlockedBy,
    RelatesTo,
}

impl LinkRelation {
    /// The stored kind, and whether this task is the source.
    pub fn stored(self) -> (LinkKind, bool) {
        match self {
            Self::Blocks => (LinkKind::Blocks, true),
            Self::BlockedBy => (LinkKind::Blocks, false),
            Self::RelatesTo => (LinkKind::RelatesTo, true),
        }
    }

    pub fn seen_from(kind: LinkKind, is_source: bool) -> Self {
        match (kind, is_source) {
            (LinkKind::Blocks, true) => Self::Blocks,
            (LinkKind::Blocks, false) => Self::BlockedBy,
            (LinkKind::RelatesTo, _) => Self::RelatesTo,
        }
    }
}

/// A link of a task, with the other task's summary.
#[derive(Debug, Clone)]
pub struct TaskLink {
    pub id: Uuid,
    pub kind: LinkKind,
    /// The task the list is for is the link's source.
    pub is_source: bool,
    pub other_task_id: Uuid,
    pub other_key: String,
    pub other_title: String,
    pub other_group_id: Uuid,
    pub other_status: Json<StatusLabel>,
    pub other_archived_at: Option<OffsetDateTime>,
    pub created_at: OffsetDateTime,
}

/// A link between two tasks (the timeline's dependency list).
#[derive(Debug, Clone)]
pub struct LinkRow {
    pub id: Uuid,
    pub kind: LinkKind,
    pub source_task_id: Uuid,
    pub target_task_id: Uuid,
    pub created_at: OffsetDateTime,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relations_round_trip_through_the_stored_kind() {
        for relation in [
            LinkRelation::Blocks,
            LinkRelation::BlockedBy,
            LinkRelation::RelatesTo,
        ] {
            let (kind, is_source) = relation.stored();
            assert_eq!(LinkRelation::seen_from(kind, is_source), relation);
        }
        assert_eq!(
            LinkRelation::seen_from(LinkKind::RelatesTo, false),
            LinkRelation::RelatesTo
        );
    }
}
