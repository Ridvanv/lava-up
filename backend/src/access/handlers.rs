use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    access::{
        model::{
            AccessResponse, FeaturesUpdate, FieldVisibilityEntry, FieldVisibilityUpdate,
            MemberRoleResponse, RoleUpdate,
        },
        service::AccessService,
    },
    audit::AuditContext,
    auth::AuthSession,
    error::AppResult,
    http::{
        extract::{ApiJson, ClientInfo},
        paths,
    },
};

/// The caller's resolved global and per-workspace access.
#[utoipa::path(
    get, path = paths::auth::ACCESS, tag = "auth",
    responses((status = 200, body = AccessResponse), (status = 401))
)]
pub async fn me(
    State(access): State<AccessService>,
    session: AuthSession,
) -> AppResult<Json<AccessResponse>> {
    Ok(Json(access.access(&session).await?))
}

/// One member's global role, workspace cap and effective permissions.
#[utoipa::path(
    get, path = paths::workspaces::MEMBER_ROLE, tag = "workspaces",
    params(("id" = Uuid, Path), ("user_id" = Uuid, Path)),
    responses((status = 200, body = MemberRoleResponse), (status = 401), (status = 404))
)]
pub async fn get_role(
    State(access): State<AccessService>,
    session: AuthSession,
    Path((id, user_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<MemberRoleResponse>> {
    access.require_manager(&session, id).await?;
    Ok(Json(access.member_role(id, user_id).await?))
}

/// Caps a member's global role inside one workspace.
#[utoipa::path(
    put, path = paths::workspaces::MEMBER_ROLE, tag = "workspaces",
    params(("id" = Uuid, Path), ("user_id" = Uuid, Path)),
    request_body = RoleUpdate,
    responses(
        (status = 200, body = MemberRoleResponse), (status = 401), (status = 403),
        (status = 404), (status = 422)
    )
)]
pub async fn put_role(
    State(access): State<AccessService>,
    session: AuthSession,
    client: ClientInfo,
    Path((id, user_id)): Path<(Uuid, Uuid)>,
    ApiJson(update): ApiJson<RoleUpdate>,
) -> AppResult<Json<MemberRoleResponse>> {
    access.require_manager(&session, id).await?;
    let context = AuditContext::user(session.user.id, &client);
    Ok(Json(
        access.set_member_role(context, id, user_id, update).await?,
    ))
}

/// Visibility of every active custom field in the workspace.
#[utoipa::path(
    get, path = paths::workspaces::FIELD_VISIBILITY, tag = "workspaces",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = Vec<FieldVisibilityEntry>), (status = 401), (status = 404)
    )
)]
pub async fn fields(
    State(access): State<AccessService>,
    session: AuthSession,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<FieldVisibilityEntry>>> {
    access.require_manager(&session, id).await?;
    Ok(Json(access.field_entries(id).await?))
}

/// Makes one field visible to everyone or only to workspace managers.
#[utoipa::path(
    put, path = paths::workspaces::FIELD_VISIBILITY, tag = "workspaces",
    params(("id" = Uuid, Path)),
    request_body = FieldVisibilityUpdate,
    responses((status = 204), (status = 401), (status = 403), (status = 404), (status = 422))
)]
pub async fn put_field(
    State(access): State<AccessService>,
    session: AuthSession,
    client: ClientInfo,
    Path(id): Path<Uuid>,
    ApiJson(update): ApiJson<FieldVisibilityUpdate>,
) -> AppResult<StatusCode> {
    access.require_manager(&session, id).await?;
    let context = AuditContext::user(session.user.id, &client);
    access.set_field_visibility(context, id, update).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Every gate with its effective state; a missing row means enabled.
#[utoipa::path(
    get, path = paths::workspaces::FEATURES, tag = "workspaces",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = Vec<crate::access::model::FeatureState>),
        (status = 401), (status = 404)
    )
)]
pub async fn features(
    State(access): State<AccessService>,
    session: AuthSession,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<crate::access::model::FeatureState>>> {
    access.require_manager(&session, id).await?;
    Ok(Json(access.feature_states(id).await?))
}

/// Replaces the workspace's complete enabled-feature set.
#[utoipa::path(
    put, path = paths::workspaces::FEATURES, tag = "workspaces",
    params(("id" = Uuid, Path)),
    request_body = FeaturesUpdate,
    responses(
        (status = 200, body = Vec<crate::access::model::FeatureState>),
        (status = 401), (status = 403), (status = 404), (status = 422)
    )
)]
pub async fn put_features(
    State(access): State<AccessService>,
    session: AuthSession,
    client: ClientInfo,
    Path(id): Path<Uuid>,
    ApiJson(update): ApiJson<FeaturesUpdate>,
) -> AppResult<Json<Vec<crate::access::model::FeatureState>>> {
    access.require_manager(&session, id).await?;
    let context = AuditContext::user(session.user.id, &client);
    Ok(Json(access.set_features(context, id, update).await?))
}
