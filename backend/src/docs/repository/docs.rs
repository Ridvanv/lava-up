//! SQL for `docs`.

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::{docs::model::Doc, pagination::PageRequest};

pub async fn find(executor: impl PgExecutor<'_>, id: Uuid) -> Result<Option<Doc>, sqlx::Error> {
    sqlx::query_file_as!(Doc, "queries/docs/docs/find.sql", id,)
        .fetch_optional(executor)
        .await
}

/// The doc, locked until the transaction ends.
pub async fn lock(connection: &mut PgConnection, id: Uuid) -> Result<Option<Doc>, sqlx::Error> {
    sqlx::query_file_as!(Doc, "queries/docs/docs/lock.sql", id,)
        .fetch_optional(connection)
        .await
}

/// The doc, if the viewer may see it.
pub async fn find_visible(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    viewer_id: Uuid,
    sees_all: bool,
) -> Result<Option<Doc>, sqlx::Error> {
    sqlx::query_file_as!(
        Doc,
        "queries/docs/docs/find_visible.sql",
        id,
        viewer_id,
        sees_all,
    )
    .fetch_optional(executor)
    .await
}

/// Which docs of a workspace to list: any mix of one group, sprint and folder.
#[derive(Debug, Clone, Copy, Default)]
pub struct DocFilter {
    pub group_id: Option<Uuid>,
    pub sprint_id: Option<Uuid>,
    pub folder_id: Option<Uuid>,
}

/// The workspace's docs the viewer may see, optionally of one group, sprint or folder, in
/// creation order, one page after the cursor.
pub async fn list_visible(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    filter: DocFilter,
    viewer_id: Uuid,
    sees_all: bool,
    page: PageRequest,
) -> Result<Vec<Doc>, sqlx::Error> {
    sqlx::query_file_as!(
        Doc,
        "queries/docs/docs/list_visible.sql",
        workspace_id,
        filter.group_id,
        filter.sprint_id,
        filter.folder_id,
        viewer_id,
        sees_all,
        page.after,
        page.fetch_limit(),
    )
    .fetch_all(executor)
    .await
}

pub async fn insert(
    executor: impl PgExecutor<'_>,
    workspace_id: Uuid,
    group_id: Option<Uuid>,
    sprint_id: Option<Uuid>,
    folder_id: Option<Uuid>,
    name: &str,
    created_by: Uuid,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/docs/docs/insert.sql",
        workspace_id,
        group_id,
        sprint_id,
        folder_id,
        name,
        created_by,
    )
    .fetch_one(executor)
    .await
}

pub async fn rename(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    name: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/docs/docs/rename.sql", id, name,)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn set_archived(
    executor: impl PgExecutor<'_>,
    id: Uuid,
    archived: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/docs/docs/set_archived.sql", id, archived,)
        .execute(executor)
        .await?;
    Ok(())
}
