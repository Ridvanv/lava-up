//! Role-based access control: named permissions mapped from the global role.
//!
//! Endpoints check permissions, never role names, so changing what a role may do
//! is a one-line change in [`Permission::is_granted_to`]. Permissions for modules
//! that arrive in later weeks (groups, sprints, ...) are defined here already so
//! the full role matrix is reviewable in one place; those modules enforce them.

use serde::Serialize;
use utoipa::ToSchema;

use crate::users::model::Role;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub enum Permission {
    /// See the list of users and their details.
    #[serde(rename = "users.view")]
    UsersView,
    /// Invite, deactivate, reactivate, change roles, revoke sessions.
    #[serde(rename = "users.manage")]
    UsersManage,
    /// Read the security audit log.
    #[serde(rename = "audit.view")]
    AuditView,
    /// Create, edit, archive and restore workspaces, and manage their members.
    /// Also lets the holder see every workspace, not only their own.
    #[serde(rename = "workspaces.manage")]
    WorkspacesManage,
    /// Create, edit and archive groups and manage their members, in the
    /// workspaces and groups the holder belongs to (admins: everywhere).
    #[serde(rename = "groups.manage")]
    GroupsManage,
    /// Create, edit, reorder, archive and delete the statuses of groups the
    /// holder can see.
    #[serde(rename = "statuses.manage")]
    StatusesManage,
    #[serde(rename = "sprints.manage")]
    SprintsManage,
    /// Create, edit and prioritize backlog items.
    #[serde(rename = "backlog.manage")]
    BacklogManage,
    /// Create and edit any task.
    #[serde(rename = "tasks.manage")]
    TasksManage,
    /// Update tasks assigned to oneself.
    #[serde(rename = "tasks.update_assigned")]
    TasksUpdateAssigned,
    /// Permanently delete tasks (others can only archive them).
    #[serde(rename = "tasks.delete")]
    TasksDelete,
    /// Delete anyone's comments (everyone edits and deletes their own).
    #[serde(rename = "comments.moderate")]
    CommentsModerate,
    /// View groups, sprints, backlog and tasks the user has access to.
    #[serde(rename = "work.view")]
    WorkView,
    /// Create and revoke public links and account grants for visible resources.
    #[serde(rename = "shares.manage")]
    SharesManage,
}

impl Permission {
    pub const ALL: [Self; 14] = [
        Self::UsersView,
        Self::UsersManage,
        Self::AuditView,
        Self::WorkspacesManage,
        Self::GroupsManage,
        Self::StatusesManage,
        Self::SprintsManage,
        Self::BacklogManage,
        Self::TasksManage,
        Self::TasksUpdateAssigned,
        Self::TasksDelete,
        Self::CommentsModerate,
        Self::WorkView,
        Self::SharesManage,
    ];

    /// The role matrix. Exhaustive on purpose: adding a permission forces a decision.
    pub fn is_granted_to(self, role: Role) -> bool {
        use Role::{Admin, Developer, ProductOwner, ProjectManager};
        match self {
            Self::UsersManage
            | Self::AuditView
            | Self::WorkspacesManage
            | Self::CommentsModerate => {
                matches!(role, Admin)
            }
            Self::GroupsManage | Self::StatusesManage | Self::SprintsManage | Self::TasksDelete => {
                matches!(role, Admin | ProjectManager)
            }
            Self::UsersView | Self::BacklogManage | Self::TasksManage => {
                matches!(role, Admin | ProjectManager | ProductOwner)
            }
            Self::TasksUpdateAssigned | Self::WorkView => {
                matches!(role, Admin | ProjectManager | ProductOwner | Developer)
            }
            Self::SharesManage => matches!(role, Admin | ProjectManager | ProductOwner),
        }
    }

    /// Stable name used in logs and API responses, e.g. `users.manage`.
    pub fn name(self) -> &'static str {
        match self {
            Self::UsersView => "users.view",
            Self::UsersManage => "users.manage",
            Self::AuditView => "audit.view",
            Self::WorkspacesManage => "workspaces.manage",
            Self::GroupsManage => "groups.manage",
            Self::StatusesManage => "statuses.manage",
            Self::SprintsManage => "sprints.manage",
            Self::BacklogManage => "backlog.manage",
            Self::TasksManage => "tasks.manage",
            Self::TasksUpdateAssigned => "tasks.update_assigned",
            Self::TasksDelete => "tasks.delete",
            Self::CommentsModerate => "comments.moderate",
            Self::WorkView => "work.view",
            Self::SharesManage => "shares.manage",
        }
    }
}

/// Every permission the role grants, in a stable order.
pub fn permissions_for(role: Role) -> Vec<Permission> {
    Permission::ALL
        .into_iter()
        .filter(|permission| permission.is_granted_to(role))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_has_every_permission() {
        assert_eq!(permissions_for(Role::Admin), Permission::ALL.to_vec());
    }

    #[test]
    fn developer_can_only_view_and_update_assigned_work() {
        assert_eq!(
            permissions_for(Role::Developer),
            vec![Permission::TasksUpdateAssigned, Permission::WorkView]
        );
    }

    #[test]
    fn only_admins_manage_users_and_read_the_audit_log() {
        for role in [Role::ProjectManager, Role::ProductOwner, Role::Developer] {
            assert!(!Permission::UsersManage.is_granted_to(role));
            assert!(!Permission::AuditView.is_granted_to(role));
            assert!(!Permission::WorkspacesManage.is_granted_to(role));
        }
    }

    #[test]
    fn project_manager_manages_workflow_and_product_owner_the_backlog() {
        assert!(Permission::SprintsManage.is_granted_to(Role::ProjectManager));
        assert!(Permission::StatusesManage.is_granted_to(Role::ProjectManager));
        assert!(!Permission::SprintsManage.is_granted_to(Role::ProductOwner));
        assert!(Permission::TasksDelete.is_granted_to(Role::ProjectManager));
        assert!(!Permission::TasksDelete.is_granted_to(Role::ProductOwner));
        assert!(Permission::BacklogManage.is_granted_to(Role::ProductOwner));
    }

    #[test]
    fn names_match_the_serialized_form() {
        for permission in Permission::ALL {
            let serialized = serde_json::to_value(permission).ok();
            assert_eq!(serialized, Some(permission.name().into()));
        }
    }
}
