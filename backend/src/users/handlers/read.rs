//! Listing and viewing users. Requires `users.view`.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use crate::{
    auth::{Authorized, require::ViewUsers},
    error::{AppError, AppResult},
    http::{extract::ApiQuery, paths},
    pagination::Paginated,
    users::{
        dto::{ListUsersQuery, UserResponse},
        service::UserService,
    },
};

/// List users in creation order, optionally filtered by status and role.
#[utoipa::path(
    get, path = paths::users::COLLECTION, tag = "users",
    params(ListUsersQuery),
    responses(
        (status = 200, body = Paginated<UserResponse>),
        (status = 401), (status = 403), (status = 422),
    )
)]
pub async fn list(
    State(users): State<UserService>,
    _caller: Authorized<ViewUsers>,
    ApiQuery(query): ApiQuery<ListUsersQuery>,
) -> AppResult<Json<Paginated<UserResponse>>> {
    let (filter, page) = query.into_parts()?;
    let rows = users.list(&filter, page).await?;
    Ok(Json(Paginated::from_rows(rows, page, |user| user.id)))
}

/// One user.
#[utoipa::path(
    get, path = paths::users::ITEM, tag = "users",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = UserResponse), (status = 401), (status = 403), (status = 404))
)]
pub async fn get(
    State(users): State<UserService>,
    _caller: Authorized<ViewUsers>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<UserResponse>> {
    let user = users.find(id).await?.ok_or(AppError::NotFound)?;
    Ok(Json(user.into()))
}
