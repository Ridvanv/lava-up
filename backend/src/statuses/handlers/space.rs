//! A space's workflow: its lists' statuses listed, added and edited together.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use super::{Manager, Reader};
use crate::{
    error::AppResult,
    http::{extract::ApiJson, paths},
    statuses::{
        dto::{CreateStatusRequest, SpaceWorkflowResponse, UpdateSpaceStatusRequest},
        service::StatusService,
    },
    workspaces::model::Viewer,
};

/// Every status used in the space's lists, with how many lists have each.
#[utoipa::path(
    get, path = paths::statuses::SPACE_STATUSES, tag = "statuses",
    params(("id" = Uuid, Path, description = "Space id")),
    responses((status = 200, body = SpaceWorkflowResponse), (status = 401))
)]
pub async fn space_list(
    State(statuses): State<StatusService>,
    caller: Reader,
    Path(space_id): Path<Uuid>,
) -> AppResult<Json<SpaceWorkflowResponse>> {
    let workflow = statuses
        .space_workflow(Viewer::of(&caller.session), space_id)
        .await?;
    Ok(Json(workflow.into()))
}

/// Add a status to every list of the space that lacks it. Requires `statuses.manage`.
#[utoipa::path(
    post, path = paths::statuses::SPACE_STATUSES, tag = "statuses",
    params(("id" = Uuid, Path, description = "Space id")),
    request_body = CreateStatusRequest,
    responses(
        (status = 200, body = SpaceWorkflowResponse), (status = 403),
        (status = 409, description = "The space has no lists"), (status = 422),
    )
)]
pub async fn space_add(
    State(statuses): State<StatusService>,
    caller: Manager,
    Path(space_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateStatusRequest>,
) -> AppResult<Json<SpaceWorkflowResponse>> {
    let workflow = statuses
        .add_to_space(Viewer::of(&caller.session), space_id, body.into_command()?)
        .await?;
    Ok(Json(workflow.into()))
}

/// Edit a status, found by name, in every list of the space. Requires `statuses.manage`.
#[utoipa::path(
    patch, path = paths::statuses::SPACE_STATUSES, tag = "statuses",
    params(("id" = Uuid, Path, description = "Space id")),
    request_body = UpdateSpaceStatusRequest,
    responses(
        (status = 200, body = SpaceWorkflowResponse), (status = 403), (status = 404),
        (status = 409, description = "The new name is in use in one of the lists"), (status = 422),
    )
)]
pub async fn space_update(
    State(statuses): State<StatusService>,
    caller: Manager,
    Path(space_id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateSpaceStatusRequest>,
) -> AppResult<Json<SpaceWorkflowResponse>> {
    let (name, command) = body.into_parts()?;
    let workflow = statuses
        .update_in_space(Viewer::of(&caller.session), space_id, &name, &command)
        .await?;
    Ok(Json(workflow.into()))
}
