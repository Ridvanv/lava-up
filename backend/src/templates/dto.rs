use crate::{
    error::AppError,
    templates::model::{Template, TemplateKind},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Deserialize, ToSchema)]
pub struct CreateTemplateRequest {
    pub kind: TemplateKind,
    pub name: String,
    pub description: Option<String>,
    pub payload: Value,
}
#[derive(Deserialize, ToSchema)]
pub struct UpdateTemplateRequest {
    pub name: Option<String>,
    pub description: Option<Option<String>>,
    pub payload: Option<Value>,
}
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListTemplatesQuery {
    pub kind: Option<TemplateKind>,
    pub archived: Option<bool>,
}
#[derive(Deserialize, ToSchema)]
pub struct InstantiateTemplateRequest {
    pub target_id: Option<Uuid>,
    pub title: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct TemplateResponse {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub kind: TemplateKind,
    pub name: String,
    pub description: Option<String>,
    pub payload: Value,
    pub created_by: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub archived_at: Option<OffsetDateTime>,
}

impl From<Template> for TemplateResponse {
    fn from(v: Template) -> Self {
        Self {
            id: v.id,
            workspace_id: v.workspace_id,
            kind: v.kind,
            name: v.name,
            description: v.description,
            payload: v.payload,
            created_by: v.created_by,
            created_at: v.created_at,
            updated_at: v.updated_at,
            archived_at: v.archived_at,
        }
    }
}

pub fn clean_name(name: &str) -> Result<String, AppError> {
    let name = name.trim();
    if name.is_empty() || name.len() > 120 {
        return Err(AppError::field(
            "name",
            "name must be between 1 and 120 chars",
        ));
    }
    Ok(name.to_owned())
}
pub fn clean_description(description: Option<String>) -> Result<Option<String>, AppError> {
    Ok(match description {
        Some(d) => {
            let d = d.trim().to_owned();
            if d.len() > 2000 {
                return Err(AppError::field("description", "too long"));
            }
            if d.is_empty() { None } else { Some(d) }
        }
        None => None,
    })
}
