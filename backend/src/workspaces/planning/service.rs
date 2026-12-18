//! Planning use cases: reading the planning overview, creating the planning list and setting
//! members' capacity.

use std::collections::HashMap;

use sqlx::PgPool;
use uuid::Uuid;

use super::{
    dto::{
        PlanSprintRequest, PlanningItemResponse, PlanningMemberResponse, PlanningResponse,
        PlanningSprintResponse, TeamSpaceResponse,
    },
    repository,
};
use crate::{
    access,
    audit::AuditContext,
    error::{AppError, AppResult},
    groups::{
        self, GroupService,
        service::CreateGroup,
        values::{GroupDescription, GroupKey, GroupName},
    },
    sprints::{SprintService, dto::CreateSprintRequest, model::Sprint},
    tasks::{
        self,
        values::{TaskSearch, format_date},
    },
    workspaces::{
        self, WorkspaceService,
        model::Viewer,
        service::CreateWorkspace,
        values::{WorkspaceDescription, WorkspaceName},
    },
};

/// The planning overview, its tasks narrowed to `search` when given. `404` if the workspace, or
/// its planning list, is not visible.
pub async fn overview(
    db: &PgPool,
    viewer: Viewer,
    workspace_id: Uuid,
    search: Option<&TaskSearch>,
) -> AppResult<PlanningResponse> {
    workspaces::repository::find_visible(db, workspace_id, viewer.user_id, viewer.sees_all)
        .await?
        .ok_or(AppError::NotFound)?;
    let group_id = repository::group_of(db, workspace_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let group = groups::repository::find_visible(db, group_id, viewer.user_id, viewer.sees_all)
        .await?
        .ok_or(AppError::NotFound)?;
    let include_manager = access::enforce::include_manager_fields(db, viewer, workspace_id).await?;
    let rows = repository::items(db, group_id, search.map(TaskSearch::as_str)).await?;
    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let mut tasks: HashMap<Uuid, tasks::model::Task> =
        tasks::repository::find_many_with_visibility(db, &ids, include_manager)
            .await?
            .into_iter()
            .map(|task| (task.id, task))
            .collect();
    let mut sprints: HashMap<Uuid, PlanningSprintResponse> = repository::sprints(db, &ids)
        .await?
        .into_iter()
        .map(|row| {
            (
                row.task_id,
                PlanningSprintResponse {
                    id: row.id,
                    name: row.name,
                    status: row.status,
                    start_date: format_date(row.start_date),
                    end_date: format_date(row.end_date),
                    group_id: row.group_id,
                    group_name: row.group_name,
                    workspace_id: row.workspace_id,
                    workspace_name: row.workspace_name,
                },
            )
        })
        .collect();
    let items = rows
        .into_iter()
        .filter_map(|row| {
            tasks.remove(&row.id).map(|task| PlanningItemResponse {
                task: task.into(),
                planned_month: row.planned_month.map(format_date),
                estimate_minutes: row.estimate_minutes,
                tracked_seconds: row.tracked_seconds,
                sprint: sprints.remove(&row.id),
            })
        })
        .collect();
    let members = repository::members(db, workspace_id)
        .await?
        .into_iter()
        .map(|member| PlanningMemberResponse {
            user_id: member.user_id,
            display_name: member.display_name,
            weekly_capacity_minutes: member.weekly_capacity_minutes,
            work_days: member.work_days,
        })
        .collect();
    Ok(PlanningResponse {
        workspace_id,
        group_id,
        name: group.name,
        members,
        items,
    })
}

/// The team space, or `404` if none was set up or the viewer cannot see it.
pub async fn team(db: &PgPool, viewer: Viewer) -> AppResult<TeamSpaceResponse> {
    let team = repository::team(db).await?.ok_or(AppError::NotFound)?;
    workspaces::repository::find_visible(db, team.id, viewer.user_id, viewer.sees_all)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(TeamSpaceResponse {
        workspace_id: team.id,
        name: team.name,
        planning_group_id: team.planning_group_id,
    })
}

/// Creates the team space with every user in it, and its planning list. `409` if there is
/// already a team space.
pub async fn create_team(
    db: &PgPool,
    workspaces: &WorkspaceService,
    groups: &GroupService,
    viewer: Viewer,
    context: AuditContext,
    name: Option<&str>,
) -> AppResult<TeamSpaceResponse> {
    if repository::team(db).await?.is_some() {
        return Err(AppError::conflict("There already is a team space."));
    }
    let name = WorkspaceName::parse(name.unwrap_or("Team"))
        .map_err(|message| AppError::field("name", message))?;
    let description = WorkspaceDescription::parse("Planning and docs for the whole team.")
        .map_err(|message| AppError::field("description", message))?;
    let workspace = workspaces
        .create(context, CreateWorkspace { name, description })
        .await?;
    repository::mark_team(db, workspace.id).await?;
    repository::add_everyone(db, workspace.id, context.actor_id).await?;
    create(db, groups, viewer, context, workspace.id).await?;
    adopt_sprints(db, context.actor_id).await?;
    team(db, viewer).await
}

/// Gives every sprint without a planning task one in the team's planning list (nothing when
/// there is no team yet). Called when the team is set up and after a sprint is created.
pub async fn adopt_sprints(db: &PgPool, actor_id: Option<Uuid>) -> AppResult<()> {
    let Some(team) = repository::team(db).await? else {
        return Ok(());
    };
    let Some(group_id) = team.planning_group_id else {
        return Ok(());
    };
    let adopted = repository::adopt_sprints(db, group_id, team.id, actor_id).await?;
    if adopted > 0 {
        tracing::info!(adopted, %group_id, "sprints added to the planning");
    }
    Ok(())
}

/// "Plan": turns a prep task of the planning list into a sprint (planned, not started) in a
/// project, and links the two. `404` if the task is not a top-level task of the team's
/// planning list; `409` if it already has a sprint.
pub async fn plan_sprint(
    db: &PgPool,
    sprints: &SprintService,
    viewer: Viewer,
    task_id: Uuid,
    body: PlanSprintRequest,
) -> AppResult<Sprint> {
    let team = repository::team(db).await?.ok_or(AppError::NotFound)?;
    let group_id = team.planning_group_id.ok_or(AppError::NotFound)?;
    workspaces::repository::find_visible(db, team.id, viewer.user_id, viewer.sees_all)
        .await?
        .ok_or(AppError::NotFound)?;
    let prep = repository::prep_task(db, task_id, group_id)
        .await?
        .ok_or(AppError::NotFound)?;
    if prep.planned_sprint_id.is_some() {
        return Err(AppError::conflict(
            "This work is already planned as a sprint.",
        ));
    }
    let command = CreateSprintRequest {
        name: body.name.unwrap_or(prep.title),
        goal: body.goal.or(prep
            .description
            .filter(|text| text.chars().count() <= 2_000)),
        start_date: body.start_date,
        end_date: body.end_date,
        lead_id: body.lead_id,
    }
    .into_command()?;
    let sprint = sprints.create(viewer, body.group_id, command).await?;
    if !repository::link_sprint(db, task_id, sprint.id, sprint.start_date).await? {
        return Err(AppError::conflict(
            "This work is already planned as a sprint.",
        ));
    }
    tracing::info!(%task_id, sprint_id = %sprint.id, "planning task planned as a sprint");
    Ok(sprint)
}

/// Creates the workspace's planning list ("Planning") with every workspace member in it.
/// `409` if the workspace already has one or is archived.
pub async fn create(
    db: &PgPool,
    groups: &GroupService,
    viewer: Viewer,
    context: AuditContext,
    workspace_id: Uuid,
) -> AppResult<PlanningResponse> {
    workspaces::repository::find_visible(db, workspace_id, viewer.user_id, viewer.sees_all)
        .await?
        .ok_or(AppError::NotFound)?;
    if repository::group_of(db, workspace_id).await?.is_some() {
        return Err(AppError::conflict(
            "This workspace already has a planning list.",
        ));
    }
    let taken = repository::taken_keys(db, workspace_id).await?;
    let key = ["PLAN", "PLANNING", "PLN", "PLAN2", "PLAN3"]
        .into_iter()
        .find(|key| !taken.iter().any(|(taken, _)| taken == key))
        .ok_or_else(|| AppError::conflict("No free group key for the planning list."))?;
    let name = ["Planning", "Company planning", "Planning overview"]
        .into_iter()
        .find(|name| {
            !taken
                .iter()
                .any(|(_, taken)| taken.eq_ignore_ascii_case(name))
        })
        .ok_or_else(|| AppError::conflict("No free name for the planning list."))?;
    let command = CreateGroup {
        name: GroupName::parse(name).map_err(|message| AppError::field("name", message))?,
        key: GroupKey::parse(key).map_err(|message| AppError::field("key", message))?,
        folder_id: None,
        description: GroupDescription::parse(
            "Overview of the work per month and the team's capacity.",
        )
        .map_err(|message| AppError::field("description", message))?,
    };
    let group = groups
        .create(viewer, context, workspace_id, command)
        .await?;
    for member in repository::members(db, workspace_id).await? {
        groups
            .add_member(viewer, context, group.id, member.user_id)
            .await?;
    }
    if !repository::set_group(db, workspace_id, group.id).await? {
        return Err(AppError::conflict(
            "This workspace already has a planning list.",
        ));
    }
    overview(db, viewer, workspace_id, None).await
}

/// Sets a member's weekly capacity. `404` if the workspace is not visible or the user is not
/// one of its members.
pub async fn set_capacity(
    db: &PgPool,
    viewer: Viewer,
    workspace_id: Uuid,
    user_id: Uuid,
    minutes: i32,
) -> AppResult<i32> {
    workspaces::repository::find_visible(db, workspace_id, viewer.user_id, viewer.sees_all)
        .await?
        .ok_or(AppError::NotFound)?;
    if repository::set_capacity(db, workspace_id, user_id, minutes).await? {
        Ok(minutes)
    } else {
        Err(AppError::NotFound)
    }
}
