//! People endpoints. Statuses and presence are visible to everyone signed in; a profile's
//! activity, tasks and comments only cover tasks the caller can see.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use sqlx::PgPool;
use uuid::Uuid;

use super::{dto::*, presence, repository};
use crate::{
    auth::{Authorized, permission::Permission, require::ViewWork},
    error::{AppError, AppResult},
    http::{extract::ApiJson, paths},
    infra::cache::Cache,
};

#[utoipa::path(get, path = paths::people::PRESENCE, tag = "people",
    responses((status = 200, body = Vec<PresenceResponse>)))]
pub async fn presence(
    State(db): State<PgPool>,
    State(cache): State<Cache>,
    _caller: Authorized<ViewWork>,
) -> AppResult<Json<Vec<PresenceResponse>>> {
    let rows = presence::directory(&cache, &db).await?;
    let ids: Vec<Uuid> = rows.iter().map(|row| row.user_id).collect();
    let live = presence::live(&cache, &ids).await;
    Ok(Json(
        rows.into_iter()
            .map(|row| {
                let seen = live.get(&row.user_id).copied();
                PresenceResponse::from_row(row, seen)
            })
            .collect(),
    ))
}

/// The app is open: marks the caller online for the next two minutes. Send every minute.
#[utoipa::path(post, path = paths::people::HEARTBEAT, tag = "people", request_body = HeartbeatRequest,
    responses((status = 204)))]
pub async fn heartbeat(
    State(db): State<PgPool>,
    State(cache): State<Cache>,
    caller: Authorized<ViewWork>,
    ApiJson(body): ApiJson<HeartbeatRequest>,
) -> AppResult<StatusCode> {
    let zone = body
        .time_zone
        .as_deref()
        .map(str::trim)
        .filter(|zone| valid_time_zone(zone));
    presence::beat(&cache, &db, caller.session.user.id, zone).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(put, path = paths::people::MY_STATUS, tag = "people", request_body = SetStatusRequest,
    responses((status = 200, body = PresenceResponse), (status = 422)))]
pub async fn set_status(
    State(db): State<PgPool>,
    State(cache): State<Cache>,
    caller: Authorized<ViewWork>,
    ApiJson(body): ApiJson<SetStatusRequest>,
) -> AppResult<Json<PresenceResponse>> {
    let status = body.validate()?;
    let me = caller.session.user.id;
    repository::set_status(
        &db,
        me,
        status.emoji.as_deref(),
        status.text.as_deref(),
        status.expires_at,
    )
    .await?;
    presence::forget_directory(&cache).await;
    mine(&db, &cache, me).await.map(Json)
}

#[utoipa::path(delete, path = paths::people::MY_STATUS, tag = "people", responses((status = 204)))]
pub async fn clear_status(
    State(db): State<PgPool>,
    State(cache): State<Cache>,
    caller: Authorized<ViewWork>,
) -> AppResult<StatusCode> {
    repository::set_status(&db, caller.session.user.id, None, None, None).await?;
    presence::forget_directory(&cache).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn mine(db: &PgPool, cache: &Cache, me: Uuid) -> AppResult<PresenceResponse> {
    let row = presence::directory(cache, db)
        .await?
        .into_iter()
        .find(|row| row.user_id == me)
        .ok_or(AppError::NotFound)?;
    let live = presence::live(cache, &[me]).await.remove(&me);
    Ok(PresenceResponse::from_row(row, live))
}

#[utoipa::path(patch, path = paths::people::MY_PROFILE, tag = "people", request_body = UpdateProfileRequest,
    responses((status = 200, body = ProfileResponse), (status = 422)))]
pub async fn update_profile(
    State(db): State<PgPool>,
    State(cache): State<Cache>,
    caller: Authorized<ViewWork>,
    ApiJson(body): ApiJson<UpdateProfileRequest>,
) -> AppResult<Json<ProfileResponse>> {
    let (description, time_zone) = body.validate()?;
    let me = caller.session.user.id;
    repository::update_profile(
        &db,
        me,
        description.as_ref().map(Option::as_deref),
        time_zone.as_ref().map(Option::as_deref),
    )
    .await?;
    presence::forget_directory(&cache).await;
    profile_of(&db, &cache, &caller, me).await.map(Json)
}

async fn profile_of(
    db: &PgPool,
    cache: &Cache,
    caller: &Authorized<ViewWork>,
    user_id: Uuid,
) -> AppResult<ProfileResponse> {
    let viewer = caller.viewer();
    let row = repository::profile(db, user_id, viewer.sees_all, viewer.user_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let show_email =
        user_id == viewer.user_id || caller.session.has_permission(Permission::UsersView);
    let live = presence::live(cache, &[user_id]).await.remove(&user_id);
    Ok(ProfileResponse::from_row(row, show_email, live))
}

#[utoipa::path(get, path = paths::people::PROFILE, tag = "people", params(("id" = Uuid, Path)),
    responses((status = 200, body = ProfileResponse), (status = 404)))]
pub async fn profile(
    State(db): State<PgPool>,
    State(cache): State<Cache>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ProfileResponse>> {
    profile_of(&db, &cache, &caller, id).await.map(Json)
}

#[utoipa::path(get, path = paths::people::ACTIVITY, tag = "people",
    params(("id" = Uuid, Path), ActivityQuery),
    responses((status = 200, body = Vec<ProfileActivityResponse>)))]
pub async fn activity(
    State(db): State<PgPool>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
    Query(query): Query<ActivityQuery>,
) -> AppResult<Json<Vec<ProfileActivityResponse>>> {
    let viewer = caller.viewer();
    let limit = query.limit.unwrap_or(30).clamp(1, 100);
    Ok(Json(
        repository::activity(
            &db,
            id,
            limit,
            viewer.sees_all,
            viewer.user_id,
            query.before,
        )
        .await?
        .into_iter()
        .map(Into::into)
        .collect(),
    ))
}

#[utoipa::path(get, path = paths::people::TASKS, tag = "people", params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<ProfileTaskResponse>)))]
pub async fn tasks(
    State(db): State<PgPool>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<ProfileTaskResponse>>> {
    let viewer = caller.viewer();
    Ok(Json(
        repository::tasks(&db, id, viewer.sees_all, viewer.user_id)
            .await?
            .into_iter()
            .map(Into::into)
            .collect(),
    ))
}

#[utoipa::path(get, path = paths::people::COMMENTS, tag = "people", params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<ProfileCommentResponse>)))]
pub async fn comments(
    State(db): State<PgPool>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<ProfileCommentResponse>>> {
    let viewer = caller.viewer();
    Ok(Json(
        repository::comments(&db, id, viewer.sees_all, viewer.user_id)
            .await?
            .into_iter()
            .map(Into::into)
            .collect(),
    ))
}
