//! Account access administration: role, status, sessions and two-factor
//! reset of other users. Requires `users.manage`. The paths stay under
//! `/users/{id}`; the use cases live in `auth` because they end or
//! invalidate sessions.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    audit::AuditContext,
    auth::{AuthService, Authorized, require::ManageUsers},
    error::AppResult,
    http::{
        extract::{ApiJson, ClientInfo},
        paths,
    },
    users::dto::{ChangeRoleRequest, UserResponse},
};

type Admin = Authorized<ManageUsers>;

fn context(caller: &Admin, client: &ClientInfo) -> AuditContext {
    AuditContext::user(caller.session.user.id, client)
}

/// Change a user's role. The last active admin cannot be demoted.
#[utoipa::path(
    put, path = paths::users::ROLE, tag = "users",
    params(("id" = Uuid, Path)),
    request_body = ChangeRoleRequest,
    responses(
        (status = 200, body = UserResponse), (status = 403), (status = 404),
        (status = 409, description = "Would leave no active admin"),
    )
)]
pub async fn change_role(
    State(auth): State<AuthService>,
    caller: Admin,
    client: ClientInfo,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<ChangeRoleRequest>,
) -> AppResult<Json<UserResponse>> {
    let user = auth
        .change_role(context(&caller, &client), id, body.role)
        .await?;
    Ok(Json(user.into()))
}

/// Sign a user out on every device.
#[utoipa::path(
    delete, path = paths::users::SESSIONS, tag = "users",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403), (status = 404))
)]
pub async fn revoke_sessions(
    State(auth): State<AuthService>,
    caller: Admin,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    auth.revoke_sessions(context(&caller, &client), id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Remove a user's two-factor authentication (lost authenticator and recovery
/// codes). They log in with the password alone and can set it up again. The user
/// is notified by email.
#[utoipa::path(
    delete, path = paths::users::TWO_FACTOR, tag = "users",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204), (status = 403), (status = 404),
        (status = 409, description = "2FA is not on for this user"),
    )
)]
pub async fn reset_two_factor(
    State(auth): State<AuthService>,
    caller: Admin,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    auth.reset_two_factor(context(&caller, &client), id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Deactivate a user: blocks login and ends all their sessions.
#[utoipa::path(
    post, path = paths::users::DEACTIVATE, tag = "users",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = UserResponse), (status = 403), (status = 404),
        (status = 409, description = "Own account, or the last active admin"),
    )
)]
pub async fn deactivate(
    State(auth): State<AuthService>,
    caller: Admin,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<Json<UserResponse>> {
    let user = auth.deactivate(context(&caller, &client), id).await?;
    Ok(Json(user.into()))
}

/// Reactivate a deactivated user.
#[utoipa::path(
    post, path = paths::users::REACTIVATE, tag = "users",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = UserResponse), (status = 403), (status = 404),
        (status = 409, description = "User is not deactivated"),
    )
)]
pub async fn reactivate(
    State(auth): State<AuthService>,
    caller: Admin,
    client: ClientInfo,
    Path(id): Path<Uuid>,
) -> AppResult<Json<UserResponse>> {
    let user = auth.reactivate(context(&caller, &client), id).await?;
    Ok(Json(user.into()))
}
