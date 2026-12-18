//! A group's custom field definitions.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{Manager, Reader, complete_list, viewer};
use crate::{
    error::AppResult,
    http::{
        extract::{ApiJson, ApiQuery},
        paths,
    },
    pagination::Paginated,
    tasks::fields::{
        dto::{
            CreateFieldRequest, FieldResponse, ListFieldsQuery, RenameFieldRequest,
            ReorderFieldsRequest,
        },
        service::FieldService,
        values::FieldName,
    },
    validation::Validator,
};

/// A group's fields with their options, in order (all of them; at most 50,
/// so `next_cursor` is always `null`).
#[utoipa::path(
    get, path = paths::fields::GROUP_FIELDS, tag = "fields",
    params(("id" = Uuid, Path, description = "Group id"), ListFieldsQuery),
    responses((status = 200, body = Paginated<FieldResponse>), (status = 404))
)]
pub async fn list(
    State(fields): State<FieldService>,
    caller: Reader,
    Path(group_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<ListFieldsQuery>,
) -> AppResult<Json<Paginated<FieldResponse>>> {
    let rows = fields
        .list(viewer(&caller), group_id, query.archived.unwrap_or(false))
        .await?;
    Ok(Json(complete_list(rows)))
}

/// Add a field to a group. Requires `statuses.manage`.
#[utoipa::path(
    post, path = paths::fields::GROUP_FIELDS, tag = "fields",
    params(("id" = Uuid, Path, description = "Group id")),
    request_body = CreateFieldRequest,
    responses(
        (status = 201, body = FieldResponse), (status = 403), (status = 404),
        (status = 409, description = "Name in use, 50 fields reached, or the group is archived"),
        (status = 422),
    )
)]
pub async fn create(
    State(fields): State<FieldService>,
    caller: Manager,
    Path(group_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateFieldRequest>,
) -> AppResult<(StatusCode, Json<FieldResponse>)> {
    let field = fields
        .create(viewer(&caller), group_id, body.into_command()?)
        .await?;
    Ok((StatusCode::CREATED, Json(field.into())))
}

/// Put the group's active fields in a new order. Requires `statuses.manage`.
#[utoipa::path(
    put, path = paths::fields::GROUP_FIELD_ORDER, tag = "fields",
    params(("id" = Uuid, Path, description = "Group id")),
    request_body = ReorderFieldsRequest,
    responses(
        (status = 200, body = Paginated<FieldResponse>), (status = 403), (status = 404),
        (status = 409), (status = 422),
    )
)]
pub async fn reorder(
    State(fields): State<FieldService>,
    caller: Manager,
    Path(group_id): Path<Uuid>,
    ApiJson(body): ApiJson<ReorderFieldsRequest>,
) -> AppResult<Json<Paginated<FieldResponse>>> {
    let rows = fields
        .reorder(viewer(&caller), group_id, &body.field_ids)
        .await?;
    Ok(Json(complete_list(rows)))
}

/// One field with its options.
#[utoipa::path(
    get, path = paths::fields::ITEM, tag = "fields",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = FieldResponse), (status = 404))
)]
pub async fn get(
    State(fields): State<FieldService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<FieldResponse>> {
    Ok(Json(fields.get(viewer(&caller), id).await?.into()))
}

/// Rename a field (its kind never changes). Requires `statuses.manage`.
#[utoipa::path(
    patch, path = paths::fields::ITEM, tag = "fields",
    params(("id" = Uuid, Path)),
    request_body = RenameFieldRequest,
    responses(
        (status = 200, body = FieldResponse), (status = 403), (status = 404),
        (status = 409, description = "Name in use, or the group is archived"), (status = 422),
    )
)]
pub async fn rename(
    State(fields): State<FieldService>,
    caller: Manager,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<RenameFieldRequest>,
) -> AppResult<Json<FieldResponse>> {
    let mut validator = Validator::default();
    let name = validator
        .check("name", FieldName::parse(&body.name))
        .ok_or_else(|| validator.into_error())?;
    Ok(Json(fields.rename(viewer(&caller), id, name).await?.into()))
}

/// Archive a field: hidden from tasks, values kept. Requires `statuses.manage`.
#[utoipa::path(
    post, path = paths::fields::ARCHIVE, tag = "fields",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = FieldResponse), (status = 403), (status = 404), (status = 409))
)]
pub async fn archive(
    State(fields): State<FieldService>,
    caller: Manager,
    Path(id): Path<Uuid>,
) -> AppResult<Json<FieldResponse>> {
    Ok(Json(fields.archive(viewer(&caller), id).await?.into()))
}

/// Restore an archived field with its values. Requires `statuses.manage`.
#[utoipa::path(
    post, path = paths::fields::RESTORE, tag = "fields",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = FieldResponse), (status = 403), (status = 404), (status = 409))
)]
pub async fn restore(
    State(fields): State<FieldService>,
    caller: Manager,
    Path(id): Path<Uuid>,
) -> AppResult<Json<FieldResponse>> {
    Ok(Json(fields.restore(viewer(&caller), id).await?.into()))
}

/// Delete a field with its options and every task's value. Requires
/// `statuses.manage`.
#[utoipa::path(
    delete, path = paths::fields::ITEM, tag = "fields",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403), (status = 404), (status = 409))
)]
pub async fn delete(
    State(fields): State<FieldService>,
    caller: Manager,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    fields.delete(viewer(&caller), id).await?;
    Ok(StatusCode::NO_CONTENT)
}
