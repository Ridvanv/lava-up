//! Custom fields: per-group field definitions (name, fixed kind, options)
//! and typed values on the group's tasks. Values are filtered and sorted in
//! task lists through keys derived in `value`.

pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
pub mod service;
pub mod value;
pub mod values;

use axum::{
    Router,
    routing::{get, patch, post, put},
};

pub use service::FieldService;

use crate::{http::paths::fields as path, state::AppState};
use handlers::{fields, options, space, task_values};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(path::GROUP_FIELDS, get(fields::list).post(fields::create))
        .route(path::GROUP_FIELD_ORDER, put(fields::reorder))
        .route(
            path::ITEM,
            get(fields::get)
                .patch(fields::rename)
                .delete(fields::delete),
        )
        .route(path::ARCHIVE, post(fields::archive))
        .route(path::RESTORE, post(fields::restore))
        .route(path::OPTIONS, post(options::create))
        .route(path::OPTION_ORDER, put(options::reorder))
        .route(path::OPTION, patch(options::update).delete(options::delete))
        .route(
            path::SPACE_FIELDS,
            get(space::space_list)
                .post(space::space_add)
                .patch(space::space_rename),
        )
        .route(
            path::TASK_VALUE,
            put(task_values::set).delete(task_values::clear),
        )
}
