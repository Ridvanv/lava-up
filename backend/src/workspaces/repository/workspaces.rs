//! SQL for the `workspaces` table. No business rules here.

use sqlx::PgExecutor;
use uuid::Uuid;

use sqlx::types::Json;

use crate::{
    pagination::PageRequest,
    workspaces::{model::Workspace, tags::model::TagLabel},
};

/// Name of the unique index on active workspace names, for conflict detection.
pub const NAME_UNIQUE_INDEX: &str = "workspaces_active_name_key";

pub async fn insert(
    executor: impl PgExecutor<'_>,
    name: &str,
    description: Option<&str>,
    created_by: Option<Uuid>,
) -> Result<Workspace, sqlx::Error> {
    sqlx::query_file_as!(
        Workspace,
        "queries/workspaces/workspaces/insert.sql",
        name,
        description,
        created_by,
    )
    .fetch_one(executor)
    .await
}

/// The workspace, whoever is asking. Used by internal projections that have
/// already resolved a share; ordinary reads must use [`find_visible`].
pub async fn find(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<Workspace>, sqlx::Error> {
    sqlx::query_file_as!(Workspace, "queries/workspaces/workspaces/find.sql", id,)
        .fetch_optional(executor)
        .await
}

/// Locks the row until the transaction ends, so concurrent changes to the same
/// workspace (e.g. archiving while a member is added) run one after another.
pub async fn find_for_update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<Workspace>, sqlx::Error> {
    sqlx::query_file_as!(
        Workspace,
        "queries/workspaces/workspaces/find_for_update.sql",
        id,
    )
    .fetch_optional(executor)
    .await
}

/// The workspace if `user_id` may see it: any workspace when `sees_all`,
/// otherwise only a non-archived workspace the user is a member of.
pub async fn find_visible(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    user_id: Uuid,
    sees_all: bool,
) -> Result<Option<Workspace>, sqlx::Error> {
    sqlx::query_file_as!(
        Workspace,
        "queries/workspaces/workspaces/find_visible.sql",
        id,
        user_id,
        sees_all,
    )
    .fetch_optional(executor)
    .await
}

/// Like [`find_visible`], but takes a shared lock until the transaction ends:
/// the workspace cannot be archived meanwhile, while other readers and
/// shared lockers (e.g. two groups being created) are not blocked.
pub async fn lock_visible_shared(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    user_id: Uuid,
    sees_all: bool,
) -> Result<Option<Workspace>, sqlx::Error> {
    sqlx::query_file_as!(
        Workspace,
        "queries/workspaces/workspaces/lock_visible_shared.sql",
        id,
        user_id,
        sees_all,
    )
    .fetch_optional(executor)
    .await
}

/// Visible workspaces in creation order, after the cursor (one extra row fetched).
/// `archived` selects archived workspaces; it only applies when `sees_all`.
pub async fn list_visible(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    sees_all: bool,
    archived: bool,
    page: PageRequest,
) -> Result<Vec<Workspace>, sqlx::Error> {
    sqlx::query_file_as!(
        Workspace,
        "queries/workspaces/workspaces/list_visible.sql",
        page.after,
        user_id,
        sees_all,
        archived,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}

/// Sets the given fields; `None` leaves a field unchanged. `description` is
/// `Some(None)` to clear it.
pub async fn update(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    name: Option<&str>,
    description: Option<Option<&str>>,
) -> Result<Workspace, sqlx::Error> {
    sqlx::query_file_as!(
        Workspace,
        "queries/workspaces/workspaces/update.sql",
        id,
        name,
        description.is_some(),
        description.flatten(),
    )
    .fetch_one(executor)
    .await
}

pub async fn set_archived(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    archived: bool,
) -> Result<Workspace, sqlx::Error> {
    sqlx::query_file_as!(
        Workspace,
        "queries/workspaces/workspaces/set_archived.sql",
        id,
        archived,
    )
    .fetch_one(executor)
    .await
}
