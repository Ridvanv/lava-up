//! Tasks: the work inside a group.
//!
//! A task belongs to one group for life and gets a permanent key from it
//! (`WEB-142`). A subtask is a task with a parent: the same table, fields,
//! endpoints and rules; the parent only adds that a subtask stays in its
//! parent's group, never becomes its own ancestor (any depth otherwise), and
//! is archived and restored with its ancestors. Access follows the group
//! (see `service`). Checklists live in `checklists`.

pub mod attachments;
pub mod checklists;
pub mod comments;
pub mod dto;
pub mod fields;
pub mod filter;
pub mod group_links;
pub mod handlers;
pub mod links;
pub mod model;
pub mod order;
pub mod recurrence;
pub mod repository;
pub mod service;
pub mod tracking;
pub mod values;
pub mod work_notes;

use axum::{
    Router,
    routing::{get, post, put},
};

pub use service::TaskService;

use crate::{http::paths::tasks as path, state::AppState};
use handlers::{board, changes, collaboration, lists, planning, tasks};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(path::GROUP_TASKS, get(lists::list).post(tasks::create))
        .route(
            path::ITEM,
            get(tasks::get).patch(tasks::update).delete(tasks::delete),
        )
        .route(path::ARCHIVE, post(tasks::archive))
        .route(path::RESTORE, post(tasks::restore))
        .route(path::POSITION, put(changes::move_task))
        .route(path::SUBTASKS, get(lists::subtasks))
        .route(
            path::ASSIGNEE,
            put(changes::add_assignee).delete(changes::remove_assignee),
        )
        .route(path::TAG, put(changes::add_tag).delete(changes::remove_tag))
        .route(path::EPIC, put(planning::set_epic))
        .route(path::BOARD, get(board::board))
        .route(path::WATCHERS, get(collaboration::list_watchers))
        .route(
            path::MY_WATCH,
            put(collaboration::watch).delete(collaboration::unwatch),
        )
        .route(path::ACTIVITY, get(collaboration::activity))
        .route(path::BY_KEY, get(lists::by_key))
        .route(path::MINE, get(lists::mine))
        .merge(checklists::routes())
        .merge(attachments::routes())
        .merge(comments::routes())
        .merge(links::routes())
        .merge(tracking::routes())
        .merge(recurrence::routes())
        .merge(fields::routes())
        .route(
            crate::http::paths::tasks::GROUP_LINKS,
            get(group_links::handlers::list).post(group_links::handlers::create),
        )
        .route(
            crate::http::paths::tasks::GROUP_LINK,
            axum::routing::delete(group_links::handlers::remove),
        )
}
