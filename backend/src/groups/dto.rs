//! Request and response bodies for the groups API.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{
    model::{Group, GroupMember},
    service::{CreateGroup, UpdateGroup},
    values::{GroupDescription, GroupKey, GroupName},
};
use crate::{
    error::AppResult,
    http::extract::present,
    users::model::{Role, UserStatus},
    validation::Validator,
    workspaces::tags::dto::TagLabelResponse,
};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateGroupRequest {
    #[schema(example = "Backend team")]
    pub name: String,
    /// Prefix of the group's task keys: 2 to 10 letters and digits, starting
    /// with a letter; stored uppercase. Unique in the workspace and permanent.
    #[schema(example = "WEB")]
    pub key: String,
    /// Workspace folder to place the group in; `null`/omitted means root.
    pub folder_id: Option<Uuid>,
    pub description: Option<String>,
}

impl CreateGroupRequest {
    pub fn into_command(self) -> AppResult<CreateGroup> {
        let mut validator = Validator::default();
        let name = validator.check("name", GroupName::parse(&self.name));
        let key = validator.check("key", GroupKey::parse(&self.key));
        let description = match self.description.as_deref() {
            Some(raw) => validator.check("description", GroupDescription::parse(raw)),
            None => Some(None),
        };
        let (Some(name), Some(key), Some(description)) = (name, key, description) else {
            return Err(validator.into_error());
        };
        Ok(CreateGroup {
            name,
            key,
            folder_id: self.folder_id,
            description,
        })
    }
}

/// Only the fields present are changed. `"description": null` clears it.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateGroupRequest {
    pub name: Option<String>,
    /// Move the group to a folder, or to root with `null`.
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<Uuid>)]
    pub folder_id: Option<Option<Uuid>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<String>)]
    pub description: Option<Option<String>>,
}

impl UpdateGroupRequest {
    pub fn into_command(self) -> AppResult<UpdateGroup> {
        let mut validator = Validator::default();
        let name = match self.name.as_deref() {
            Some(raw) => validator.check("name", GroupName::parse(raw)).map(Some),
            None => Some(None),
        };
        let description = match self.description {
            Some(Some(raw)) => validator
                .check("description", GroupDescription::parse(&raw))
                .map(Some),
            Some(None) => Some(Some(None)),
            None => Some(None),
        };
        let (Some(name), Some(description)) = (name, description) else {
            return Err(validator.into_error());
        };
        Ok(UpdateGroup {
            name,
            folder_id: self.folder_id,
            description,
        })
    }
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListGroupsQuery {
    /// List archived groups instead (admins only; ignored for others).
    pub archived: Option<bool>,
    /// Only groups carrying this tag.
    pub tag_id: Option<Uuid>,
    /// Page size, 1 to 100, default 50.
    pub limit: Option<i64>,
    /// `next_cursor` from the previous page.
    pub cursor: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct GroupResponse {
    pub id: Uuid,
    pub workspace_id: Uuid,
    /// Workspace folder; `null` means workspace root.
    pub folder_id: Option<Uuid>,
    pub name: String,
    /// Prefix of the group's task keys (`WEB` in `WEB-142`); never changes.
    pub key: String,
    pub description: Option<String>,
    /// Number of members.
    pub member_count: i64,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    /// Set while the group is archived.
    #[serde(with = "time::serde::rfc3339::option")]
    pub archived_at: Option<OffsetDateTime>,
    /// Tags the group carries, alphabetical.
    pub tags: Vec<TagLabelResponse>,
}

impl From<Group> for GroupResponse {
    fn from(group: Group) -> Self {
        Self {
            id: group.id,
            workspace_id: group.workspace_id,
            folder_id: group.folder_id,
            name: group.name,
            key: group.key,
            description: group.description,
            member_count: group.member_count,
            created_at: group.created_at,
            updated_at: group.updated_at,
            archived_at: group.archived_at,
            tags: group.tags.0.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct GroupMemberResponse {
    pub user_id: Uuid,
    pub email: String,
    pub display_name: String,
    pub role: Role,
    pub status: UserStatus,
    #[serde(with = "time::serde::rfc3339")]
    pub added_at: OffsetDateTime,
    /// Added to the list one by one. `false`: only in through one of `team_ids`.
    pub direct: bool,
    /// The teams on the list that this person is in through.
    pub team_ids: Vec<Uuid>,
}

impl From<GroupMember> for GroupMemberResponse {
    fn from(member: GroupMember) -> Self {
        Self {
            user_id: member.user_id,
            email: member.email,
            display_name: member.display_name,
            role: member.role,
            status: member.status,
            added_at: member.added_at,
            direct: member.direct,
            team_ids: member.team_ids,
        }
    }
}
