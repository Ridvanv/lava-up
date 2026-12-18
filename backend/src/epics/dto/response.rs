//! Response bodies for the epics API.

use serde::Serialize;
use time::{Date, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    epics::model::Epic, progress::ProgressResponse, tasks::values::serialize_optional_date,
};

#[derive(Serialize, ToSchema)]
pub struct EpicResponse {
    pub id: Uuid,
    pub group_id: Uuid,
    pub name: String,
    /// Markdown.
    pub description: Option<String>,
    /// `#rrggbb`, lowercase.
    pub color: String,
    /// `YYYY-MM-DD`.
    #[serde(serialize_with = "serialize_optional_date")]
    #[schema(value_type = Option<String>, format = Date)]
    pub start_date: Option<Date>,
    /// `YYYY-MM-DD`, on or after `start_date`.
    #[serde(serialize_with = "serialize_optional_date")]
    #[schema(value_type = Option<String>, format = Date)]
    pub target_date: Option<Date>,
    pub progress: ProgressResponse,
    pub created_by: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    /// Set while archived.
    #[serde(with = "time::serde::rfc3339::option")]
    pub archived_at: Option<OffsetDateTime>,
}

impl From<Epic> for EpicResponse {
    fn from(epic: Epic) -> Self {
        Self {
            id: epic.id,
            group_id: epic.group_id,
            name: epic.name,
            description: epic.description,
            color: epic.color,
            start_date: epic.start_date,
            target_date: epic.target_date,
            progress: epic.progress.0.into(),
            created_by: epic.created_by,
            created_at: epic.created_at,
            updated_at: epic.updated_at,
            archived_at: epic.archived_at,
        }
    }
}
