//! HTTP handlers for epics. Reading needs `work.view`; changes need
//! `backlog.manage`. Which groups a caller can reach is decided by the service.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    auth::{
        Authorized,
        require::{ManageBacklog, ViewWork},
    },
    epics::{
        dto::{CreateEpicRequest, EpicResponse, ListEpicsQuery, UpdateEpicRequest},
        service::EpicService,
    },
    error::AppResult,
    http::{
        extract::{ApiJson, ApiQuery},
        paths,
    },
    pagination::Paginated,
    workspaces::model::Viewer,
};

type Reader = Authorized<ViewWork>;
type Manager = Authorized<ManageBacklog>;

/// A group's active (or archived) epics in creation order, with progress.
/// `404` if the caller cannot see the group.
#[utoipa::path(
    get, path = paths::epics::GROUP_EPICS, tag = "epics",
    params(("id" = Uuid, Path, description = "Group id"), ListEpicsQuery),
    responses(
        (status = 200, body = Paginated<EpicResponse>), (status = 401), (status = 404),
        (status = 422, description = "Invalid limit or cursor"),
    )
)]
pub async fn list(
    State(epics): State<EpicService>,
    caller: Reader,
    Path(group_id): Path<Uuid>,
    ApiQuery(query): ApiQuery<ListEpicsQuery>,
) -> AppResult<Json<Paginated<EpicResponse>>> {
    let (archived, page) = query.into_parts()?;
    let rows = epics
        .list(Viewer::of(&caller.session), group_id, archived, page)
        .await?;
    Ok(Json(Paginated::from_rows(rows, page, |epic| epic.id)))
}

/// Create an epic in a group. Requires `backlog.manage`.
#[utoipa::path(
    post, path = paths::epics::GROUP_EPICS, tag = "epics",
    params(("id" = Uuid, Path, description = "Group id")),
    request_body = CreateEpicRequest,
    responses(
        (status = 201, body = EpicResponse), (status = 403), (status = 404),
        (status = 409, description = "Name in use, or the group or its workspace is archived"),
        (status = 422),
    )
)]
pub async fn create(
    State(epics): State<EpicService>,
    caller: Manager,
    Path(group_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateEpicRequest>,
) -> AppResult<(StatusCode, Json<EpicResponse>)> {
    let epic = epics
        .create(Viewer::of(&caller.session), group_id, body.into_command()?)
        .await?;
    Ok((StatusCode::CREATED, Json(epic.into())))
}

/// One epic with its progress. `404` if the caller cannot see its group.
#[utoipa::path(
    get, path = paths::epics::ITEM, tag = "epics",
    params(("id" = Uuid, Path, description = "Epic id")),
    responses((status = 200, body = EpicResponse), (status = 401), (status = 404))
)]
pub async fn get(
    State(epics): State<EpicService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<EpicResponse>> {
    let epic = epics.get(Viewer::of(&caller.session), id).await?;
    Ok(Json(epic.into()))
}

/// Edit an active epic. Requires `backlog.manage`.
#[utoipa::path(
    patch, path = paths::epics::ITEM, tag = "epics",
    params(("id" = Uuid, Path, description = "Epic id")),
    request_body = UpdateEpicRequest,
    responses(
        (status = 200, body = EpicResponse), (status = 403), (status = 404),
        (status = 409, description = "Name in use, the epic is archived, or the group is archived"),
        (status = 422),
    )
)]
pub async fn update(
    State(epics): State<EpicService>,
    caller: Manager,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateEpicRequest>,
) -> AppResult<Json<EpicResponse>> {
    let epic = epics
        .update(Viewer::of(&caller.session), id, body.into_command()?)
        .await?;
    Ok(Json(epic.into()))
}

/// Archive an epic: it keeps its tasks but takes no new ones. Requires `backlog.manage`.
#[utoipa::path(
    post, path = paths::epics::ARCHIVE, tag = "epics",
    params(("id" = Uuid, Path, description = "Epic id")),
    responses(
        (status = 200, body = EpicResponse), (status = 403), (status = 404),
        (status = 409, description = "The group is archived"),
    )
)]
pub async fn archive(
    State(epics): State<EpicService>,
    caller: Manager,
    Path(id): Path<Uuid>,
) -> AppResult<Json<EpicResponse>> {
    let epic = epics.archive(Viewer::of(&caller.session), id).await?;
    Ok(Json(epic.into()))
}

/// Restore an archived epic. Requires `backlog.manage`.
#[utoipa::path(
    post, path = paths::epics::RESTORE, tag = "epics",
    params(("id" = Uuid, Path, description = "Epic id")),
    responses(
        (status = 200, body = EpicResponse), (status = 403), (status = 404),
        (status = 409, description = "An active epic has the name, or the group is archived"),
    )
)]
pub async fn restore(
    State(epics): State<EpicService>,
    caller: Manager,
    Path(id): Path<Uuid>,
) -> AppResult<Json<EpicResponse>> {
    let epic = epics.restore(Viewer::of(&caller.session), id).await?;
    Ok(Json(epic.into()))
}
