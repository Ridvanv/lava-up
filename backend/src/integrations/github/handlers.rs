use axum::{
    Json,
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use uuid::Uuid;

use super::dto::{CreateBranchRequest, CreateTaskGitHubLinkRequest, TaskGitHubLinkResponse};
use crate::{
    auth::{
        Authorized,
        require::{ManageTasks, ViewWork},
    },
    error::{AppError, AppResult},
    http::{extract::ClientInfo, paths},
    state::AppState,
};

#[utoipa::path(get, path = paths::github::TASK_LINKS, tag = "github", params(("id"=Uuid, Path)), responses((status=200, body=Vec<TaskGitHubLinkResponse>),(status=404)))]
pub async fn list_task_links(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(task_id): Path<Uuid>,
) -> AppResult<Json<Vec<TaskGitHubLinkResponse>>> {
    let links = state
        .github
        .list_task_links(caller.viewer(), task_id)
        .await?;
    Ok(Json(links.into_iter().map(Into::into).collect()))
}

#[utoipa::path(post, path = paths::github::TASK_LINKS, tag = "github", params(("id"=Uuid, Path)), request_body=CreateTaskGitHubLinkRequest, responses((status=201, body=TaskGitHubLinkResponse),(status=400),(status=403),(status=404),(status=409)))]
pub async fn create_task_link(
    State(state): State<AppState>,
    caller: Authorized<ManageTasks>,
    client: ClientInfo,
    Path(task_id): Path<Uuid>,
    crate::http::extract::ApiJson(body): crate::http::extract::ApiJson<CreateTaskGitHubLinkRequest>,
) -> AppResult<(StatusCode, Json<TaskGitHubLinkResponse>)> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    let link = state
        .github
        .create_task_link(
            caller.viewer(),
            ctx,
            task_id,
            body.repo_owner,
            body.repo_name,
            body.ref_type,
            body.ref_name,
            body.ref_url,
            body.external_id,
        )
        .await?;
    Ok((StatusCode::CREATED, Json(link.into())))
}

#[utoipa::path(delete, path = paths::github::TASK_LINK, tag = "github", params(("id"=Uuid, Path), ("link_id"=Uuid, Path)), responses((status=204),(status=403),(status=404)))]
pub async fn delete_task_link(
    State(state): State<AppState>,
    caller: Authorized<ManageTasks>,
    client: ClientInfo,
    Path((task_id, link_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    state
        .github
        .delete_task_link(caller.viewer(), ctx, task_id, link_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = paths::github::CREATE_BRANCH, tag = "github", params(("id"=Uuid, Path)), request_body=CreateBranchRequest, responses((status=201, body=TaskGitHubLinkResponse),(status=400),(status=403),(status=404),(status=409)))]
pub async fn create_branch(
    State(state): State<AppState>,
    caller: Authorized<ManageTasks>,
    client: ClientInfo,
    Path(task_id): Path<Uuid>,
    crate::http::extract::ApiJson(body): crate::http::extract::ApiJson<CreateBranchRequest>,
) -> AppResult<(StatusCode, Json<TaskGitHubLinkResponse>)> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    let link = state
        .github
        .create_branch(caller.viewer(), ctx, task_id, body)
        .await?;
    Ok((StatusCode::CREATED, Json(link.into())))
}

/// GitHub webhook endpoint. No session auth; verified by HMAC signature.
#[utoipa::path(post, path = paths::github::WEBHOOK, tag = "github", request_body(content = String, content_type = "application/json"), responses((status=202),(status=400),(status=403)))]
pub async fn webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> AppResult<StatusCode> {
    let delivery_id = headers
        .get("X-GitHub-Delivery")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let event = headers
        .get("X-GitHub-Event")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let signature = headers
        .get("X-Hub-Signature-256")
        .and_then(|v| v.to_str().ok());
    if delivery_id.is_empty() || event.is_empty() {
        return Err(AppError::BadRequest(
            "missing GitHub webhook headers".into(),
        ));
    }
    state
        .github
        .handle_webhook(delivery_id, event, signature, &body)
        .await?;
    Ok(StatusCode::ACCEPTED)
}
