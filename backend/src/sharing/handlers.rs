//! HTTP adapters for sharing. Management requires `shares.manage`; public
//! links are resolved without a session and account grants require a session.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    auth::{Authorized, require::ManageShares, require::ViewWork},
    error::AppResult,
    http::{
        extract::{ApiJson, ApiQuery, ClientInfo},
        paths,
    },
    sharing::{
        dto::{
            CreateGrantRequest, CreateLinkRequest, GrantedViewRequest, LinkCreatedResponse,
            ListSharesQuery, PublicViewRequest, ShareResponse, SharedResourceResponse,
        },
        service::ShareService,
    },
};

type Manager = Authorized<ManageShares>;
type Reader = Authorized<ViewWork>;

#[utoipa::path(
    post,
    path = paths::sharing::LINKS,
    tag = "sharing",
    request_body = CreateLinkRequest,
    responses((status = 201, body = LinkCreatedResponse), (status = 401), (status = 403), (status = 404), (status = 409), (status = 422))
)]
pub async fn create_link(
    State(service): State<ShareService>,
    caller: Manager,
    client: ClientInfo,
    ApiJson(request): ApiJson<CreateLinkRequest>,
) -> AppResult<(StatusCode, Json<LinkCreatedResponse>)> {
    let response = service.create_link(&caller, &client, &request).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

#[utoipa::path(
    post,
    path = paths::sharing::GRANTS,
    tag = "sharing",
    request_body = CreateGrantRequest,
    responses((status = 201, body = ShareResponse), (status = 401), (status = 403), (status = 404), (status = 409), (status = 422))
)]
pub async fn create_grant(
    State(service): State<ShareService>,
    caller: Manager,
    client: ClientInfo,
    ApiJson(request): ApiJson<CreateGrantRequest>,
) -> AppResult<(StatusCode, Json<ShareResponse>)> {
    let response = service.create_grant(&caller, &client, &request).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

#[utoipa::path(
    get,
    path = paths::sharing::COLLECTION,
    tag = "sharing",
    params(ListSharesQuery),
    responses((status = 200, body = Vec<ShareResponse>), (status = 401), (status = 403))
)]
pub async fn list(
    State(service): State<ShareService>,
    caller: Manager,
    ApiQuery(query): ApiQuery<ListSharesQuery>,
) -> AppResult<Json<Vec<ShareResponse>>> {
    Ok(Json(
        service
            .list(&caller, query.resource_type, query.resource_id)
            .await?,
    ))
}

#[utoipa::path(
    delete,
    path = paths::sharing::ITEM,
    tag = "sharing",
    params(("id" = Uuid, Path, description = "Share id")),
    responses((status = 204), (status = 401), (status = 403), (status = 404))
)]
pub async fn revoke(
    State(service): State<ShareService>,
    caller: Manager,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    service.revoke(&caller, &client, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = paths::sharing::PUBLIC_VIEW,
    tag = "sharing",
    security(()),
    request_body = PublicViewRequest,
    responses((status = 200, body = SharedResourceResponse), (status = 400), (status = 429))
)]
pub async fn view_public(
    State(service): State<ShareService>,
    client: ClientInfo,
    ApiJson(request): ApiJson<PublicViewRequest>,
) -> AppResult<Json<SharedResourceResponse>> {
    Ok(Json(service.view_public(&request, &client).await?))
}

#[utoipa::path(
    post,
    path = paths::sharing::GRANT_VIEW,
    tag = "sharing",
    request_body = GrantedViewRequest,
    responses((status = 200, body = SharedResourceResponse), (status = 401), (status = 404), (status = 429))
)]
pub async fn view_granted(
    State(service): State<ShareService>,
    caller: Reader,
    client: ClientInfo,
    ApiJson(request): ApiJson<GrantedViewRequest>,
) -> AppResult<Json<SharedResourceResponse>> {
    Ok(Json(
        service
            .view_granted(&caller.session, &request, &client)
            .await?,
    ))
}
