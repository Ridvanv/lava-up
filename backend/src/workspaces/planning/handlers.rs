//! HTTP handlers for the team space and its planning list. Reading needs `work.view` and
//! membership; creating the team space and setting capacity need `workspaces.manage`.

use axum::{
    Json,
    extract::{Path, State},
};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    dto::{
        CapacityBody, CreateTeamSpaceRequest, PlanSprintRequest, PlanningQuery, PlanningResponse,
        TeamSpaceResponse,
    },
    service,
};
use crate::{
    audit::AuditContext,
    auth::{
        Authorized,
        require::{ManageSprints, ManageWorkspaces, ViewWork},
    },
    error::AppResult,
    groups::GroupService,
    http::{
        extract::{ApiJson, ApiQuery, ClientInfo},
        paths,
    },
    sprints::{SprintService, dto::SprintResponse},
    workspaces::WorkspaceService,
};

/// The planning list of the team space: its tasks (with month, estimates and logged time) and its
/// members' capacity. `q` narrows the tasks to those matching a search. `404` if the workspace has no planning list (only the team space has one) or the caller cannot see it.
#[utoipa::path(
    get, path = paths::workspaces::PLANNING, tag = "workspaces",
    params(("id" = Uuid, Path, description = "Workspace id"), PlanningQuery),
    responses(
        (status = 200, body = PlanningResponse), (status = 401), (status = 404),
        (status = 422, description = "Search text longer than 200 characters"),
    )
)]
pub async fn get(
    State(db): State<PgPool>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
    ApiQuery(query): ApiQuery<PlanningQuery>,
) -> AppResult<Json<PlanningResponse>> {
    let search = query.search()?;
    Ok(Json(
        service::overview(&db, caller.viewer(), id, search.as_ref()).await?,
    ))
}

/// The team space: the one space above all others, with the company's planning and team docs.
/// `404` if none was set up yet.
#[utoipa::path(
    get, path = paths::workspaces::TEAM, tag = "workspaces",
    responses((status = 200, body = TeamSpaceResponse), (status = 401), (status = 404))
)]
pub async fn team(
    State(db): State<PgPool>,
    caller: Authorized<ViewWork>,
) -> AppResult<Json<TeamSpaceResponse>> {
    Ok(Json(service::team(&db, caller.viewer()).await?))
}

/// Creates the team space with every user in it, and its planning list. Requires
/// `workspaces.manage`; there is only one team space.
#[utoipa::path(
    post, path = paths::workspaces::TEAM, tag = "workspaces",
    request_body = CreateTeamSpaceRequest,
    responses(
        (status = 201, body = TeamSpaceResponse), (status = 403),
        (status = 409, description = "There already is a team space, or the name is taken"),
        (status = 422, description = "The name is blank or too long"),
    )
)]
pub async fn create_team(
    State(db): State<PgPool>,
    State(workspaces): State<WorkspaceService>,
    State(groups): State<GroupService>,
    caller: Authorized<ManageWorkspaces>,
    client: ClientInfo,
    ApiJson(body): ApiJson<CreateTeamSpaceRequest>,
) -> AppResult<(axum::http::StatusCode, Json<TeamSpaceResponse>)> {
    let context = AuditContext::user(caller.session.user.id, &client);
    let team = service::create_team(
        &db,
        &workspaces,
        &groups,
        caller.viewer(),
        context,
        body.name.as_deref(),
    )
    .await?;
    Ok((axum::http::StatusCode::CREATED, Json(team)))
}

/// Sets how many minutes a member works per week (the capacity view). Requires
/// `workspaces.manage`.
#[utoipa::path(
    put, path = paths::workspaces::MEMBER_CAPACITY, tag = "workspaces",
    params(
        ("id" = Uuid, Path, description = "Workspace id"),
        ("user_id" = Uuid, Path, description = "Member's user id"),
    ),
    request_body = CapacityBody,
    responses(
        (status = 200, body = CapacityBody), (status = 403), (status = 404),
        (status = 422, description = "Not 0 to 10080 minutes"),
    )
)]
pub async fn set_capacity(
    State(db): State<PgPool>,
    caller: Authorized<ManageWorkspaces>,
    Path((id, user_id)): Path<(Uuid, Uuid)>,
    ApiJson(body): ApiJson<CapacityBody>,
) -> AppResult<Json<CapacityBody>> {
    let minutes = body.into_minutes()?;
    let weekly_capacity_minutes =
        service::set_capacity(&db, caller.viewer(), id, user_id, minutes).await?;
    Ok(Json(CapacityBody {
        weekly_capacity_minutes,
    }))
}

/// "Plan": creates the sprint for a prep task of the planning list in a project (list), planned
/// but not started, and links the two. Requires `sprints.manage`.
#[utoipa::path(
    post, path = paths::workspaces::PLAN_SPRINT, tag = "workspaces",
    params(("id" = Uuid, Path, description = "Planning task id")),
    request_body = PlanSprintRequest,
    responses(
        (status = 201, body = SprintResponse), (status = 403),
        (status = 404, description = "Not a top-level task of the team's planning list, or the project is not visible"),
        (status = 409, description = "Already planned, sprint name in use, or the project is archived"),
        (status = 422, description = "Invalid fields, dates out of order, or the lead is not an active project member"),
    )
)]
pub async fn plan_sprint(
    State(db): State<PgPool>,
    State(sprints): State<SprintService>,
    caller: Authorized<ManageSprints>,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<PlanSprintRequest>,
) -> AppResult<(axum::http::StatusCode, Json<SprintResponse>)> {
    let sprint = service::plan_sprint(&db, &sprints, caller.viewer(), id, body).await?;
    Ok((axum::http::StatusCode::CREATED, Json(sprint.into())))
}
