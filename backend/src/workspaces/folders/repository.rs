use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::WorkspaceFolder;

pub const NAME_UNIQUE_INDEX: &str = "workspace_folders_active_name_key";

pub async fn insert(
    ex: impl PgExecutor<'_>,
    workspace_id: Uuid,
    name: &str,
    position: i32,
    created_by: Option<Uuid>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/workspaces/folders/insert.sql",
        workspace_id,
        name,
        position,
        created_by
    )
    .fetch_one(ex)
    .await
}

pub async fn find(
    ex: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<WorkspaceFolder>, sqlx::Error> {
    sqlx::query_file_as!(WorkspaceFolder, "queries/workspaces/folders/find.sql", id)
        .fetch_optional(ex)
        .await
}

pub async fn lock(
    ex: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<WorkspaceFolder>, sqlx::Error> {
    sqlx::query_file_as!(WorkspaceFolder, "queries/workspaces/folders/lock.sql", id)
        .fetch_optional(ex)
        .await
}

pub async fn list_visible(
    ex: impl PgExecutor<'_>,
    workspace_id: Uuid,
    user_id: Uuid,
    sees_all: bool,
    archived: bool,
) -> Result<Vec<WorkspaceFolder>, sqlx::Error> {
    sqlx::query_file_as!(
        WorkspaceFolder,
        "queries/workspaces/folders/list_visible.sql",
        workspace_id,
        user_id,
        sees_all,
        archived
    )
    .fetch_all(ex)
    .await
}

pub async fn update(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    name: Option<&str>,
    position: Option<i32>,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/workspaces/folders/update.sql", id, name, position)
        .execute(ex)
        .await?;
    Ok(())
}

pub async fn set_archived(
    ex: impl PgExecutor<'_>,
    id: Uuid,
    archived: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/workspaces/folders/set_archived.sql", id, archived)
        .execute(ex)
        .await?;
    Ok(())
}

pub async fn has_active_groups(
    ex: impl PgExecutor<'_>,
    folder_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_file_scalar!(
        "queries/workspaces/folders/has_active_groups.sql",
        folder_id
    )
    .fetch_one(ex)
    .await
}

pub async fn ensure_active_in_workspace(
    ex: impl PgExecutor<'_>,
    workspace_id: Uuid,
    folder_id: Uuid,
) -> crate::error::AppResult<()> {
    let folder = sqlx::query_file!(
        "queries/workspaces/folders/ensure_active_in_workspace.sql",
        folder_id
    )
    .fetch_optional(ex)
    .await?;
    let Some(folder) = folder else {
        return Err(crate::error::AppError::NotFound);
    };
    if folder.workspace_id != workspace_id || folder.archived_at.is_some() {
        return Err(crate::error::AppError::NotFound);
    }
    Ok(())
}

pub fn conflict(err: sqlx::Error) -> crate::error::AppError {
    if crate::db::is_unique_violation(&err, NAME_UNIQUE_INDEX) {
        crate::error::AppError::conflict(
            "A folder with this name already exists in this workspace.",
        )
    } else {
        err.into()
    }
}
