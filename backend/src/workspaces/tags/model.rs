//! Tag domain types.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

/// Most tags one workspace's list can hold.
pub const MAX_TAGS_PER_WORKSPACE: i64 = 200;
/// Most tags one workspace, group or task can carry.
pub const MAX_TAGS_PER_ITEM: i64 = 20;
/// Color of a tag created without one.
pub const DEFAULT_COLOR: &str = "#6b7280";

/// A tag in a workspace's list. Serializable so the list can be cached.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub name: String,
    /// Lowercase `#rrggbb`.
    pub color: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

/// The short form of a tag that workspaces and groups carry. Built by SQL
/// (`json_agg`) in the same query that loads the workspace or group.
#[derive(Debug, Clone, Deserialize)]
pub struct TagLabel {
    pub id: Uuid,
    pub name: String,
    pub color: String,
}
