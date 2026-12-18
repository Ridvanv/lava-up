//! Users: accounts, their profiles and invitations. The lower module of the
//! two account modules: `auth` uses it for login, never the other way round
//! (account access administration lives in `auth`).

pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;
pub mod values;

use axum::{
    Router,
    routing::{get, post},
};

pub use service::UserService;

use crate::{http::paths::users as path, state::AppState};

pub fn routes() -> Router<AppState> {
    use handlers::{manage, read};
    Router::new()
        .route(path::COLLECTION, get(read::list).post(manage::invite))
        .route(path::ITEM, get(read::get))
        .route(path::INVITATION, post(manage::resend_invitation))
}
