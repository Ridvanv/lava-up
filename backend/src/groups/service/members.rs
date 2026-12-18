//! Group membership: who may see and work in a group.

use uuid::Uuid;

use super::{GroupService, lock};
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    db,
    error::{AppError, AppResult},
    groups::{
        model::GroupMember,
        repository::members::{self, WORKSPACE_MEMBER_FOREIGN_KEY},
    },
    pagination::PageRequest,
    users::{self, model::UserStatus},
    workspaces::{self, model::Viewer},
};

const NOT_A_WORKSPACE_MEMBER: &str = "Only members of the workspace can be added to its groups.";

impl GroupService {
    /// Members of a group the viewer can see. Up to `page.fetch_limit()` rows.
    pub async fn members(
        &self,
        viewer: Viewer,
        id: Uuid,
        page: PageRequest,
    ) -> AppResult<Vec<GroupMember>> {
        self.get(viewer, id).await?;
        Ok(members::list(&self.db, id, page).await?)
    }

    /// Adds a member of the group's workspace who is not deactivated. Adding
    /// an existing member changes nothing.
    pub async fn add_member(
        &self,
        viewer: Viewer,
        context: AuditContext,
        id: Uuid,
        user_id: Uuid,
    ) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let locked = lock(&mut transaction, viewer, id).await?;
        locked.ensure_changeable()?;
        let workspace_id = locked.group.workspace_id;
        let user = users::repository::find_by_id(&mut *transaction, user_id)
            .await?
            .ok_or(AppError::NotFound)?;
        if user.status == UserStatus::Deactivated {
            return Err(AppError::conflict(
                "Deactivated users cannot be added to a group.",
            ));
        }
        if !workspaces::repository::members::contains(&mut *transaction, workspace_id, user_id)
            .await?
        {
            return Err(AppError::conflict(NOT_A_WORKSPACE_MEMBER));
        }
        // The foreign key also covers a concurrent removal from the workspace.
        let added = members::add(
            &mut *transaction,
            id,
            workspace_id,
            user_id,
            context.actor_id,
        )
        .await
        .map_err(|error| {
            if db::is_foreign_key_violation(&error, WORKSPACE_MEMBER_FOREIGN_KEY) {
                AppError::conflict(NOT_A_WORKSPACE_MEMBER)
            } else {
                error.into()
            }
        })?;
        if !added {
            return Ok(());
        }
        let event =
            NewAuditEvent::for_group(context, AuditAction::GroupMemberAdded, workspace_id, id)
                .with_target_user(user_id);
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;

        tracing::info!(group_id = %id, %user_id, actor_id = ?context.actor_id, "group member added");
        Ok(())
    }

    /// Fails with `404` if the group is not visible or the user is not a member.
    pub async fn remove_member(
        &self,
        viewer: Viewer,
        context: AuditContext,
        id: Uuid,
        user_id: Uuid,
    ) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let locked = lock(&mut transaction, viewer, id).await?;
        locked.ensure_changeable()?;
        // Someone a team on the list holds stays in through it: only their direct add goes.
        if members::via_team(&mut *transaction, id, user_id).await? {
            if !members::make_indirect(&mut *transaction, id, user_id).await? {
                return Err(AppError::conflict(
                    "They are in this list through a team. Remove them from the team, or take the team off the list.",
                ));
            }
        } else if !members::remove(&mut *transaction, id, user_id).await? {
            return Err(AppError::NotFound);
        }
        let workspace_id = locked.group.workspace_id;
        let event =
            NewAuditEvent::for_group(context, AuditAction::GroupMemberRemoved, workspace_id, id)
                .with_target_user(user_id);
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;

        tracing::info!(group_id = %id, %user_id, actor_id = ?context.actor_id, "group member removed");
        Ok(())
    }
}
