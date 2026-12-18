//! REST handlers for stored notifications. The RPC stream never writes state.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    auth::AuthSession,
    error::{AppError, AppResult},
    http::paths,
    live::{
        dto::{NotificationQuery, NotificationResponse, UnreadCountResponse},
        service::NotificationService,
    },
    pagination::{self, Paginated},
};

/// Lists the caller's notifications, newest first.
#[utoipa::path(
    get, path = paths::live::NOTIFICATIONS, tag = "notifications",
    params(NotificationQuery),
    responses(
        (status = 200, body = Paginated<NotificationResponse>),
        (status = 401), (status = 422, description = "Invalid limit or cursor"),
    )
)]
pub async fn list(
    State(notifications): State<NotificationService>,
    caller: AuthSession,
    Query(query): Query<NotificationQuery>,
) -> AppResult<Json<Paginated<NotificationResponse>>> {
    let page = pagination::page(query.limit, query.cursor.as_deref())?;
    let rows = notifications.list(caller.user.id, page).await?;
    Ok(Json(Paginated::from_rows(rows, page, |row| row.id)))
}

/// The unread badge value.
#[utoipa::path(
    get, path = paths::live::UNREAD_COUNT, tag = "notifications",
    responses((status = 200, body = UnreadCountResponse), (status = 401))
)]
pub async fn unread_count(
    State(notifications): State<NotificationService>,
    caller: AuthSession,
) -> AppResult<Json<UnreadCountResponse>> {
    let unread = notifications.unread_count(caller.user.id).await?;
    Ok(Json(UnreadCountResponse { unread }))
}

/// Marks one notification read. Repeated calls succeed.
#[utoipa::path(
    post, path = paths::live::NOTIFICATION_READ, tag = "notifications",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 401), (status = 404))
)]
pub async fn mark_read(
    State(notifications): State<NotificationService>,
    caller: AuthSession,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    if !notifications.mark_read(caller.user.id, id).await? {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Marks every notification of the caller read.
#[utoipa::path(
    post, path = paths::live::NOTIFICATIONS_READ_ALL, tag = "notifications",
    responses((status = 204), (status = 401))
)]
pub async fn mark_all_read(
    State(notifications): State<NotificationService>,
    caller: AuthSession,
) -> AppResult<StatusCode> {
    notifications.mark_all_read(caller.user.id).await?;
    Ok(StatusCode::NO_CONTENT)
}
