//! Docs: pages of Markdown next to the tasks. A doc belongs to a group or to a
//! workspace; its pages form a tree of at most five levels. Bodies are stored
//! as Markdown source and checked on every save (`markdown`). Each save keeps a
//! revision, and a save names the version it edits, so concurrent edits never
//! overwrite each other silently.

pub mod blocks;
pub mod dto;
pub mod handlers;
pub mod markdown;
pub mod model;
pub mod realtime;
pub mod repository;
pub mod service;
pub mod values;

use axum::{
    Router,
    routing::{delete, get, post},
};

pub use service::DocService;

use crate::{http::paths::docs as path, state::AppState};
use handlers::{backlinks, blocks as block_handlers, docs, files, pages, revisions};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(path::WORKSPACE_DOCS, get(docs::list).post(docs::create))
        .route(path::ITEM, get(docs::get).patch(docs::rename))
        .route(path::ARCHIVE, post(docs::archive))
        .route(path::RESTORE, post(docs::restore))
        .route(path::PAGES, get(pages::children).post(pages::create))
        .route(path::PAGE, get(pages::get).patch(pages::edit))
        .route(path::PAGE_MOVE, post(pages::move_page))
        .route(path::PAGE_ARCHIVE, post(pages::archive))
        .route(path::PAGE_RESTORE, post(pages::restore))
        .route(
            path::PAGE_BLOCKS,
            get(block_handlers::get).put(block_handlers::replace),
        )
        .route(path::REVISIONS, get(revisions::list))
        .route(path::REVISION, get(revisions::get))
        .route(path::REVISION_RESTORE, post(revisions::restore))
        .route(path::TASK_BACKLINKS, get(backlinks::of_task))
        .route(path::PAGE_FILES, get(files::list).post(files::upload))
        .route(path::PAGE_FILE, delete(files::delete))
}
