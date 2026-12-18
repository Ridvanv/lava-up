use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{model::WorkspaceFolder, service::CreateFolder, values::FolderName};
use crate::{error::AppResult, validation::Validator};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateFolderRequest {
    pub name: String,
    pub position: Option<i32>,
}

impl CreateFolderRequest {
    pub fn into_command(self) -> AppResult<CreateFolder> {
        let mut v = Validator::default();
        let name = v.check("name", FolderName::parse(&self.name));
        let Some(name) = name else {
            return Err(v.into_error());
        };
        Ok(CreateFolder {
            name,
            position: self.position.unwrap_or(0),
        })
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateFolderRequest {
    pub name: Option<String>,
    pub position: Option<i32>,
}

impl UpdateFolderRequest {
    pub fn into_command(self) -> AppResult<super::service::UpdateFolder> {
        let mut v = Validator::default();
        let name = match self.name.as_deref() {
            Some(raw) => v.check("name", FolderName::parse(raw)).map(Some),
            None => Some(None),
        };
        let Some(name) = name else {
            return Err(v.into_error());
        };
        Ok(super::service::UpdateFolder {
            name,
            position: self.position,
        })
    }
}

#[derive(Serialize, ToSchema)]
pub struct FolderResponse {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub name: String,
    pub position: i32,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub archived_at: Option<OffsetDateTime>,
}

impl From<WorkspaceFolder> for FolderResponse {
    fn from(f: WorkspaceFolder) -> Self {
        Self {
            id: f.id,
            workspace_id: f.workspace_id,
            name: f.name,
            position: f.position,
            created_at: f.created_at,
            updated_at: f.updated_at,
            archived_at: f.archived_at,
        }
    }
}
