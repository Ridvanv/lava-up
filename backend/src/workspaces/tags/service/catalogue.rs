//! Adding to, and tidying, a workspace's tag list.

use uuid::Uuid;

use super::{TagService, lock_workspace, name_conflict};
use crate::{
    error::{AppError, AppResult},
    workspaces::{
        model::Viewer,
        tags::{
            model::{DEFAULT_COLOR, MAX_TAGS_PER_WORKSPACE, Tag},
            repository,
            values::{TagColor, TagName},
        },
    },
};

pub struct CreateTag {
    pub name: TagName,
    /// `None` uses [`DEFAULT_COLOR`].
    pub color: Option<TagColor>,
}

/// `None` leaves a field unchanged.
pub struct UpdateTag {
    pub name: Option<TagName>,
    pub color: Option<TagColor>,
}

impl TagService {
    /// Get-or-create by name: returns the existing tag (and `false`) when the
    /// workspace already has one with this name, ignoring case; its color is
    /// left as it is. Otherwise creates it (and returns `true`).
    pub async fn create(
        &self,
        viewer: Viewer,
        workspace_id: Uuid,
        command: CreateTag,
    ) -> AppResult<(Tag, bool)> {
        let mut transaction = self.db.begin().await?;
        lock_workspace(&mut transaction, viewer, workspace_id).await?;
        let name = command.name.as_str();
        if let Some(existing) =
            repository::find_by_name(&mut *transaction, workspace_id, name).await?
        {
            return Ok((existing, false));
        }
        if repository::count(&mut *transaction, workspace_id).await? >= MAX_TAGS_PER_WORKSPACE {
            return Err(AppError::conflict(
                "A workspace can have at most 200 tags. Delete unused ones first.",
            ));
        }
        let color = command
            .color
            .as_ref()
            .map_or(DEFAULT_COLOR, TagColor::as_str);
        let tag = repository::insert(
            &mut *transaction,
            workspace_id,
            name,
            color,
            Some(viewer.user_id),
        )
        .await
        .map_err(name_conflict)?;
        transaction.commit().await?;
        self.forget(workspace_id).await;

        tracing::info!(tag_id = %tag.id, %workspace_id, actor_id = %viewer.user_id, "tag created");
        Ok((tag, true))
    }

    /// Renames or recolors a tag everywhere it is used.
    pub async fn update(&self, viewer: Viewer, id: Uuid, command: UpdateTag) -> AppResult<Tag> {
        let mut transaction = self.db.begin().await?;
        let current = self.locked_tag(&mut transaction, viewer, id).await?;
        let name = command.name.as_ref().map(TagName::as_str);
        let color = command.color.as_ref().map(TagColor::as_str);
        let changes = name.is_some_and(|name| name != current.name)
            || color.is_some_and(|color| color != current.color);
        if !changes {
            return Ok(current);
        }
        let tag = repository::update(&mut *transaction, id, name, color)
            .await
            .map_err(name_conflict)?;
        transaction.commit().await?;
        self.forget(tag.workspace_id).await;
        Ok(tag)
    }

    /// Deletes a tag; it disappears from everything that carries it.
    pub async fn delete(&self, viewer: Viewer, id: Uuid) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let tag = self.locked_tag(&mut transaction, viewer, id).await?;
        repository::delete(&mut *transaction, id).await?;
        transaction.commit().await?;
        self.forget(tag.workspace_id).await;

        tracing::info!(tag_id = %id, actor_id = %viewer.user_id, "tag deleted");
        Ok(())
    }

    /// The tag, with its workspace locked for a change.
    async fn locked_tag(
        &self,
        connection: &mut sqlx::PgConnection,
        viewer: Viewer,
        id: Uuid,
    ) -> AppResult<Tag> {
        let workspace_id = repository::find(&mut *connection, id)
            .await?
            .ok_or(AppError::NotFound)?
            .workspace_id;
        lock_workspace(&mut *connection, viewer, workspace_id).await?;
        // Re-read under the lock; a tag never moves to another workspace.
        repository::find(connection, id)
            .await?
            .ok_or(AppError::NotFound)
    }
}
