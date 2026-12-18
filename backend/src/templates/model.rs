use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, sqlx::Type, PartialEq, Eq)]
#[sqlx(type_name = "workspaces.template_kind", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum TemplateKind {
    Task,
    Checklist,
    StatusSet,
    Doc,
    TodoList,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Template {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub kind: TemplateKind,
    pub name: String,
    pub description: Option<String>,
    pub payload: Value,
    pub created_by: Option<Uuid>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
    pub archived_at: Option<OffsetDateTime>,
}
