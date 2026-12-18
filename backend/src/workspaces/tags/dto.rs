//! Request and response bodies for the tags API.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{
    model::{Tag, TagLabel},
    service::{CreateTag, UpdateTag},
    values::{TagColor, TagName, parse_search},
};
use crate::{error::AppResult, validation::Validator};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateTagRequest {
    #[schema(example = "Backend")]
    pub name: String,
    /// `#rrggbb`; a neutral gray when omitted.
    pub color: Option<String>,
}

impl CreateTagRequest {
    pub fn into_command(self) -> AppResult<CreateTag> {
        let mut validator = Validator::default();
        let name = validator.check("name", TagName::parse(&self.name));
        let color = match self.color.as_deref() {
            Some(raw) => validator.check("color", TagColor::parse(raw)).map(Some),
            None => Some(None),
        };
        let (Some(name), Some(color)) = (name, color) else {
            return Err(validator.into_error());
        };
        Ok(CreateTag { name, color })
    }
}

/// Only the fields present are changed.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateTagRequest {
    pub name: Option<String>,
    pub color: Option<String>,
}

impl UpdateTagRequest {
    pub fn into_command(self) -> AppResult<UpdateTag> {
        let mut validator = Validator::default();
        let name = match self.name.as_deref() {
            Some(raw) => validator.check("name", TagName::parse(raw)).map(Some),
            None => Some(None),
        };
        let color = match self.color.as_deref() {
            Some(raw) => validator.check("color", TagColor::parse(raw)).map(Some),
            None => Some(None),
        };
        let (Some(name), Some(color)) = (name, color) else {
            return Err(validator.into_error());
        };
        Ok(UpdateTag { name, color })
    }
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListTagsQuery {
    /// Only tags whose name contains this text, ignoring case (for pickers).
    #[serde(rename = "q")]
    pub name_contains: Option<String>,
}

impl ListTagsQuery {
    /// The lowercase search text, or `None` for all tags.
    pub fn search(&self) -> AppResult<Option<String>> {
        let mut validator = Validator::default();
        match self.name_contains.as_deref().map(parse_search).transpose() {
            Ok(pattern) => Ok(pattern.flatten()),
            Err(message) => {
                validator.check::<()>("q", Err(message));
                Err(validator.into_error())
            }
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct TagResponse {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub name: String,
    /// `#rrggbb`, lowercase.
    pub color: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<Tag> for TagResponse {
    fn from(tag: Tag) -> Self {
        Self {
            id: tag.id,
            workspace_id: tag.workspace_id,
            name: tag.name,
            color: tag.color,
            created_at: tag.created_at,
            updated_at: tag.updated_at,
        }
    }
}

/// A tag as carried by a workspace, group or task.
#[derive(Serialize, ToSchema)]
pub struct TagLabelResponse {
    pub id: Uuid,
    pub name: String,
    /// `#rrggbb`, lowercase.
    pub color: String,
}

impl From<TagLabel> for TagLabelResponse {
    fn from(label: TagLabel) -> Self {
        Self {
            id: label.id,
            name: label.name,
            color: label.color,
        }
    }
}
