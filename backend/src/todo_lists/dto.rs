use crate::{
    error::AppError,
    todo_lists::model::{TodoItem, TodoList},
};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Deserialize, ToSchema)]
pub struct CreateTodoListRequest {
    pub name: String,
    pub description: Option<String>,
}
#[derive(Deserialize, ToSchema)]
pub struct UpdateTodoListRequest {
    pub name: Option<String>,
    pub description: Option<Option<String>>,
}
#[derive(Deserialize, ToSchema)]
pub struct CreateTodoItemRequest {
    pub text: String,
}
#[derive(Deserialize, ToSchema)]
pub struct UpdateTodoItemRequest {
    pub text: Option<String>,
    pub done: Option<bool>,
}
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListTodoListsQuery {
    pub archived: Option<bool>,
}

#[derive(Serialize, ToSchema)]
pub struct TodoListResponse {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_by: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub archived_at: Option<OffsetDateTime>,
}

impl From<TodoList> for TodoListResponse {
    fn from(v: TodoList) -> Self {
        Self {
            id: v.id,
            workspace_id: v.workspace_id,
            name: v.name,
            description: v.description,
            created_by: v.created_by,
            created_at: v.created_at,
            updated_at: v.updated_at,
            archived_at: v.archived_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct TodoItemResponse {
    pub id: Uuid,
    pub todo_list_id: Uuid,
    pub workspace_id: Uuid,
    pub text: String,
    pub done: bool,
    pub position: i32,
    pub created_by: Option<Uuid>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<TodoItem> for TodoItemResponse {
    fn from(v: TodoItem) -> Self {
        Self {
            id: v.id,
            todo_list_id: v.todo_list_id,
            workspace_id: v.workspace_id,
            text: v.text,
            done: v.done,
            position: v.position,
            created_by: v.created_by,
            created_at: v.created_at,
            updated_at: v.updated_at,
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
pub fn clean_text(text: &str) -> Result<String, AppError> {
    let text = text.trim();
    if text.is_empty() || text.len() > 500 {
        return Err(AppError::field(
            "text",
            "text must be between 1 and 500 chars",
        ));
    }
    Ok(text.to_owned())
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
