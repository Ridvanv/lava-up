//! Authentication: login (browser cookies or native bearer tokens), sessions,
//! CSRF, two-factor authentication, password reset and account activation,
//! plus account access administration (role, deactivation, revoking
//! sessions) because those end or invalidate sessions.

pub mod dto;
pub mod handlers;
pub mod model;
pub mod password;
pub mod permission;
pub mod repository;
pub mod service;
pub mod session;
pub mod two_factor;

use axum::{
    Router,
    routing::{delete, get, post, put},
};

pub use permission::Permission;
pub use service::AuthService;
pub use session::{AuthSession, Authorized, require};

use crate::{
    http::paths::{auth as path, users as user_path},
    state::AppState,
};
use handlers::{
    account, accounts, session as session_handlers, token, two_factor as two_factor_handlers,
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(path::LOGIN, post(session_handlers::login))
        .route(
            path::LOGIN_TWO_FACTOR,
            post(session_handlers::login_two_factor),
        )
        .route(path::REFRESH, post(session_handlers::refresh))
        .route(path::LOGOUT, post(session_handlers::logout))
        .route(path::LOGOUT_ALL, post(session_handlers::logout_all))
        .route(path::ME, get(session_handlers::me))
        .route(path::PASSWORD_CHANGE, post(account::change_password))
        .route(path::PASSWORD_FORGOT, post(account::forgot_password))
        .route(path::PASSWORD_RESET, post(account::reset_password))
        .route(path::ACTIVATE, post(account::activate))
        .route(path::TOKEN, post(token::token_login))
        .route(path::TOKEN_TWO_FACTOR, post(token::token_two_factor))
        .route(path::TOKEN_REFRESH, post(token::token_refresh))
        .route(path::TWO_FACTOR_SETUP, post(two_factor_handlers::setup))
        .route(path::TWO_FACTOR_ENABLE, post(two_factor_handlers::enable))
        .route(path::TWO_FACTOR_DISABLE, post(two_factor_handlers::disable))
        .route(
            path::RECOVERY_CODES,
            post(two_factor_handlers::regenerate_recovery_codes),
        )
        .route(user_path::ROLE, put(accounts::change_role))
        .route(user_path::SESSIONS, delete(accounts::revoke_sessions))
        .route(user_path::DEACTIVATE, post(accounts::deactivate))
        .route(user_path::REACTIVATE, post(accounts::reactivate))
        .route(user_path::TWO_FACTOR, delete(accounts::reset_two_factor))
}
