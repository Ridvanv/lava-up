//! Teams on a group.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{Manager, Reader, manager, reader};
use crate::{
    error::AppResult,
    groups::service::GroupService,
    http::{extract::ClientInfo, paths},
    teams::dto::TeamResponse,
};

/// The teams on a group the caller can see, by name, with their people.
#[utoipa::path(
    get, path = paths::groups::TEAMS, tag = "groups",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<TeamResponse>), (status = 401), (status = 404))
)]
pub async fn list_teams(
    State(groups): State<GroupService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<TeamResponse>>> {
    Ok(Json(groups.teams(reader(&caller), id).await?))
}

/// Put a team on a group. Its people (those in the group's workspace) become members, and stay
/// in step with the team. No-op if it already is on it. Requires `groups.manage`.
#[utoipa::path(
    put, path = paths::groups::TEAM, tag = "groups",
    params(("id" = Uuid, Path), ("team_id" = Uuid, Path)),
    responses(
        (status = 204), (status = 403), (status = 404),
        (status = 409, description = "Group or workspace archived"),
    )
)]
pub async fn add_team(
    State(groups): State<GroupService>,
    caller: Manager,
    client: ClientInfo,
    Path((id, team_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    let (viewer, context) = manager(&caller, &client);
    groups.add_team(viewer, context, id, team_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Take a team off a group. People only in through it leave the group and are unassigned from
/// its tasks. Requires `groups.manage`.
#[utoipa::path(
    delete, path = paths::groups::TEAM, tag = "groups",
    params(("id" = Uuid, Path), ("team_id" = Uuid, Path)),
    responses(
        (status = 204), (status = 403), (status = 404),
        (status = 409, description = "Group or workspace archived"),
    )
)]
pub async fn remove_team(
    State(groups): State<GroupService>,
    caller: Manager,
    client: ClientInfo,
    Path((id, team_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    let (viewer, context) = manager(&caller, &client);
    groups.remove_team(viewer, context, id, team_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
