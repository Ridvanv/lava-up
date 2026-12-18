//! Request and response bodies for the custom fields API.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::{
    model::{Field, FieldKind, FieldOption},
    service::CreateField,
    values::{FieldName, NewOption, OptionColor},
};
use crate::{
    access::model::FieldVisibility, error::AppResult, tasks::model::PlainFieldValue,
    validation::Validator,
};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateFieldRequest {
    #[schema(example = "Story points")]
    pub name: String,
    /// Fixed once created.
    pub kind: FieldKind,
    /// First options; only for `dropdown` and `labels` fields.
    #[serde(default)]
    pub options: Vec<OptionRequest>,
}

/// A new option. Gray when no color is given.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct OptionRequest {
    #[schema(example = "Backend")]
    pub name: String,
    /// `#rrggbb`.
    pub color: Option<String>,
}

impl OptionRequest {
    fn parse(&self, validator: &mut Validator, field: &'static str) -> Option<NewOption> {
        let name = validator.check(field, FieldName::parse(&self.name));
        let color = match self.color.as_deref() {
            Some(raw) => validator.check(field, OptionColor::parse(raw)),
            None => Some(OptionColor::default_color()),
        };
        Some(NewOption {
            name: name?,
            color: color?,
        })
    }

    pub fn into_option(self) -> AppResult<NewOption> {
        let mut validator = Validator::default();
        self.parse(&mut validator, "name")
            .ok_or_else(|| validator.into_error())
    }
}

impl CreateFieldRequest {
    pub fn into_command(self) -> AppResult<CreateField> {
        let mut validator = Validator::default();
        let name = validator.check("name", FieldName::parse(&self.name));
        let options: Vec<Option<NewOption>> = self
            .options
            .iter()
            .map(|option| option.parse(&mut validator, "options"))
            .collect();
        let (Some(name), Some(options)) = (name, options.into_iter().collect::<Option<Vec<_>>>())
        else {
            return Err(validator.into_error());
        };
        Ok(CreateField {
            name,
            kind: self.kind,
            options,
        })
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RenameFieldRequest {
    pub name: String,
}

/// Only the fields present are changed.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateOptionRequest {
    pub name: Option<String>,
    pub color: Option<String>,
}

impl UpdateOptionRequest {
    pub fn into_parts(self) -> AppResult<(Option<FieldName>, Option<OptionColor>)> {
        let mut validator = Validator::default();
        let name = self
            .name
            .map(|raw| validator.check("name", FieldName::parse(&raw)));
        let color = self
            .color
            .map(|raw| validator.check("color", OptionColor::parse(&raw)));
        match (name, color) {
            (Some(None), _) | (_, Some(None)) => Err(validator.into_error()),
            (name, color) => Ok((name.flatten(), color.flatten())),
        }
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReorderFieldsRequest {
    /// Every active field of the group, in the new order.
    pub field_ids: Vec<Uuid>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReorderOptionsRequest {
    /// Every option of the field, in the new order.
    pub option_ids: Vec<Uuid>,
}

/// The new value, shaped by the field's kind: a string (text, URL, email,
/// date `YYYY-MM-DD`, dropdown option id, user id), a number, a boolean
/// (checkbox) or a list of option ids (labels).
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SetFieldValueRequest {
    #[schema(value_type = PlainFieldValue)]
    pub value: Value,
}

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ListFieldsQuery {
    /// List archived fields instead.
    pub archived: Option<bool>,
}

#[derive(Serialize, ToSchema)]
pub struct FieldResponse {
    pub id: Uuid,
    pub group_id: Uuid,
    pub name: String,
    pub kind: FieldKind,
    pub visibility: FieldVisibility,
    /// Order within the group, 1 first.
    pub position: i32,
    /// Options in order (dropdown and labels fields; empty otherwise).
    pub options: Vec<FieldOptionResponse>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    /// Set while archived.
    #[serde(with = "time::serde::rfc3339::option")]
    pub archived_at: Option<OffsetDateTime>,
}

#[derive(Serialize, ToSchema)]
pub struct FieldOptionResponse {
    pub id: Uuid,
    pub name: String,
    pub color: String,
    pub position: i32,
}

impl From<FieldOption> for FieldOptionResponse {
    fn from(option: FieldOption) -> Self {
        Self {
            id: option.id,
            name: option.name,
            color: option.color,
            position: option.position,
        }
    }
}

impl From<Field> for FieldResponse {
    fn from(field: Field) -> Self {
        Self {
            id: field.id,
            group_id: field.group_id,
            name: field.name,
            kind: field.kind,
            visibility: field.visibility,
            position: field.position,
            options: field.options.into_iter().map(Into::into).collect(),
            created_at: field.created_at,
            updated_at: field.updated_at,
            archived_at: field.archived_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct SpaceFieldOptionResponse {
    pub name: String,
    pub color: String,
}

/// One field as the space sees it: the same name in several lists counts once.
#[derive(Serialize, ToSchema)]
pub struct SpaceFieldResponse {
    pub name: String,
    pub kind: FieldKind,
    /// Every option any list of the space has for it.
    pub options: Vec<SpaceFieldOptionResponse>,
    /// How many of the space's lists have this field.
    pub lists: usize,
}

#[derive(Serialize, ToSchema)]
pub struct SpaceFieldsResponse {
    pub fields: Vec<SpaceFieldResponse>,
    /// Lists in the space (that the caller can see).
    pub total_lists: usize,
}

impl From<crate::tasks::fields::service::SpaceFields> for SpaceFieldsResponse {
    fn from(space: crate::tasks::fields::service::SpaceFields) -> Self {
        Self {
            fields: space
                .fields
                .into_iter()
                .map(|field| SpaceFieldResponse {
                    name: field.name,
                    kind: field.kind,
                    options: field
                        .options
                        .into_iter()
                        .map(|option| SpaceFieldOptionResponse {
                            name: option.name,
                            color: option.color,
                        })
                        .collect(),
                    lists: field.lists,
                })
                .collect(),
            total_lists: space.total_lists,
        }
    }
}

/// Rename a field, found by its current `name`, in every list of the space.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RenameSpaceFieldRequest {
    pub name: String,
    pub new_name: String,
}
