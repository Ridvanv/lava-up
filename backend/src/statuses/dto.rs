//! Request and response bodies for the statuses API.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{
    model::{Status, StatusCategory},
    service::{CreateStatus, UpdateStatus},
    values::{StatusColor, StatusName},
};
use crate::{error::AppResult, validation::Validator};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateStatusRequest {
    #[schema(example = "Blocked")]
    pub name: String,
    /// `#rrggbb`.
    #[schema(example = "#ef4444")]
    pub color: String,
    pub category: StatusCategory,
    /// Whoever moves a task into this status must write what they did.
    #[serde(default)]
    pub requires_note: bool,
}

impl CreateStatusRequest {
    pub fn into_command(self) -> AppResult<CreateStatus> {
        let mut validator = Validator::default();
        let name = validator.check("name", StatusName::parse(&self.name));
        let color = validator.check("color", StatusColor::parse(&self.color));
        let (Some(name), Some(color)) = (name, color) else {
            return Err(validator.into_error());
        };
        Ok(CreateStatus {
            name,
            color,
            category: self.category,
            requires_note: self.requires_note,
        })
    }
}

/// Only the fields present are changed. `"is_default": true` makes this the
/// group's default status (the previous default stops being one); `false` is
/// rejected, because a group always has a default.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateStatusRequest {
    pub name: Option<String>,
    pub color: Option<String>,
    pub category: Option<StatusCategory>,
    pub is_default: Option<bool>,
    pub requires_note: Option<bool>,
}

impl UpdateStatusRequest {
    pub fn into_command(self) -> AppResult<UpdateStatus> {
        let mut validator = Validator::default();
        let name = match self.name.as_deref() {
            Some(raw) => validator.check("name", StatusName::parse(raw)).map(Some),
            None => Some(None),
        };
        let color = match self.color.as_deref() {
            Some(raw) => validator.check("color", StatusColor::parse(raw)).map(Some),
            None => Some(None),
        };
        let make_default = validator.check(
            "is_default",
            match self.is_default {
                Some(false) => Err("make another status the default instead".to_owned()),
                other => Ok(other == Some(true)),
            },
        );
        let (Some(name), Some(color), Some(make_default)) = (name, color, make_default) else {
            return Err(validator.into_error());
        };
        Ok(UpdateStatus {
            name,
            color,
            category: self.category,
            requires_note: self.requires_note,
            make_default,
        })
    }
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListStatusesQuery {
    /// List the archived statuses instead of the active ones.
    pub archived: Option<bool>,
}

/// The group's active statuses in their new order.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReorderStatusesRequest {
    /// Every active status of the group, each exactly once, first column first.
    pub status_ids: Vec<Uuid>,
}

#[derive(Serialize, ToSchema)]
pub struct StatusResponse {
    pub id: Uuid,
    pub group_id: Uuid,
    pub name: String,
    /// `#rrggbb`, lowercase.
    pub color: String,
    pub category: StatusCategory,
    /// Board order within the group, 1 first.
    pub position: i32,
    /// The status new tasks get. Exactly one per group.
    pub is_default: bool,
    /// Moving a task into this status needs a work note.
    pub requires_note: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    /// Set while archived.
    #[serde(with = "time::serde::rfc3339::option")]
    pub archived_at: Option<OffsetDateTime>,
}

impl From<Status> for StatusResponse {
    fn from(status: Status) -> Self {
        Self {
            id: status.id,
            group_id: status.group_id,
            name: status.name,
            color: status.color,
            category: status.category,
            position: status.position,
            is_default: status.is_default,
            requires_note: status.requires_note,
            created_at: status.created_at,
            updated_at: status.updated_at,
            archived_at: status.archived_at,
        }
    }
}

/// One status as the space sees it: the same name in several lists counts once.
#[derive(Serialize, ToSchema)]
pub struct SpaceStatusResponse {
    pub name: String,
    pub color: String,
    pub category: StatusCategory,
    pub requires_note: bool,
    /// How many of the space's lists have this status.
    pub lists: usize,
}

/// A space's workflow: every status used in its lists, by stage and usual order.
#[derive(Serialize, ToSchema)]
pub struct SpaceWorkflowResponse {
    pub statuses: Vec<SpaceStatusResponse>,
    /// Lists in the space (that the caller can see).
    pub total_lists: usize,
}

impl From<crate::statuses::service::SpaceWorkflow> for SpaceWorkflowResponse {
    fn from(workflow: crate::statuses::service::SpaceWorkflow) -> Self {
        Self {
            statuses: workflow
                .statuses
                .into_iter()
                .map(|status| SpaceStatusResponse {
                    name: status.name,
                    color: status.color,
                    category: status.category,
                    requires_note: status.requires_note,
                    lists: status.lists,
                })
                .collect(),
            total_lists: workflow.total_lists,
        }
    }
}

/// Edit a status in every list of the space, found by its current `name`.
#[derive(Deserialize, ToSchema)]
pub struct UpdateSpaceStatusRequest {
    /// The status's current name (any case).
    pub name: String,
    pub new_name: Option<String>,
    pub color: Option<String>,
    pub category: Option<StatusCategory>,
    pub requires_note: Option<bool>,
}

impl UpdateSpaceStatusRequest {
    pub fn into_parts(self) -> AppResult<(StatusName, UpdateStatus)> {
        let mut validator = Validator::default();
        let current = validator.check("name", StatusName::parse(&self.name));
        let new_name = match self.new_name.as_deref() {
            Some(raw) => validator
                .check("new_name", StatusName::parse(raw))
                .map(Some),
            None => Some(None),
        };
        let color = match self.color.as_deref() {
            Some(raw) => validator.check("color", StatusColor::parse(raw)).map(Some),
            None => Some(None),
        };
        let (Some(current), Some(name), Some(color)) = (current, new_name, color) else {
            return Err(validator.into_error());
        };
        Ok((
            current,
            UpdateStatus {
                name,
                color,
                category: self.category,
                requires_note: self.requires_note,
                make_default: false,
            },
        ))
    }
}
