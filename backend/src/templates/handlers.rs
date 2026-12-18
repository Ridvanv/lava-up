use super::dto::*;
use crate::{
    auth::{
        Authorized,
        require::{ManageTasks, ViewWork},
    },
    error::AppResult,
    http::{
        extract::{ApiJson, ClientInfo},
        paths,
    },
    state::AppState,
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

#[utoipa::path(get, path = paths::templates::WORKSPACE_TEMPLATES, tag = "templates", params(("id"=Uuid, Path), ListTemplatesQuery), responses((status=200, body=Vec<TemplateResponse>),(status=404)))]
pub async fn list(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(workspace_id): Path<Uuid>,
    Query(q): Query<ListTemplatesQuery>,
) -> AppResult<Json<Vec<TemplateResponse>>> {
    Ok(Json(
        state
            .templates
            .list(
                caller.viewer(),
                workspace_id,
                q.kind,
                q.archived.unwrap_or(false),
            )
            .await?
            .into_iter()
            .map(Into::into)
            .collect(),
    ))
}
#[utoipa::path(post, path = paths::templates::WORKSPACE_TEMPLATES, tag = "templates", params(("id"=Uuid, Path)), request_body=CreateTemplateRequest, responses((status=201, body=TemplateResponse),(status=403),(status=404),(status=409)))]
pub async fn create(
    State(state): State<AppState>,
    caller: Authorized<ManageTasks>,
    client: ClientInfo,
    Path(workspace_id): Path<Uuid>,
    ApiJson(body): ApiJson<CreateTemplateRequest>,
) -> AppResult<(StatusCode, Json<TemplateResponse>)> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .templates
                .create(
                    caller.viewer(),
                    ctx,
                    workspace_id,
                    body.kind,
                    body.name,
                    body.description,
                    body.payload,
                )
                .await?
                .into(),
        ),
    ))
}
#[utoipa::path(get, path = paths::templates::TEMPLATE, tag = "templates", params(("id"=Uuid, Path)), responses((status=200, body=TemplateResponse),(status=404)))]
pub async fn get(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TemplateResponse>> {
    Ok(Json(state.templates.get(caller.viewer(), id).await?.into()))
}
#[utoipa::path(patch, path = paths::templates::TEMPLATE, tag = "templates", params(("id"=Uuid, Path)), request_body=UpdateTemplateRequest, responses((status=200, body=TemplateResponse),(status=403),(status=404),(status=409)))]
pub async fn update(
    State(state): State<AppState>,
    caller: Authorized<ManageTasks>,
    client: ClientInfo,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateTemplateRequest>,
) -> AppResult<Json<TemplateResponse>> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    Ok(Json(
        state
            .templates
            .update(
                caller.viewer(),
                ctx,
                id,
                body.name,
                body.description,
                body.payload,
            )
            .await?
            .into(),
    ))
}
#[utoipa::path(post, path = paths::templates::ARCHIVE, tag = "templates", params(("id"=Uuid, Path)), responses((status=200, body=TemplateResponse),(status=403),(status=404)))]
pub async fn archive(
    State(state): State<AppState>,
    caller: Authorized<ManageTasks>,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TemplateResponse>> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    Ok(Json(
        state
            .templates
            .set_archived(caller.viewer(), ctx, id, true)
            .await?
            .into(),
    ))
}
#[utoipa::path(post, path = paths::templates::RESTORE, tag = "templates", params(("id"=Uuid, Path)), responses((status=200, body=TemplateResponse),(status=403),(status=404)))]
pub async fn restore(
    State(state): State<AppState>,
    caller: Authorized<ManageTasks>,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TemplateResponse>> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    Ok(Json(
        state
            .templates
            .set_archived(caller.viewer(), ctx, id, false)
            .await?
            .into(),
    ))
}
#[utoipa::path(post, path = paths::templates::INSTANTIATE, tag = "templates", params(("id"=Uuid, Path)), request_body=InstantiateTemplateRequest, responses((status=201, description="Instantiated"),(status=403),(status=404),(status=409)))]
pub async fn instantiate(
    State(state): State<AppState>,
    caller: Authorized<ManageTasks>,
    client: ClientInfo,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<InstantiateTemplateRequest>,
) -> AppResult<(StatusCode, Json<serde_json::Value>)> {
    let ctx = crate::audit::AuditContext::user(caller.session.user.id, &client);
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .templates
                .instantiate(caller.viewer(), ctx, id, body.target_id, body.title)
                .await?,
        ),
    ))
}
