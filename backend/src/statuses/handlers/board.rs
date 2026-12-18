//! A group's workflow: listing, adding and reordering its statuses.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{Manager, Reader, complete_list};
use crate::{
    error::AppResult,
    http::{
        extract::{ApiJson, ApiQuery},
        paths,
    },
    pagination::Paginated,
    statuses::{
        dto::{CreateStatusRequest, ListStatusesQuery, ReorderStatusesRequest, StatusResponse},
        service::StatusService,
    },
    workspaces::model::Viewer,
};

/// A group's statuses in board order (all of them; never paginated).
/// `404` if the caller cannot see the group.
#[utoipa::path(
    get, path = paths::statuses::GROUP_STATUSES, tag = "statuses",
    params(("id" = Uuid, Path, description = "Group id"), ListStatusesQuery),
    responses(
        (status = 200, body = Paginated<StatusResponse>), (status = 401), (status = 404),
    )
)]
pub async fn list(
    State(statuses): State<StatusService>,
    caller: Reader,
    Path(group_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<ListStatusesQuery>,
) -> AppResult<Json<Paginated<StatusResponse>>> {
    let archived = query.archived.unwrap_or(false);
    let rows = statuses
        .list(Viewer::of(&caller.session), group_id, archived)
        .await?;
    Ok(Json(complete_list(rows)))
}

/// Add a status at the end of a group's board. Requires `statuses.manage`.
#[utoipa::path(
    post, path = paths::statuses::GROUP_STATUSES, tag = "statuses",
    params(("id" = Uuid, Path, description = "Group id")),
    request_body = CreateStatusRequest,
    responses(
        (status = 201, body = StatusResponse), (status = 403), (status = 404),
        (status = 409, description = "Name in use, 50 statuses reached, or the group is archived"),
        (status = 422),
    )
)]
pub async fn create(
    State(statuses): State<StatusService>,
    caller: Manager,
    Path(group_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateStatusRequest>,
) -> AppResult<(StatusCode, Json<StatusResponse>)> {
    let status = statuses
        .create(Viewer::of(&caller.session), group_id, body.into_command()?)
        .await?;
    Ok((StatusCode::CREATED, Json(status.into())))
}

/// Reorder a group's board. Requires `statuses.manage`.
#[utoipa::path(
    put, path = paths::statuses::ORDER, tag = "statuses",
    params(("id" = Uuid, Path, description = "Group id")),
    request_body = ReorderStatusesRequest,
    responses(
        (status = 200, body = Paginated<StatusResponse>, description = "The active statuses in their new order"),
        (status = 403), (status = 404), (status = 409, description = "The group is archived"),
        (status = 422, description = "Not exactly the group's active statuses"),
    )
)]
pub async fn reorder(
    State(statuses): State<StatusService>,
    caller: Manager,
    Path(group_id): Path<Uuid>,
    ApiJson(body): ApiJson<ReorderStatusesRequest>,
) -> AppResult<Json<Paginated<StatusResponse>>> {
    let rows = statuses
        .reorder(Viewer::of(&caller.session), group_id, &body.status_ids)
        .await?;
    Ok(Json(complete_list(rows)))
}
