//! Docs: listing, creating, renaming, archiving and restoring.

use uuid::Uuid;

use super::{DocEditor, DocService, lock_doc, lock_writable_doc};
use crate::{
    access::model::Feature,
    docs::{
        model::Doc,
        repository::{self, docs::DocFilter},
        values::DocName,
    },
    error::{AppError, AppResult},
    groups,
    pagination::PageRequest,
    sprints,
    workspaces::{self, model::Viewer},
};

impl DocService {
    /// The docs of a workspace the viewer may see, optionally of one group,
    /// sprint or folder. `404` if the workspace is not visible.
    pub async fn list(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
        filter: DocFilter,
        page: PageRequest,
    ) -> AppResult<Vec<Doc>> {
        workspaces::repository::find_visible(
            &self.db,
            workspace_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        self.access
            .require_feature(workspace_id, Feature::Docs)
            .await?;
        repository::docs::list_visible(
            &self.db,
            workspace_id,
            filter,
            viewer.user_id,
            viewer.sees_all,
            page,
        )
        .await
        .map_err(Into::into)
    }

    /// Creates a doc in a group (its members see it; the viewer must see the
    /// group), optionally in one of the group's sprints, or, without a group,
    /// in the workspace, optionally in one of its folders.
    pub async fn create(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
        name: &DocName,
        group_id: Option<Uuid>,
        sprint_id: Option<Uuid>,
        folder_id: Option<Uuid>,
    ) -> AppResult<Doc> {
        if folder_id.is_some() && group_id.is_some() {
            return Err(AppError::field(
                "folder_id",
                "A doc goes in a list or in a folder, not both.",
            ));
        }
        let mut transaction = self.db.begin().await?;
        if let Some(sprint_id) = sprint_id {
            let sprint = sprints::repository::find(&mut *transaction, sprint_id)
                .await?
                .filter(|sprint| Some(sprint.group_id) == group_id);
            if sprint.is_none() {
                return Err(AppError::field(
                    "sprint_id",
                    "Choose a sprint of the doc's list.",
                ));
            }
        }
        match group_id {
            Some(group_id) => {
                let locked = groups::repository::lock_visible(
                    &mut *transaction,
                    group_id,
                    viewer.user_id,
                    viewer.sees_all,
                )
                .await?
                .ok_or(AppError::NotFound)?;
                if locked.group.workspace_id != workspace_id {
                    return Err(AppError::NotFound);
                }
                locked.ensure_changeable()?;
                self.access
                    .require_feature(workspace_id, Feature::Docs)
                    .await?;
            }
            None => {
                let workspace = workspaces::repository::lock_visible_shared(
                    &mut *transaction,
                    workspace_id,
                    viewer.user_id,
                    viewer.sees_all,
                )
                .await?
                .ok_or(AppError::NotFound)?;
                self.access
                    .require_feature(workspace_id, Feature::Docs)
                    .await?;
                if workspace.is_archived() {
                    return Err(AppError::conflict(
                        "Archived workspaces cannot be changed. Restore it first.",
                    ));
                }
                if let Some(folder_id) = folder_id {
                    workspaces::folders::repository::ensure_active_in_workspace(
                        &mut *transaction,
                        workspace_id,
                        folder_id,
                    )
                    .await?;
                }
            }
        }
        let id = repository::docs::insert(
            &mut *transaction,
            workspace_id,
            group_id,
            sprint_id,
            folder_id,
            name.as_str(),
            viewer.user_id,
        )
        .await?;
        let doc = repository::docs::find(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        transaction.commit().await?;
        tracing::info!(doc_id = %id, %workspace_id, actor_id = %viewer.user_id, "doc created");
        Ok(doc)
    }

    /// A doc the viewer may see. Archived docs are readable.
    pub async fn get(&self, viewer: Viewer, id: Uuid) -> AppResult<Doc> {
        self.visible_doc(viewer, id).await
    }

    pub async fn rename(&self, viewer: Viewer, id: Uuid, name: &DocName) -> AppResult<Doc> {
        let mut transaction = self.db.begin().await?;
        lock_writable_doc(self, &mut transaction, viewer, id).await?;
        repository::docs::rename(&mut *transaction, id, name.as_str()).await?;
        let doc = reload(&mut transaction, id).await?;
        transaction.commit().await?;
        Ok(doc)
    }

    /// Archives or restores a doc. The creator and holders of `groups.manage`
    /// may do so; anyone else gets `403`.
    pub async fn set_archived(
        &self,
        editor: DocEditor,
        id: Uuid,
        archived: bool,
    ) -> AppResult<Doc> {
        let mut transaction = self.db.begin().await?;
        let doc = lock_doc(self, &mut transaction, editor.viewer, id).await?;
        let is_creator = doc.created_by == Some(editor.viewer.user_id);
        if !is_creator && !editor.manages_groups {
            return Err(AppError::Forbidden);
        }
        if doc.is_archived() == archived {
            return Ok(doc);
        }
        repository::docs::set_archived(&mut *transaction, id, archived).await?;
        let doc = reload(&mut transaction, id).await?;
        transaction.commit().await?;
        Ok(doc)
    }
}

async fn reload(connection: &mut sqlx::PgConnection, id: Uuid) -> AppResult<Doc> {
    repository::docs::find(connection, id)
        .await?
        .ok_or(AppError::NotFound)
}
