//! Group domain types.

use sqlx::types::Json;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    users::model::{Role, UserStatus},
    workspaces::tags::model::TagLabel,
};

/// A team or working unit inside a workspace. Later weeks hang statuses,
/// sprints and tasks off a group.
#[derive(Debug, Clone)]
pub struct Group {
    pub id: Uuid,
    pub workspace_id: Uuid,
    /// Workspace folder the group is in; `None` means workspace root.
    pub folder_id: Option<Uuid>,
    pub name: String,
    /// Prefix of the group's task keys; never changes.
    pub key: String,
    pub description: Option<String>,
    pub member_count: i64,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
    /// Set while the group is archived (soft-deleted).
    pub archived_at: Option<OffsetDateTime>,
    /// Tags the group carries, alphabetical.
    pub tags: Json<Vec<TagLabel>>,
}

impl Group {
    pub fn is_archived(&self) -> bool {
        self.archived_at.is_some()
    }
}

/// A group row locked for a change, with what decides whether it may change.
#[derive(Debug, Clone)]
pub struct LockedGroup {
    pub group: Group,
    /// Groups of an archived workspace are read-only.
    pub workspace_archived: bool,
}

impl LockedGroup {
    /// Groups of an archived workspace are read-only (`409`).
    pub fn ensure_workspace_active(&self) -> AppResult<()> {
        if self.workspace_archived {
            return Err(AppError::conflict(
                "Groups of an archived workspace cannot be changed.",
            ));
        }
        Ok(())
    }

    /// The group and everything in it (members, statuses, ...) may change only
    /// while neither the group nor its workspace is archived (`409`).
    pub fn ensure_changeable(&self) -> AppResult<()> {
        self.ensure_workspace_active()?;
        if self.group.is_archived() {
            return Err(AppError::conflict(
                "Archived groups cannot be changed. Restore it first.",
            ));
        }
        Ok(())
    }
}

/// A user's membership of a group, with the user's details.
#[derive(Debug, Clone)]
pub struct GroupMember {
    pub user_id: Uuid,
    pub email: String,
    pub display_name: String,
    pub role: Role,
    pub status: UserStatus,
    pub added_at: OffsetDateTime,
    /// Added one by one (not only through a team).
    pub direct: bool,
    /// The teams on the group that hold the user.
    pub team_ids: Vec<Uuid>,
}
