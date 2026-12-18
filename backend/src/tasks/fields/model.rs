//! Custom field domain types.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::access::model::FieldVisibility;

/// Most fields one group can have (archived ones included).
pub const MAX_FIELDS_PER_GROUP: i64 = 50;
/// Most options one dropdown or labels field can have.
pub const MAX_OPTIONS_PER_FIELD: i64 = 100;

/// What a field holds. Fixed when the field is created. Stored as the
/// `custom_field_kind` Postgres enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "tasks.custom_field_kind", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    /// Free text, line breaks allowed (up to 5,000 characters).
    Text,
    /// A finite number.
    Number,
    /// `YYYY-MM-DD`.
    Date,
    Checkbox,
    /// An `http` or `https` URL.
    Url,
    Email,
    /// One option of the field.
    Dropdown,
    /// Several options of the field.
    Labels,
    /// A member of the task's group.
    User,
}

impl FieldKind {
    /// Kinds whose fields have options.
    pub fn has_options(self) -> bool {
        matches!(self, Self::Dropdown | Self::Labels)
    }

    /// Kinds a task list can be sorted by.
    pub fn is_sortable(self) -> bool {
        matches!(
            self,
            Self::Number | Self::Date | Self::Checkbox | Self::Dropdown
        )
    }
}

/// A custom field of a group, with its options (empty for kinds without
/// options). Serializable so a group's fields can be cached.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Field {
    pub id: Uuid,
    pub group_id: Uuid,
    pub name: String,
    pub kind: FieldKind,
    pub visibility: FieldVisibility,
    /// Order within the group, 1 first.
    pub position: i32,
    pub options: Vec<FieldOption>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    /// Set while archived: hidden from tasks, values kept.
    #[serde(with = "time::serde::rfc3339::option")]
    pub archived_at: Option<OffsetDateTime>,
}

impl Field {
    pub fn is_archived(&self) -> bool {
        self.archived_at.is_some()
    }

    pub fn option(&self, id: Uuid) -> Option<&FieldOption> {
        self.options.iter().find(|option| option.id == id)
    }
}

/// A field row without its options.
#[derive(Debug, Clone)]
pub struct FieldRow {
    pub id: Uuid,
    pub group_id: Uuid,
    pub name: String,
    pub kind: FieldKind,
    pub visibility: FieldVisibility,
    pub position: i32,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
    pub archived_at: Option<OffsetDateTime>,
}

/// One choice of a dropdown or labels field.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldOption {
    pub id: Uuid,
    pub field_id: Uuid,
    pub name: String,
    /// Lowercase `#rrggbb`.
    pub color: String,
    /// Order within the field, 1 first.
    pub position: i32,
}

/// Puts options (sorted by field and position) under their fields. Options are
/// moved, not cloned; an option whose field is not in `rows` is dropped.
pub fn assemble(rows: Vec<FieldRow>, options: Vec<FieldOption>) -> Vec<Field> {
    let mut options_by_field: HashMap<Uuid, Vec<FieldOption>> = HashMap::new();
    for option in options {
        options_by_field
            .entry(option.field_id)
            .or_default()
            .push(option);
    }
    rows.into_iter()
        .map(|row| Field {
            options: options_by_field.remove(&row.id).unwrap_or_default(),
            id: row.id,
            group_id: row.group_id,
            name: row.name,
            kind: row.kind,
            visibility: row.visibility,
            position: row.position,
            created_at: row.created_at,
            updated_at: row.updated_at,
            archived_at: row.archived_at,
        })
        .collect()
}
