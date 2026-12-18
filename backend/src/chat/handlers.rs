//! Chat endpoints. Any signed-in user can chat; what they see follows space membership.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::dto::*;
use crate::{
    auth::{Authorized, require::ViewWork},
    error::AppResult,
    http::{extract::ApiJson, paths},
    state::AppState,
};

#[utoipa::path(get, path = paths::chat::CHANNELS, tag = "chat", responses((status = 200, body = Vec<ChannelResponse>)))]
pub async fn channels(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
) -> AppResult<Json<Vec<ChannelResponse>>> {
    Ok(Json(state.chat.channels(caller.viewer()).await?))
}

#[utoipa::path(post, path = paths::chat::CHANNELS, tag = "chat", request_body = CreateChannelRequest,
    responses((status = 201, body = ChannelResponse), (status = 404), (status = 409), (status = 422)))]
pub async fn create(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    ApiJson(body): ApiJson<CreateChannelRequest>,
) -> AppResult<(StatusCode, Json<ChannelResponse>)> {
    Ok((
        StatusCode::CREATED,
        Json(state.chat.create(caller.viewer(), body).await?),
    ))
}

#[utoipa::path(post, path = paths::chat::DIRECT, tag = "chat", request_body = DirectChannelRequest,
    responses((status = 200, body = ChannelResponse), (status = 404)))]
pub async fn direct(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    ApiJson(body): ApiJson<DirectChannelRequest>,
) -> AppResult<Json<ChannelResponse>> {
    Ok(Json(
        state.chat.direct(caller.viewer(), body.user_id).await?,
    ))
}

#[utoipa::path(patch, path = paths::chat::CHANNEL, tag = "chat", params(("id" = Uuid, Path)), request_body = UpdateChannelRequest,
    responses((status = 200, body = ChannelResponse), (status = 404), (status = 409), (status = 422)))]
pub async fn update(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<UpdateChannelRequest>,
) -> AppResult<Json<ChannelResponse>> {
    Ok(Json(state.chat.update(caller.viewer(), id, body).await?))
}

#[utoipa::path(post, path = paths::chat::ARCHIVE, tag = "chat", params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403), (status = 404)))]
pub async fn archive(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    state.chat.archive(caller.viewer(), id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(get, path = paths::chat::MEMBERS, tag = "chat", params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<ChannelMemberResponse>), (status = 404)))]
pub async fn members(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<ChannelMemberResponse>>> {
    Ok(Json(state.chat.members(caller.viewer(), id).await?))
}

#[utoipa::path(post, path = paths::chat::MEMBERS, tag = "chat", params(("id" = Uuid, Path)), request_body = AddChannelMemberRequest,
    responses((status = 204), (status = 404), (status = 409)))]
pub async fn add_member(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<AddChannelMemberRequest>,
) -> AppResult<StatusCode> {
    state
        .chat
        .add_member(caller.viewer(), id, body.user_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = paths::chat::MEMBER, tag = "chat", params(("id" = Uuid, Path), ("user_id" = Uuid, Path)),
    responses((status = 204), (status = 403), (status = 404)))]
pub async fn remove_member(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path((id, user_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    state
        .chat
        .remove_member(caller.viewer(), id, user_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = paths::chat::READ, tag = "chat", params(("id" = Uuid, Path)), responses((status = 204), (status = 404)))]
pub async fn mark_read(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    state.chat.mark_read(caller.viewer(), id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = paths::chat::TYPING, tag = "chat", params(("id" = Uuid, Path)), responses((status = 204), (status = 404)))]
pub async fn typing(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    state.chat.typing(caller.viewer(), id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(get, path = paths::chat::MESSAGES, tag = "chat", params(("id" = Uuid, Path), MessagesQuery),
    responses((status = 200, body = Vec<ChatMessageResponse>, description = "Newest first"), (status = 404)))]
pub async fn messages(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
    Query(query): Query<MessagesQuery>,
) -> AppResult<Json<Vec<ChatMessageResponse>>> {
    Ok(Json(
        state
            .chat
            .messages(
                caller.viewer(),
                id,
                query.parent_id,
                query.before,
                query.limit,
            )
            .await?,
    ))
}

#[utoipa::path(post, path = paths::chat::MESSAGES, tag = "chat", params(("id" = Uuid, Path)), request_body = PostMessageRequest,
    responses((status = 201, body = ChatMessageResponse), (status = 404), (status = 422)))]
pub async fn post(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<PostMessageRequest>,
) -> AppResult<(StatusCode, Json<ChatMessageResponse>)> {
    Ok((
        StatusCode::CREATED,
        Json(state.chat.post(caller.viewer(), id, body).await?),
    ))
}

#[utoipa::path(patch, path = paths::chat::MESSAGE, tag = "chat", params(("id" = Uuid, Path)), request_body = EditMessageRequest,
    responses((status = 200, body = ChatMessageResponse), (status = 403), (status = 404), (status = 422)))]
pub async fn edit(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<EditMessageRequest>,
) -> AppResult<Json<ChatMessageResponse>> {
    Ok(Json(state.chat.edit(caller.viewer(), id, body).await?))
}

#[utoipa::path(delete, path = paths::chat::MESSAGE, tag = "chat", params(("id" = Uuid, Path)),
    responses((status = 204), (status = 403), (status = 404)))]
pub async fn delete(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    state.chat.delete(caller.viewer(), id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(get, path = paths::chat::PEOPLE, tag = "chat", responses((status = 200, body = Vec<ChatPersonResponse>)))]
pub async fn people(
    State(state): State<AppState>,
    _caller: Authorized<ViewWork>,
) -> AppResult<Json<Vec<ChatPersonResponse>>> {
    Ok(Json(super::repository::people(&state.db).await?))
}

#[utoipa::path(get, path = paths::chat::MENTIONS, tag = "chat", params(MentionsQuery),
    responses((status = 200, body = Vec<MentionResultResponse>), (status = 422)))]
pub async fn mentions(
    State(state): State<AppState>,
    caller: Authorized<ViewWork>,
    Query(query): Query<MentionsQuery>,
) -> AppResult<Json<Vec<MentionResultResponse>>> {
    Ok(Json(
        state.chat.mention_search(caller.viewer(), query.q).await?,
    ))
}
