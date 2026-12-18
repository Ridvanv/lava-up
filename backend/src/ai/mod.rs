//! AI features: the provider settings (Anthropic, OpenAI or Groq, with the model an admin picks)
//! and documents written from the work in Lava Up, such as the "opleverdocument".

pub mod client;
pub mod delivery;
pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;

use axum::{
    Router,
    routing::{get, post},
};

use crate::{http::paths::ai as path, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(path::STATUS, get(handlers::status))
        .route(
            path::SETTINGS,
            get(handlers::settings)
                .put(handlers::update_settings)
                .delete(handlers::clear_settings),
        )
        .route(path::MODELS, post(handlers::models))
        .route(path::TEST, post(handlers::test))
        .route(
            path::DELIVERY_DOCUMENTS,
            post(handlers::create_delivery_document),
        )
        .route(path::RUNS, get(handlers::runs))
        .route(path::RUN, get(handlers::run))
}
