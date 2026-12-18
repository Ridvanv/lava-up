//! Inviting users. Requires `users.manage`. Account access (role, status,
//! sessions, two-factor reset) is in `auth::handlers::accounts`.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    audit::AuditContext,
    auth::{Authorized, require::ManageUsers},
    error::AppResult,
    http::{
        extract::{ApiJson, ClientInfo},
        paths,
    },
    users::{
        dto::{InviteUserRequest, UserResponse},
        service::UserService,
    },
};

type Admin = Authorized<ManageUsers>;

fn context(caller: &Admin, client: &ClientInfo) -> AuditContext {
    AuditContext::user(caller.session.user.id, client)
}

/// Invite a user. They receive an email with a link to set their password.
#[utoipa::path(
    post, path = paths::users::COLLECTION, tag = "users",
    request_body = InviteUserRequest,
    responses(
        (status = 201, body = UserResponse),
        (status = 403, description = "Missing users.manage"),
        (status = 409, description = "Email already in use"),
        (status = 422, description = "Invalid input"),
    )
)]
pub async fn invite(
    State(users): State<UserService>,
    caller: Admin,
    client: ClientInfo,
    ApiJson(body): ApiJson<InviteUserRequest>,
) -> AppResult<(StatusCode, Json<UserResponse>)> {
    let invitation = users
        .invite(context(&caller, &client), body.into_command()?)
        .await?;
    Ok((StatusCode::CREATED, Json(invitation.user.into())))
}

/// Send a new activation link to a user who has not activated yet.
#[utoipa::path(
    post, path = paths::users::INVITATION, tag = "users",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = UserResponse), (status = 403), (status = 404), (status = 409))
)]
pub async fn resend_invitation(
    State(users): State<UserService>,
    _caller: Admin,
    Path(id): Path<Uuid>,
) -> AppResult<Json<UserResponse>> {
    Ok(Json(users.resend_invitation(id).await?.into()))
}
