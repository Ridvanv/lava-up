//! A space's custom fields: its lists' fields listed, added and renamed together.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use super::{Manager, Reader, viewer};
use crate::{
    error::AppResult,
    http::{extract::ApiJson, paths},
    tasks::fields::{
        dto::{CreateFieldRequest, RenameSpaceFieldRequest, SpaceFieldsResponse},
        service::FieldService,
        values::FieldName,
    },
    validation::Validator,
};

/// Every field used in the space's lists, with how many lists have each.
#[utoipa::path(
    get, path = paths::fields::SPACE_FIELDS, tag = "fields",
    params(("id" = Uuid, Path, description = "Space id")),
    responses((status = 200, body = SpaceFieldsResponse), (status = 401))
)]
pub async fn space_list(
    State(fields): State<FieldService>,
    caller: Reader,
    Path(space_id): Path<Uuid>,
) -> AppResult<Json<SpaceFieldsResponse>> {
    let space = fields.space_fields(viewer(&caller), space_id).await?;
    Ok(Json(space.into()))
}

/// Add a field to every list of the space that lacks it. Requires `statuses.manage`.
#[utoipa::path(
    post, path = paths::fields::SPACE_FIELDS, tag = "fields",
    params(("id" = Uuid, Path, description = "Space id")),
    request_body = CreateFieldRequest,
    responses(
        (status = 200, body = SpaceFieldsResponse), (status = 403),
        (status = 409, description = "The space has no lists"), (status = 422),
    )
)]
pub async fn space_add(
    State(fields): State<FieldService>,
    caller: Manager,
    Path(space_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateFieldRequest>,
) -> AppResult<Json<SpaceFieldsResponse>> {
    let space = fields
        .add_to_space(viewer(&caller), space_id, body.into_command()?)
        .await?;
    Ok(Json(space.into()))
}

/// Rename a field, found by name, in every list of the space. Requires `statuses.manage`.
#[utoipa::path(
    patch, path = paths::fields::SPACE_FIELDS, tag = "fields",
    params(("id" = Uuid, Path, description = "Space id")),
    request_body = RenameSpaceFieldRequest,
    responses(
        (status = 200, body = SpaceFieldsResponse), (status = 403), (status = 404),
        (status = 409, description = "The new name is in use in one of the lists"), (status = 422),
    )
)]
pub async fn space_rename(
    State(fields): State<FieldService>,
    caller: Manager,
    Path(space_id): Path<Uuid>,
    ApiJson(body): ApiJson<RenameSpaceFieldRequest>,
) -> AppResult<Json<SpaceFieldsResponse>> {
    let mut validator = Validator::default();
    let name = validator.check("name", FieldName::parse(&body.name));
    let new_name = validator.check("new_name", FieldName::parse(&body.new_name));
    let (Some(name), Some(new_name)) = (name, new_name) else {
        return Err(validator.into_error());
    };
    let space = fields
        .rename_in_space(viewer(&caller), space_id, &name, &new_name)
        .await?;
    Ok(Json(space.into()))
}
