//! Workspace caps over the global permission matrix.
//!
//! A workspace role never grants a permission the global role lacks. Global
//! administration stays global; every other permission is intersected with the
//! membership's cap. `manage` narrows nothing, so existing memberships keep
//! their current behaviour.

use crate::{auth::Permission, users::model::Role};

use super::model::WorkspaceRole;

/// These permissions are about the account or the whole application, not one
/// workspace, so a workspace cap cannot remove them.
const GLOBAL_ONLY: [Permission; 4] = [
    Permission::UsersView,
    Permission::UsersManage,
    Permission::AuditView,
    Permission::WorkspacesManage,
];

/// Whether a caller with this global role and workspace cap holds `permission`.
pub fn is_allowed(global: Role, cap: Option<WorkspaceRole>, permission: Permission) -> bool {
    if !permission.is_granted_to(global) {
        return false;
    }
    if global == Role::Admin || GLOBAL_ONLY.contains(&permission) {
        return true;
    }
    match cap.unwrap_or(WorkspaceRole::Manage) {
        WorkspaceRole::Manage => true,
        WorkspaceRole::Edit => matches!(
            permission,
            Permission::WorkView | Permission::TasksUpdateAssigned
        ),
        WorkspaceRole::View => matches!(permission, Permission::WorkView),
    }
}

/// All permissions the caller holds with this cap, in the stable matrix order.
pub fn effective(global: Role, cap: Option<WorkspaceRole>) -> Vec<Permission> {
    Permission::ALL
        .into_iter()
        .filter(|permission| is_allowed(global, cap, *permission))
        .collect()
}

/// Whether a field with this visibility is readable/writable by the caller.
pub fn can_see_field(cap: Option<WorkspaceRole>, global: Role, manager_only: bool) -> bool {
    !manager_only || global == Role::Admin || cap == Some(WorkspaceRole::Manage)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cap_never_grants_what_the_global_role_lacks() {
        for permission in Permission::ALL {
            for role in [
                Role::Admin,
                Role::ProjectManager,
                Role::ProductOwner,
                Role::Developer,
            ] {
                for cap in [
                    None,
                    Some(WorkspaceRole::View),
                    Some(WorkspaceRole::Edit),
                    Some(WorkspaceRole::Manage),
                ] {
                    assert!(
                        !is_allowed(role, cap, permission) || permission.is_granted_to(role),
                        "{permission:?} was granted to {role:?} with cap {cap:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn tiers_narrow_work_permissions_but_not_global_administration() {
        let view = effective(Role::ProjectManager, Some(WorkspaceRole::View));
        assert_eq!(view, [Permission::UsersView, Permission::WorkView]);
        let edit = effective(Role::ProjectManager, Some(WorkspaceRole::Edit));
        assert!(edit.contains(&Permission::TasksUpdateAssigned));
        assert!(!edit.contains(&Permission::GroupsManage));
        assert_eq!(
            effective(Role::Admin, Some(WorkspaceRole::View)),
            crate::auth::permission::permissions_for(Role::Admin)
        );
    }
}
