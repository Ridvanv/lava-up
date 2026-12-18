//! Status domain types.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

/// Fixed status categories. They drive progress and reporting, so their
/// behaviour never depends on a status's name. Stored as the
/// `status_category` Postgres enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "workspaces.status_category", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum StatusCategory {
    NotStarted,
    Active,
    Completed,
    /// Excluded from progress: progress = completed ÷ (all − cancelled).
    Cancelled,
}

/// One step of a group's workflow (a board column). Serializable so a
/// group's list can be cached.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Status {
    pub id: Uuid,
    pub group_id: Uuid,
    pub name: String,
    /// Lowercase `#rrggbb`.
    pub color: String,
    pub category: StatusCategory,
    /// Order within the group, 1 first.
    pub position: i32,
    /// The status new tasks get. Exactly one per group.
    pub is_default: bool,
    /// Moving a task into this status needs a note on the work done.
    #[serde(default)]
    pub requires_note: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    /// Set while archived; archived statuses cannot be given to tasks.
    #[serde(with = "time::serde::rfc3339::option")]
    pub archived_at: Option<OffsetDateTime>,
}

impl Status {
    pub fn is_archived(&self) -> bool {
        self.archived_at.is_some()
    }
}
