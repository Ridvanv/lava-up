//! Field filter/sort validation for task listing.

use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    tasks::{
        fields::{model::Field, service::load_field, value::parse_filter},
        filter::{FieldFilter, RequestedFieldFilter},
    },
};

/// An active field of the group, or `422` on `parameter`.
async fn group_field(
    db: &PgPool,
    group_id: Uuid,
    field_id: Uuid,
    parameter: &'static str,
    include_manager_fields: bool,
) -> AppResult<Field> {
    let mut connection = db.acquire().await?;
    let invalid = || AppError::field(parameter, "must be an active custom field of this group");
    let field = match load_field(&mut connection, field_id).await {
        Ok(field) => field,
        Err(AppError::NotFound) => return Err(invalid()),
        Err(error) => return Err(error),
    };
    if field.group_id != group_id
        || field.is_archived()
        || (!include_manager_fields
            && field.visibility == crate::access::model::FieldVisibility::Manager)
    {
        return Err(invalid());
    }
    Ok(field)
}

pub(super) async fn resolve_field_filter(
    db: &PgPool,
    group_id: Uuid,
    include_manager_fields: bool,
    requested: RequestedFieldFilter,
) -> AppResult<FieldFilter> {
    let field = group_field(
        db,
        group_id,
        requested.field_id,
        "field_id",
        include_manager_fields,
    )
    .await?;
    let value = match requested.value.as_deref() {
        Some(raw) => Some(
            parse_filter(field.kind, raw)
                .map_err(|message| AppError::field("field_value", message))?,
        ),
        None => None,
    };
    Ok(FieldFilter {
        field_id: field.id,
        value,
    })
}

pub(super) async fn ensure_sortable_field(
    db: &PgPool,
    group_id: Uuid,
    include_manager_fields: bool,
    field_id: Uuid,
) -> AppResult<()> {
    let field = group_field(
        db,
        group_id,
        field_id,
        "sort_field_id",
        include_manager_fields,
    )
    .await?;
    if !field.kind.is_sortable() {
        return Err(AppError::field(
            "sort_field_id",
            "only number, date, checkbox and dropdown fields can be sorted by",
        ));
    }
    Ok(())
}
