//! Creating, editing, archiving and restoring groups (`groups.manage`).

use serde_json::json;
use uuid::Uuid;

use super::{GroupService, lock, name_conflict};
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    error::{AppError, AppResult},
    groups::{
        model::Group,
        repository::{self, members},
        values::{GroupDescription, GroupKey, GroupName},
    },
    workspaces::{self, model::Viewer},
};

pub struct CreateGroup {
    pub name: GroupName,
    pub key: GroupKey,
    pub folder_id: Option<Uuid>,
    pub description: Option<GroupDescription>,
}

/// `None` leaves a field unchanged; `description: Some(None)` clears it.
pub struct UpdateGroup {
    pub name: Option<GroupName>,
    pub folder_id: Option<Option<Uuid>>,
    pub description: Option<Option<GroupDescription>>,
}

impl GroupService {
    /// Creates a group in a workspace the viewer can see. A creator who does
    /// not see every group becomes its first member, so they keep access.
    pub async fn create(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        workspace_id: Uuid,
        command: CreateGroup,
    ) -> AppResult<Group> {
        let mut tx = self.db.begin().await?;
        let workspace = workspaces::repository::lock_visible_shared(
            &mut *tx,
            workspace_id,
            viewer.user_id,
            viewer.sees_all,
        )
        .await?
        .ok_or(AppError::NotFound)?;
        if workspace.is_archived() {
            return Err(AppError::conflict(
                "Groups cannot be created in an archived workspace.",
            ));
        }
        if let Some(folder_id) = command.folder_id {
            workspaces::folders::repository::ensure_active_in_workspace(
                &mut *tx,
                workspace_id,
                folder_id,
            )
            .await?;
        }
        let description = command.description.as_ref().map(GroupDescription::as_str);
        let id = repository::insert(
            &mut *tx,
            workspace_id,
            command.folder_id,
            command.name.as_str(),
            command.key.as_str(),
            description,
            ctx.actor_id,
        )
        .await
        .map_err(name_conflict)?;
        let created = NewAuditEvent::for_group(ctx, AuditAction::GroupCreated, workspace_id, id)
            .with_details(json!({ "name": command.name.as_str(), "key": command.key.as_str() }));
        audit::repository::record(&mut *tx, &created).await?;

        if !viewer.sees_all {
            members::add(&mut *tx, id, workspace_id, viewer.user_id, ctx.actor_id).await?;
            let joined =
                NewAuditEvent::for_group(ctx, AuditAction::GroupMemberAdded, workspace_id, id)
                    .with_target_user(viewer.user_id);
            audit::repository::record(&mut *tx, &joined).await?;
        }
        let group = repository::find(&mut *tx, id).await?;
        tx.commit().await?;

        tracing::info!(group_id = %id, %workspace_id, actor_id = ?ctx.actor_id, "group created");
        Ok(group)
    }

    /// Renames a group or changes its description. A change that changes
    /// nothing is not audited.
    pub async fn update(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        id: Uuid,
        command: UpdateGroup,
    ) -> AppResult<Group> {
        let mut tx = self.db.begin().await?;
        let locked = lock(&mut tx, viewer, id).await?;
        locked.ensure_changeable()?;
        let current = locked.group;

        let new_name = command.name.as_ref().map(GroupName::as_str);
        let new_description = command
            .description
            .as_ref()
            .map(|description| description.as_ref().map(GroupDescription::as_str));
        let name_changes = new_name.is_some_and(|name| name != current.name);
        let description_changes = new_description
            .is_some_and(|description| description != current.description.as_deref());
        let folder_changes = command.folder_id.is_some_and(|f| f != current.folder_id);
        if !name_changes && !description_changes && !folder_changes {
            return Ok(current);
        }
        if let Some(Some(folder_id)) = command.folder_id {
            workspaces::folders::repository::ensure_active_in_workspace(
                &mut *tx,
                current.workspace_id,
                folder_id,
            )
            .await?;
        }

        repository::update(&mut *tx, id, new_name, command.folder_id, new_description)
            .await
            .map_err(name_conflict)?;
        let mut changes = serde_json::Map::new();
        if let Some(name) = new_name.filter(|_| name_changes) {
            changes.insert("name".into(), json!({ "from": current.name, "to": name }));
        }
        if folder_changes {
            changes.insert(
                "folder_id".into(),
                json!({"from": current.folder_id, "to": command.folder_id.flatten()}),
            );
        }
        if description_changes {
            changes.insert("description".into(), json!(true));
        }
        let event =
            NewAuditEvent::for_group(ctx, AuditAction::GroupUpdated, current.workspace_id, id)
                .with_details(json!({ "changed": changes }));
        audit::repository::record(&mut *tx, &event).await?;
        let group = repository::find(&mut *tx, id).await?;
        tx.commit().await?;
        Ok(group)
    }

    /// Hides the group from its members. Archiving twice changes nothing.
    pub async fn archive(&self, viewer: Viewer, ctx: AuditContext, id: Uuid) -> AppResult<Group> {
        self.set_archived(viewer, ctx, id, true).await
    }

    /// Makes an archived group visible again. Only viewers who see archived
    /// groups (admins) can reach it. `409` if its name was taken meanwhile.
    pub async fn restore(&self, viewer: Viewer, ctx: AuditContext, id: Uuid) -> AppResult<Group> {
        self.set_archived(viewer, ctx, id, false).await
    }

    async fn set_archived(
        &self,
        viewer: Viewer,
        ctx: AuditContext,
        id: Uuid,
        archived: bool,
    ) -> AppResult<Group> {
        let mut tx = self.db.begin().await?;
        let locked = lock(&mut tx, viewer, id).await?;
        locked.ensure_workspace_active()?;
        let current = locked.group;
        if current.is_archived() == archived {
            return Ok(current);
        }
        repository::set_archived(&mut *tx, id, archived)
            .await
            .map_err(name_conflict)?;
        let action = if archived {
            AuditAction::GroupArchived
        } else {
            AuditAction::GroupRestored
        };
        audit::repository::record(
            &mut *tx,
            &NewAuditEvent::for_group(ctx, action, current.workspace_id, id),
        )
        .await?;
        let group = repository::find(&mut *tx, id).await?;
        tx.commit().await?;
        Ok(group)
    }
}
