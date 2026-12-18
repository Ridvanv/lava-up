//! Request and response bodies for the checklists API.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    model::{ChecklistItem, ChecklistWithItems},
    service::{NewItem, UpdateItem},
    values::{ChecklistName, ItemText},
};
use crate::{error::AppResult, http::extract::present, validation::Validator};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ChecklistNameRequest {
    #[schema(example = "Release")]
    pub name: String,
}

impl ChecklistNameRequest {
    pub fn into_name(self) -> AppResult<ChecklistName> {
        let mut validator = Validator::default();
        validator
            .check("name", ChecklistName::parse(&self.name))
            .ok_or_else(|| validator.into_error())
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReorderChecklistsRequest {
    /// Every checklist of the task, in the new order.
    pub checklist_ids: Vec<Uuid>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateItemRequest {
    #[schema(example = "Update the changelog")]
    pub text: String,
    /// Nests the item under this top-level item of the same checklist.
    pub parent_item_id: Option<Uuid>,
    /// A member of the task's group.
    pub assignee_id: Option<Uuid>,
}

impl CreateItemRequest {
    pub fn into_command(self) -> AppResult<NewItem> {
        let mut validator = Validator::default();
        let text = validator
            .check("text", ItemText::parse(&self.text))
            .ok_or_else(|| validator.into_error())?;
        Ok(NewItem {
            text,
            parent_item_id: self.parent_item_id,
            assignee_id: self.assignee_id,
        })
    }
}

/// Only the fields present are changed; `"assignee_id": null` unassigns.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateItemRequest {
    pub text: Option<String>,
    pub done: Option<bool>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<Uuid>)]
    pub assignee_id: Option<Option<Uuid>>,
}

impl UpdateItemRequest {
    pub fn into_command(self) -> AppResult<UpdateItem> {
        let mut validator = Validator::default();
        let text = match self.text.as_deref() {
            Some(raw) => Some(
                validator
                    .check("text", ItemText::parse(raw))
                    .ok_or_else(|| validator.into_error())?,
            ),
            None => None,
        };
        Ok(UpdateItem {
            text,
            done: self.done,
            assignee_id: self.assignee_id,
        })
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReorderItemsRequest {
    /// Whose nested items to order; `null` or omitted for the top-level items.
    #[serde(default)]
    pub parent_item_id: Option<Uuid>,
    /// Every item with that parent, in the new order.
    pub item_ids: Vec<Uuid>,
}

/// A checklist with its items as a tree (top-level items with their nested
/// items), both in order.
#[derive(Serialize, ToSchema)]
pub struct ChecklistResponse {
    pub id: Uuid,
    pub task_id: Uuid,
    pub name: String,
    pub position: i32,
    pub items: Vec<ChecklistItemResponse>,
}

/// A top-level checklist item with its nested items.
#[derive(Serialize, ToSchema)]
pub struct ChecklistItemResponse {
    #[serde(flatten)]
    pub item: NestedChecklistItemResponse,
    /// Nested items, in order (one level: they have no items of their own).
    pub items: Vec<NestedChecklistItemResponse>,
}

/// A checklist item's own fields (a nested item is only this).
#[derive(Serialize, ToSchema)]
pub struct NestedChecklistItemResponse {
    pub id: Uuid,
    pub text: String,
    pub done: bool,
    #[serde(with = "time::serde::rfc3339::option")]
    pub done_at: Option<OffsetDateTime>,
    pub done_by: Option<Uuid>,
    pub assignee_id: Option<Uuid>,
    pub position: i32,
}

impl From<ChecklistItem> for NestedChecklistItemResponse {
    fn from(item: ChecklistItem) -> Self {
        Self {
            id: item.id,
            text: item.text,
            done: item.done,
            done_at: item.done_at,
            done_by: item.done_by,
            assignee_id: item.assignee_id,
            position: item.position,
        }
    }
}

impl From<ChecklistWithItems> for ChecklistResponse {
    fn from(entry: ChecklistWithItems) -> Self {
        let (top_level, nested): (Vec<_>, Vec<_>) = entry
            .items
            .into_iter()
            .partition(|item| item.parent_item_id.is_none());
        let items = top_level
            .into_iter()
            .map(|item| {
                let children = nested
                    .iter()
                    .filter(|child| child.parent_item_id == Some(item.id))
                    .cloned()
                    .map(Into::into)
                    .collect();
                ChecklistItemResponse {
                    item: item.into(),
                    items: children,
                }
            })
            .collect();
        Self {
            id: entry.checklist.id,
            task_id: entry.checklist.task_id,
            name: entry.checklist.name,
            position: entry.checklist.position,
            items,
        }
    }
}
