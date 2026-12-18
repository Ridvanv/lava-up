//! HTTP handlers for teams. Reading needs `work.view`; changes need `groups.manage`.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    dto::{CreateTeamRequest, TeamFields, TeamResponse, UpdateTeamRequest},
    service,
};
use crate::{
    auth::{
        Authorized,
        require::{ManageGroups, ViewWork},
    },
    error::AppResult,
    http::{extract::ApiJson, paths},
};

/// Every team, by name, with its people.
#[utoipa::path(
    get, path = paths::teams::COLLECTION, tag = "teams",
    responses((status = 200, body = Vec<TeamResponse>), (status = 401))
)]
pub async fn list(
    State(db): State<PgPool>,
    _caller: Authorized<ViewWork>,
) -> AppResult<Json<Vec<TeamResponse>>> {
    Ok(Json(service::list(&db, None).await?))
}

/// Creates a team, optionally with its first people. Requires `groups.manage`.
#[utoipa::path(
    post, path = paths::teams::COLLECTION, tag = "teams",
    request_body = CreateTeamRequest,
    responses(
        (status = 201, body = TeamResponse), (status = 403),
        (status = 404, description = "A member does not exist"),
        (status = 409, description = "Name taken, or a member is deactivated"),
        (status = 422, description = "Invalid name, color or description"),
    )
)]
pub async fn create(
    State(db): State<PgPool>,
    caller: Authorized<ManageGroups>,
    ApiJson(body): ApiJson<CreateTeamRequest>,
) -> AppResult<(StatusCode, Json<TeamResponse>)> {
    let fields = TeamFields::parse(
        Some(&body.name),
        body.color.as_deref(),
        body.description.as_deref(),
    )?;
    let team = service::create(&db, caller.session.user.id, fields, &body.member_ids).await?;
    Ok((StatusCode::CREATED, Json(team)))
}

/// Renames a team, or changes its color or description. Requires `groups.manage`.
#[utoipa::path(
    patch, path = paths::teams::ITEM, tag = "teams",
    params(("id" = Uuid, Path, description = "Team id")),
    request_body = UpdateTeamRequest,
    responses(
        (status = 200, body = TeamResponse), (status = 403), (status = 404),
        (status = 409, description = "Name taken"), (status = 422),
    )
)]
pub async fn update(
    State(db): State<PgPool>,
    _caller: Authorized<ManageGroups>,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateTeamRequest>,
) -> AppResult<Json<TeamResponse>> {
    let fields = TeamFields::parse(
        body.name.as_deref(),
        body.color.as_deref(),
        body.description.as_deref(),
    )?;
    Ok(Json(service::update(&db, id, fields).await?))
}

/// Deletes a team. It leaves every list, and people only in a list through it leave too.
/// Requires `groups.manage`.
#[utoipa::path(
    delete, path = paths::teams::ITEM, tag = "teams",
    params(("id" = Uuid, Path, description = "Team id")),
    responses((status = 204), (status = 403), (status = 404))
)]
pub async fn delete(
    State(db): State<PgPool>,
    caller: Authorized<ManageGroups>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    service::delete(&db, caller.session.user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Adds someone to a team, and with it to every list the team is on (in spaces they belong to).
/// No-op if they already are in it. Requires `groups.manage`.
#[utoipa::path(
    put, path = paths::teams::MEMBER, tag = "teams",
    params(("id" = Uuid, Path, description = "Team id"), ("user_id" = Uuid, Path)),
    responses(
        (status = 200, body = TeamResponse), (status = 403), (status = 404),
        (status = 409, description = "The user is deactivated"),
    )
)]
pub async fn add_member(
    State(db): State<PgPool>,
    caller: Authorized<ManageGroups>,
    Path((id, user_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<TeamResponse>> {
    Ok(Json(
        service::add_member(&db, caller.session.user.id, id, user_id).await?,
    ))
}

/// Takes someone out of a team, and out of the team's lists unless they are there on their own
/// or through another team. Requires `groups.manage`.
#[utoipa::path(
    delete, path = paths::teams::MEMBER, tag = "teams",
    params(("id" = Uuid, Path, description = "Team id"), ("user_id" = Uuid, Path)),
    responses((status = 200, body = TeamResponse), (status = 403), (status = 404))
)]
pub async fn remove_member(
    State(db): State<PgPool>,
    _caller: Authorized<ManageGroups>,
    Path((id, user_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<TeamResponse>> {
    Ok(Json(service::remove_member(&db, id, user_id).await?))
}
