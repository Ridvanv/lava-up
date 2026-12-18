//! Options of dropdown and labels fields. Each change returns the field.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use super::{Manager, viewer};
use crate::{
    error::AppResult,
    http::{extract::ApiJson, paths},
    tasks::fields::{
        dto::{FieldResponse, OptionRequest, ReorderOptionsRequest, UpdateOptionRequest},
        service::FieldService,
    },
};

/// Add an option to a dropdown or labels field. Requires `statuses.manage`.
#[utoipa::path(
    post, path = paths::fields::OPTIONS, tag = "fields",
    params(("id" = Uuid, Path, description = "Field id")),
    request_body = OptionRequest,
    responses(
        (status = 200, body = FieldResponse), (status = 403), (status = 404),
        (status = 409, description = "Not a dropdown or labels field, name in use, 100 options reached, or archived group"),
        (status = 422),
    )
)]
pub async fn create(
    State(fields): State<FieldService>,
    caller: Manager,
    Path(field_id): Path<Uuid>,
    ApiJson(body): ApiJson<OptionRequest>,
) -> AppResult<Json<FieldResponse>> {
    let field = fields
        .add_option(viewer(&caller), field_id, body.into_option()?)
        .await?;
    Ok(Json(field.into()))
}

/// Rename or recolor an option. Requires `statuses.manage`.
#[utoipa::path(
    patch, path = paths::fields::OPTION, tag = "fields",
    params(("id" = Uuid, Path)),
    request_body = UpdateOptionRequest,
    responses(
        (status = 200, body = FieldResponse), (status = 403), (status = 404),
        (status = 409), (status = 422),
    )
)]
pub async fn update(
    State(fields): State<FieldService>,
    caller: Manager,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateOptionRequest>,
) -> AppResult<Json<FieldResponse>> {
    let (name, color) = body.into_parts()?;
    let field = fields
        .update_option(viewer(&caller), id, name, color)
        .await?;
    Ok(Json(field.into()))
}

/// Delete an option; tasks that chose it lose that value. Requires
/// `statuses.manage`.
#[utoipa::path(
    delete, path = paths::fields::OPTION, tag = "fields",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = FieldResponse), (status = 403), (status = 404), (status = 409))
)]
pub async fn delete(
    State(fields): State<FieldService>,
    caller: Manager,
    Path(id): Path<Uuid>,
) -> AppResult<Json<FieldResponse>> {
    Ok(Json(
        fields.delete_option(viewer(&caller), id).await?.into(),
    ))
}

/// Put a field's options in a new order (a dropdown sorts by it). Requires
/// `statuses.manage`.
#[utoipa::path(
    put, path = paths::fields::OPTION_ORDER, tag = "fields",
    params(("id" = Uuid, Path, description = "Field id")),
    request_body = ReorderOptionsRequest,
    responses(
        (status = 200, body = FieldResponse), (status = 403), (status = 404),
        (status = 409), (status = 422),
    )
)]
pub async fn reorder(
    State(fields): State<FieldService>,
    caller: Manager,
    Path(field_id): Path<Uuid>,
    ApiJson(body): ApiJson<ReorderOptionsRequest>,
) -> AppResult<Json<FieldResponse>> {
    let field = fields
        .reorder_options(viewer(&caller), field_id, &body.option_ids)
        .await?;
    Ok(Json(field.into()))
}
