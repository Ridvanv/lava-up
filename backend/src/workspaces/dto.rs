//! Request and response bodies for the workspaces API.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{
    model::{Workspace, WorkspaceMember},
    service::{CreateWorkspace, UpdateWorkspace},
    tags::dto::TagLabelResponse,
    values::{PointScale, TimeZoneName, WorkspaceDescription, WorkspaceName},
};
use crate::{
    access::model::WorkspaceRole,
    error::{AppError, AppResult},
    http::extract::present,
    users::model::{Role, UserStatus},
    validation::Validator,
};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateWorkspaceRequest {
    #[schema(example = "Engineering")]
    pub name: String,
    pub description: Option<String>,
}

impl CreateWorkspaceRequest {
    pub fn into_command(self) -> AppResult<CreateWorkspace> {
        let mut validator = Validator::default();
        let name = validator.check("name", WorkspaceName::parse(&self.name));
        let description = match self.description.as_deref() {
            Some(raw) => validator.check("description", WorkspaceDescription::parse(raw)),
            None => Some(None),
        };
        let (Some(name), Some(description)) = (name, description) else {
            return Err(validator.into_error());
        };
        Ok(CreateWorkspace { name, description })
    }
}

/// Only the fields present are changed. `"description": null` clears it.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateWorkspaceRequest {
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>)]
    pub description: Option<Option<String>>,
}

impl UpdateWorkspaceRequest {
    pub fn into_command(self) -> AppResult<UpdateWorkspace> {
        let mut validator = Validator::default();
        let name = match self.name.as_deref() {
            Some(raw) => validator.check("name", WorkspaceName::parse(raw)).map(Some),
            None => Some(None),
        };
        let description = match self.description {
            Some(Some(raw)) => validator
                .check("description", WorkspaceDescription::parse(&raw))
                .map(Some),
            Some(None) => Some(Some(None)),
            None => Some(None),
        };
        let (Some(name), Some(description)) = (name, description) else {
            return Err(validator.into_error());
        };
        Ok(UpdateWorkspace { name, description })
    }
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListWorkspacesQuery {
    /// List archived workspaces instead (admins only; ignored for others).
    pub archived: Option<bool>,
    /// Page size, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from the previous page.
    pub cursor: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct WorkspaceResponse {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    /// Set while the workspace is archived.
    #[serde(with = "time::serde::rfc3339::option")]
    pub archived_at: Option<OffsetDateTime>,
    /// Tags the workspace carries, alphabetical.
    pub tags: Vec<TagLabelResponse>,
}

impl From<Workspace> for WorkspaceResponse {
    fn from(workspace: Workspace) -> Self {
        Self {
            id: workspace.id,
            name: workspace.name,
            description: workspace.description,
            created_at: workspace.created_at,
            updated_at: workspace.updated_at,
            archived_at: workspace.archived_at,
            tags: workspace.tags.0.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct WorkspaceMemberResponse {
    pub user_id: Uuid,
    pub email: String,
    pub display_name: String,
    pub role: Role,
    /// Cap applied inside this workspace. Omitted in older clients.
    pub workspace_role: WorkspaceRole,
    pub status: UserStatus,
    #[serde(with = "time::serde::rfc3339")]
    pub added_at: OffsetDateTime,
}

impl From<WorkspaceMember> for WorkspaceMemberResponse {
    fn from(member: WorkspaceMember) -> Self {
        Self {
            user_id: member.user_id,
            email: member.email,
            display_name: member.display_name,
            role: member.role,
            workspace_role: member.workspace_role,
            status: member.status,
            added_at: member.added_at,
        }
    }
}

/// A workspace's story point scale.
#[derive(Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PointScaleBody {
    /// 1 to 20 distinct values from 0 to 100; returned ascending.
    #[schema(example = json!([1, 2, 3, 5, 8, 13, 21]))]
    pub values: Vec<i32>,
}

impl PointScaleBody {
    pub fn into_scale(self) -> AppResult<PointScale> {
        PointScale::parse(self.values).map_err(|message| AppError::field("values", message))
    }
}

/// A workspace's time zone.
#[derive(Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct TimeZoneBody {
    /// An IANA time zone name, such as `Europe/Berlin`. Days (time totals,
    /// date filters) are counted in it; `UTC` by default.
    #[schema(example = "Europe/Berlin")]
    pub time_zone: String,
}

impl TimeZoneBody {
    pub fn into_zone(self) -> AppResult<TimeZoneName> {
        TimeZoneName::parse(&self.time_zone)
            .map_err(|message| AppError::field("time_zone", message))
    }
}
