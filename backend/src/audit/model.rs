//! Audit log domain types.

use std::net::IpAddr;

use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

pub use super::action::AuditAction;
use crate::http::extract::ClientInfo;

/// Who caused an event and from where.
#[derive(Debug, Clone, Copy, Default)]
pub struct AuditContext {
    /// `None` when no logged-in user caused it (lockout, reset link, CLI).
    pub actor_id: Option<Uuid>,
    pub ip: Option<IpAddr>,
}

impl AuditContext {
    pub fn user(actor_id: Uuid, client: &ClientInfo) -> Self {
        Self {
            actor_id: Some(actor_id),
            ip: client.ip,
        }
    }

    pub fn anonymous(client: &ClientInfo) -> Self {
        Self {
            actor_id: None,
            ip: client.ip,
        }
    }

    /// Server-side actions without a request, e.g. the `create-admin` command.
    pub fn system() -> Self {
        Self::default()
    }
}

/// An event to record. `details` must be a JSON object and never contain secrets.
#[derive(Debug)]
pub struct NewAuditEvent {
    pub context: AuditContext,
    pub action: AuditAction,
    pub target_user_id: Option<Uuid>,
    pub workspace_id: Option<Uuid>,
    pub group_id: Option<Uuid>,
    pub details: Value,
}

impl NewAuditEvent {
    /// An event about a user account.
    pub fn new(context: AuditContext, action: AuditAction, target_user_id: Uuid) -> Self {
        Self {
            context,
            action,
            target_user_id: Some(target_user_id),
            workspace_id: None,
            group_id: None,
            details: Value::Object(serde_json::Map::new()),
        }
    }

    /// An event about the whole instance (its settings), with no user or workspace target.
    pub fn instance(context: AuditContext, action: AuditAction) -> Self {
        Self {
            context,
            action,
            target_user_id: None,
            workspace_id: None,
            group_id: None,
            details: Value::Object(serde_json::Map::new()),
        }
    }

    /// An event about a workspace (add `with_target_user` for membership changes).
    pub fn for_workspace(context: AuditContext, action: AuditAction, workspace_id: Uuid) -> Self {
        Self {
            context,
            action,
            target_user_id: None,
            workspace_id: Some(workspace_id),
            group_id: None,
            details: Value::Object(serde_json::Map::new()),
        }
    }

    /// An event about a group; it also records the group's workspace.
    pub fn for_group(
        context: AuditContext,
        action: AuditAction,
        workspace_id: Uuid,
        group_id: Uuid,
    ) -> Self {
        Self {
            group_id: Some(group_id),
            ..Self::for_workspace(context, action, workspace_id)
        }
    }

    pub fn with_target_user(mut self, user_id: Uuid) -> Self {
        self.target_user_id = Some(user_id);
        self
    }

    pub fn with_details(mut self, details: Value) -> Self {
        self.details = details;
        self
    }
}

/// A recorded event.
#[derive(Debug, Clone)]
pub struct AuditEvent {
    pub id: Uuid,
    pub occurred_at: OffsetDateTime,
    pub action: AuditAction,
    pub actor_id: Option<Uuid>,
    pub target_user_id: Option<Uuid>,
    pub workspace_id: Option<Uuid>,
    pub group_id: Option<Uuid>,
    pub ip_address: Option<String>,
    pub details: Value,
}
