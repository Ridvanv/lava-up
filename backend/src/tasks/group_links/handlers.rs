use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::dto::{CreateTaskGroupLinkRequest, TaskGroupLinkResponse};
use crate::{
    auth::{
        Authorized,
        require::{ManageGroups, ViewWork},
    },
    error::AppResult,
    http::{
        extract::{ApiJson, ClientInfo},
        paths,
    },
    state::AppState,
};

#[utoipa::path(get, path = paths::tasks::GROUP_LINKS, tag = "tasks", params(("id"=Uuid, Path)), responses((status=200, body=Vec<TaskGroupLinkResponse>),(status=404)))]
pub async fn list(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(task_id): Path<Uuid>,
) -> AppResult<Json<Vec<TaskGroupLinkResponse>>> {
    Ok(Json(
        state
            .task_group_links
            .list(caller.viewer(), task_id)
            .await?
            .into_iter()
            .map(Into::into)
            .collect(),
    ))
}

#[utoipa::path(post, path = paths::tasks::GROUP_LINKS, tag = "tasks", params(("id"=Uuid, Path)), request_body = CreateTaskGroupLinkRequest, responses((status=201, body=TaskGroupLinkResponse),(status=403),(status=404),(status=409)))]
pub async fn create(
    State(state): State<AppState>,
    caller: Authorized<ManageGroups>,
    client: ClientInfo,
    Path(task_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateTaskGroupLinkRequest>,
) -> AppResult<(StatusCode, Json<TaskGroupLinkResponse>)> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .task_group_links
                .create(caller.viewer(), ctx, task_id, body.group_id)
                .await?
                .into(),
        ),
    ))
}

#[utoipa::path(delete, path = paths::tasks::GROUP_LINK, tag = "tasks", params(("id"=Uuid, Path), ("group_id"=Uuid, Path)), responses((status=204),(status=403),(status=404)))]
pub async fn remove(
    State(state): State<AppState>,
    caller: Authorized<ManageGroups>,
    client: ClientInfo,
    Path((task_id, group_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    state
        .task_group_links
        .delete(caller.viewer(), ctx, task_id, group_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
