//! SQL for the `groups` table. No business rules here.
//!
//! Visibility (used by every read): a viewer who `sees_all` sees every group;
//! anyone else only non-archived groups of non-archived workspaces that they
//! are a member of. Group membership implies workspace membership (enforced by
//! a foreign key), so the group check also covers the workspace check.

use sqlx::PgExecutor;
use uuid::Uuid;

#[allow(unused_imports, reason = "named only in a SQL column type override")]
use crate::workspaces::tags::model::TagLabel;
#[allow(unused_imports, reason = "named only in a SQL column type override")]
use sqlx::types::Json;

use crate::groups::model::{Group, LockedGroup};

/// Name of the unique index on active group names per workspace.
pub const NAME_UNIQUE_INDEX: &str = "groups_active_name_key";
/// Name of the unique index on group keys per workspace (archived included).
pub const KEY_UNIQUE_INDEX: &str = "groups_key_key";

/// Inserts a group and returns its id.
pub async fn insert(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    folder_id: Option<Uuid>,
    name: &str,
    key: &str,
    description: Option<&str>,
    created_by: Option<Uuid>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/groups/groups/insert.sql",
        workspace_id,
        folder_id,
        name,
        key,
        description,
        created_by,
    )
    .fetch_one(executor)
    .await
}

/// The group, whoever is asking. For returning a group after a change.
pub async fn find(executor: impl PgExecutor<'_>, id: Uuid) -> Result<Group, sqlx::Error> {
    sqlx::query_file_as!(Group, "queries/groups/groups/find.sql", id,)
        .fetch_one(executor)
        .await
}

/// The group if the viewer may see it (see the module docs).
pub async fn find_visible(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    user_id: Uuid,
    sees_all: bool,
) -> Result<Option<Group>, sqlx::Error> {
    sqlx::query_file_as!(
        Group,
        "queries/groups/groups/find_visible.sql",
        id,
        user_id,
        sees_all,
    )
    .fetch_optional(executor)
    .await
}

/// Like [`find_visible`], but locks the group (and its workspace against
/// archiving) until the transaction ends, so changes to one group run one
/// after another and never race with archiving the workspace.
pub async fn lock_visible(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    user_id: Uuid,
    sees_all: bool,
) -> Result<Option<LockedGroup>, sqlx::Error> {
    let row = sqlx::query_file!(
        "queries/groups/groups/lock_visible.sql",
        id,
        user_id,
        sees_all,
    )
    .fetch_optional(executor)
    .await?;
    Ok(row.map(|row| LockedGroup {
        group: Group {
            id: row.id,
            workspace_id: row.workspace_id,
            folder_id: row.folder_id,
            name: row.name,
            key: row.key,
            description: row.description,
            member_count: row.member_count,
            created_at: row.created_at,
            updated_at: row.updated_at,
            archived_at: row.archived_at,
            tags: row.tags,
        },
        workspace_archived: row.workspace_archived,
    }))
}

/// Sets the given fields; `None` leaves a field unchanged. `description` is
/// `Some(None)` to clear it. `folder_id` is `Some(None)` to move to root.
pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    name: Option<&str>,
    folder_id: Option<Option<Uuid>>,
    description: Option<Option<&str>>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!(
        "queries/groups/groups/update.sql",
        id,
        name,
        folder_id.is_some(),
        folder_id.flatten(),
        description.is_some(),
        description.flatten(),
    )
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn set_archived(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    archived: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/groups/groups/set_archived.sql", id, archived,)
        .execute(executor)
        .await?;
    Ok(())
}
