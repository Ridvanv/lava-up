//! Epic domain types.

use crate::progress::Progress;
use sqlx::types::Json;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

/// A group's large piece of work, collecting tasks across sprints.
#[derive(Debug, Clone)]
pub struct Epic {
    pub id: Uuid,
    pub group_id: Uuid,
    pub name: String,
    /// Markdown.
    pub description: Option<String>,
    /// Lowercase `#rrggbb`.
    pub color: String,
    pub start_date: Option<Date>,
    /// On or after `start_date` when both are set (database check).
    pub target_date: Option<Date>,
    pub created_by: Option<Uuid>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
    /// Set while archived; archived epics take no new tasks.
    pub archived_at: Option<OffsetDateTime>,
    /// Its tasks and points per status category, counted by SQL with the epic.
    pub progress: Json<Progress>,
}

impl Epic {
    pub fn is_archived(&self) -> bool {
        self.archived_at.is_some()
    }
}
