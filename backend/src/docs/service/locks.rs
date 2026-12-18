//! Locking a doc (and checking it is writable) inside a transaction.

use super::*;

/// Locks the doc's scope (its group or workspace) and the doc, whatever its
/// state. `404` if the viewer cannot see the doc.
pub(super) async fn lock_doc(
    service: &DocService,
    connection: &mut PgConnection,
    viewer: Viewer,
    id: Uuid,
) -> AppResult<Doc> {
    let visible =
        repository::docs::find_visible(&mut *connection, id, viewer.user_id, viewer.sees_all)
            .await?
            .ok_or(AppError::NotFound)?;
    service
        .access
        .require_feature(visible.workspace_id, Feature::Docs)
        .await?;
    match visible.group_id {
        Some(group_id) => {
            groups::repository::lock_visible(
                &mut *connection,
                group_id,
                viewer.user_id,
                viewer.sees_all,
            )
            .await?
            .ok_or(AppError::NotFound)?
            .ensure_changeable()?;
        }
        None => {
            let workspace = workspaces::repository::lock_visible_shared(
                &mut *connection,
                visible.workspace_id,
                viewer.user_id,
                viewer.sees_all,
            )
            .await?
            .ok_or(AppError::NotFound)?;
            if workspace.is_archived() {
                return Err(AppError::conflict(
                    "Archived workspaces cannot be changed. Restore it first.",
                ));
            }
        }
    }
    repository::docs::lock(connection, id)
        .await?
        .ok_or(AppError::NotFound)
}

/// `lock_doc` for a change: the doc must not be archived (`409`).
pub(super) async fn lock_writable_doc(
    service: &DocService,
    connection: &mut PgConnection,
    viewer: Viewer,
    id: Uuid,
) -> AppResult<Doc> {
    let doc = lock_doc(service, connection, viewer, id).await?;
    if doc.is_archived() {
        return Err(AppError::conflict(
            "Archived docs are read-only. Restore the doc first.",
        ));
    }
    Ok(doc)
}
