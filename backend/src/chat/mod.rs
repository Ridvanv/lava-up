//! Realtime chat: channels for everyone or one space, private channels and direct messages.

pub mod dto;
pub mod emoji;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;

use axum::{
    Router,
    routing::{delete, get, patch, post},
};

pub use service::ChatService;

use crate::{http::paths::chat as path, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            path::CHANNELS,
            get(handlers::channels).post(handlers::create),
        )
        .route(path::DIRECT, post(handlers::direct))
        .route(path::CHANNEL, patch(handlers::update))
        .route(path::ARCHIVE, post(handlers::archive))
        .route(
            path::MEMBERS,
            get(handlers::members).post(handlers::add_member),
        )
        .route(path::MEMBER, delete(handlers::remove_member))
        .route(path::READ, post(handlers::mark_read))
        .route(path::TYPING, post(handlers::typing))
        .route(path::MESSAGES, get(handlers::messages).post(handlers::post))
        .route(
            path::MESSAGE,
            patch(handlers::edit).delete(handlers::delete),
        )
        .route(path::MENTIONS, get(handlers::mentions))
        .route(path::PEOPLE, get(handlers::people))
        .route(path::EMOJIS, get(emoji::emojis))
        .route(path::EMOJI_IMAGE, get(emoji::emoji_image))
}
