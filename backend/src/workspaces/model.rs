//! Workspace domain types.

use sqlx::types::Json;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    auth::{AuthSession, Permission},
    users::model::{Role, UserStatus},
    workspaces::tags::model::TagLabel,
};

/// The top-level container for all work. Only admins manage workspaces.
#[derive(Debug, Clone)]
pub struct Workspace {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
    /// Set while the workspace is archived (soft-deleted).
    pub archived_at: Option<OffsetDateTime>,
    /// Tags the workspace itself carries, alphabetical.
    pub tags: Json<Vec<TagLabel>>,
}

impl Workspace {
    pub fn is_archived(&self) -> bool {
        self.archived_at.is_some()
    }
}

/// A user's membership of a workspace, with the user's details.
#[derive(Debug, Clone)]
pub struct WorkspaceMember {
    pub user_id: Uuid,
    pub email: String,
    pub display_name: String,
    pub role: Role,
    pub workspace_role: crate::access::model::WorkspaceRole,
    pub status: UserStatus,
    pub added_at: OffsetDateTime,
}

/// Who is looking, which decides the workspaces they can see.
#[derive(Debug, Clone, Copy)]
pub struct Viewer {
    pub user_id: Uuid,
    /// The caller's global role, used to apply a workspace cap.
    pub role: Role,
    /// The permission the handler already checked globally; the workspace cap
    /// may narrow it further. `None` for reads and system actors.
    pub required: Option<Permission>,
    /// Holders of `workspaces.manage` see every workspace, archived ones included.
    /// Everyone else sees only non-archived workspaces they are a member of.
    pub sees_all: bool,
    /// The rule behind an automated change. Human changes have none.
    pub automation_id: Option<Uuid>,
    /// How many automation rules have already changed this chain.
    pub chain_depth: i32,
}

impl Viewer {
    /// The logged-in caller. Holding `workspaces.manage` means seeing everything.
    pub fn of(session: &AuthSession) -> Self {
        Self {
            user_id: session.user.id,
            role: session.user.role,
            required: None,
            sees_all: session.has_permission(Permission::WorkspacesManage),
            automation_id: None,
            chain_depth: 0,
        }
    }

    /// A caller whose handler checked `required` with the global guard.
    pub fn for_permission<P: crate::auth::session::RequiredPermission>(
        session: &AuthSession,
    ) -> Self {
        Self {
            required: Some(P::PERMISSION),
            ..Self::of(session)
        }
    }

    /// The system actor for automations: it sees every group (the rule's group
    /// is checked before this viewer is built), but has no user account.
    pub fn automation(id: Uuid, chain_depth: i32) -> Self {
        Self {
            user_id: Uuid::nil(),
            role: Role::Admin,
            required: None,
            sees_all: true,
            automation_id: Some(id),
            chain_depth,
        }
    }

    /// The next rule in an automation chain. The group and task are rechecked
    /// by the services that receive this viewer.
    pub fn next_chain(self) -> Self {
        Self {
            chain_depth: self.chain_depth + 1,
            ..self
        }
    }

    /// `None` for the system actor; stored in nullable `*_by` columns.
    pub fn actor_id(self) -> Option<Uuid> {
        (!self.user_id.is_nil()).then_some(self.user_id)
    }

    pub fn is_system(self) -> bool {
        self.user_id.is_nil()
    }
}
