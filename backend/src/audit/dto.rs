//! Request and response bodies for the audit API.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{
    model::{AuditAction, AuditEvent},
    repository::AuditFilter,
};
use crate::{error::AppResult, pagination::PageRequest, validation::Validator};

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListAuditEventsQuery {
    /// Only events where this user is the actor or the target.
    pub user_id: Option<Uuid>,
    /// Only events about this workspace.
    pub workspace_id: Option<Uuid>,
    /// Only events about this group.
    pub group_id: Option<Uuid>,
    pub action: Option<AuditAction>,
    /// Page size, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from the previous page.
    pub cursor: Option<String>,
}

impl ListAuditEventsQuery {
    pub fn into_parts(self) -> AppResult<(AuditFilter, PageRequest)> {
        let mut validator = Validator::default();
        let page = PageRequest::parse(self.limit, self.cursor.as_deref(), &mut validator)
            .ok_or_else(|| validator.into_error())?;
        let filter = AuditFilter {
            user_id: self.user_id,
            workspace_id: self.workspace_id,
            group_id: self.group_id,
            action: self.action,
        };
        Ok((filter, page))
    }
}

#[derive(Serialize, ToSchema)]
pub struct AuditEventResponse {
    pub id: Uuid,
    #[serde(with = "time::serde::rfc3339")]
    pub occurred_at: OffsetDateTime,
    pub action: AuditAction,
    /// `null` when no logged-in user caused the event.
    pub actor_id: Option<Uuid>,
    pub target_user_id: Option<Uuid>,
    pub workspace_id: Option<Uuid>,
    pub group_id: Option<Uuid>,
    pub ip_address: Option<String>,
    #[schema(value_type = Object)]
    pub details: Value,
}

impl From<AuditEvent> for AuditEventResponse {
    fn from(event: AuditEvent) -> Self {
        Self {
            id: event.id,
            occurred_at: event.occurred_at,
            action: event.action,
            actor_id: event.actor_id,
            target_user_id: event.target_user_id,
            workspace_id: event.workspace_id,
            group_id: event.group_id,
            ip_address: event.ip_address,
            details: event.details,
        }
    }
}
