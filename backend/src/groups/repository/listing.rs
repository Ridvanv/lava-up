//! The group overview query. No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

#[allow(unused_imports, reason = "named only in a SQL column type override")]
use crate::workspaces::tags::model::TagLabel;
#[allow(unused_imports, reason = "named only in a SQL column type override")]
use sqlx::types::Json;

use crate::{groups::model::Group, pagination::PageRequest};

/// Visible groups of one workspace in creation order, after the cursor (one
/// extra row fetched). `archived` selects archived groups; it only applies
/// when `sees_all`. `tag_id` keeps only groups carrying that tag.
pub async fn list_visible(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    user_id: Uuid,
    sees_all: bool,
    archived: bool,
    tag_id: Option<Uuid>,
    page: PageRequest,
) -> Result<Vec<Group>, sqlx::Error> {
    sqlx::query_file_as!(
        Group,
        "queries/groups/listing/list_visible.sql",
        workspace_id,
        page.after,
        user_id,
        sees_all,
        archived,
        page.fetch_limit(),
        tag_id,
    )
    .fetch_all(executor)
    .await
}
