//! Permission guards: `Authorized<P>` in a handler signature requires a logged-in
//! user whose role grants permission `P`.
//!
//! Why marker types instead of a runtime check inside each handler: the required
//! permission is visible in the handler signature, and a handler cannot forget the
//! check, because it cannot get the session without passing it.

use std::{marker::PhantomData, sync::Arc};

use axum::{
    extract::{FromRef, FromRequestParts},
    http::request::Parts,
};

use super::AuthSession;
use crate::{
    auth::{permission::Permission, service::AuthService},
    config::Config,
    error::AppError,
};

/// Links a marker type to the permission it stands for.
pub trait RequiredPermission {
    const PERMISSION: Permission;
}

/// The caller's session, after checking that their role grants `P::PERMISSION`.
pub struct Authorized<P: RequiredPermission> {
    pub session: AuthSession,
    permission: PhantomData<P>,
}

impl<P: RequiredPermission> Authorized<P> {
    /// A viewer carrying the permission this handler was already checked for,
    /// so workspace caps can narrow it further down the stack.
    pub fn viewer(&self) -> crate::workspaces::model::Viewer {
        crate::workspaces::model::Viewer::for_permission::<P>(&self.session)
    }
}

impl<S, P> FromRequestParts<S> for Authorized<P>
where
    AuthService: FromRef<S>,
    Arc<Config>: FromRef<S>,
    S: Send + Sync,
    P: RequiredPermission,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let session = AuthSession::from_request_parts(parts, state).await?;
        if !session.has_permission(P::PERMISSION) {
            tracing::warn!(user_id = %session.user.id, permission = P::PERMISSION.name(),
                "permission denied");
            return Err(AppError::Forbidden);
        }
        Ok(Self {
            session,
            permission: PhantomData,
        })
    }
}

/// Marker types for the permissions that endpoints currently require.
/// Add one when an endpoint needs a permission that has no marker yet.
pub mod require {
    use super::{Permission, RequiredPermission};

    pub struct ViewUsers;
    impl RequiredPermission for ViewUsers {
        const PERMISSION: Permission = Permission::UsersView;
    }

    pub struct ManageUsers;
    impl RequiredPermission for ManageUsers {
        const PERMISSION: Permission = Permission::UsersManage;
    }

    pub struct ViewAudit;
    impl RequiredPermission for ViewAudit {
        const PERMISSION: Permission = Permission::AuditView;
    }

    pub struct ViewWork;
    impl RequiredPermission for ViewWork {
        const PERMISSION: Permission = Permission::WorkView;
    }

    pub struct ManageWorkspaces;
    impl RequiredPermission for ManageWorkspaces {
        const PERMISSION: Permission = Permission::WorkspacesManage;
    }

    pub struct ManageGroups;
    impl RequiredPermission for ManageGroups {
        const PERMISSION: Permission = Permission::GroupsManage;
    }

    pub struct ManageStatuses;
    impl RequiredPermission for ManageStatuses {
        const PERMISSION: Permission = Permission::StatusesManage;
    }

    pub struct ManageSprints;
    impl RequiredPermission for ManageSprints {
        const PERMISSION: Permission = Permission::SprintsManage;
    }

    pub struct ManageBacklog;
    impl RequiredPermission for ManageBacklog {
        const PERMISSION: Permission = Permission::BacklogManage;
    }

    pub struct ManageTasks;
    impl RequiredPermission for ManageTasks {
        const PERMISSION: Permission = Permission::TasksManage;
    }

    /// Editing a task the caller is assigned to; holders of `tasks.manage`
    /// may edit any task (decided by the tasks service).
    pub struct UpdateAssignedTasks;
    impl RequiredPermission for UpdateAssignedTasks {
        const PERMISSION: Permission = Permission::TasksUpdateAssigned;
    }

    pub struct DeleteTasks;
    impl RequiredPermission for DeleteTasks {
        const PERMISSION: Permission = Permission::TasksDelete;
    }

    pub struct ManageShares;
    impl RequiredPermission for ManageShares {
        const PERMISSION: Permission = Permission::SharesManage;
    }
}
