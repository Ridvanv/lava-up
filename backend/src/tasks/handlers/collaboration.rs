//! A task's watchers and its activity history. Reading needs `work.view`
//! and access to the task; members of its group follow it themselves.

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use super::{Reader, viewer};
use crate::{
    error::AppResult,
    http::{extract::ApiQuery, paths},
    pagination::{self, PageQuery, Paginated},
    tasks::{
        dto::{ActivityResponse, WatcherResponse},
        repository::watchers::Watcher,
        service::TaskService,
    },
};

/// Every watcher at once (a task has few).
fn complete(watchers: Vec<Watcher>) -> Paginated<WatcherResponse> {
    Paginated {
        items: watchers.into_iter().map(Into::into).collect(),
        next_cursor: None,
    }
}

/// The task's watchers, alphabetical. `404` if the caller cannot see the task.
#[utoipa::path(
    get, path = paths::tasks::WATCHERS, tag = "tasks",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Paginated<WatcherResponse>), (status = 401), (status = 404))
)]
pub async fn list_watchers(
    State(tasks): State<TaskService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Paginated<WatcherResponse>>> {
    Ok(Json(complete(tasks.watchers(viewer(&caller), id).await?)))
}

/// Follow the task. Only members of its group can.
#[utoipa::path(
    put, path = paths::tasks::MY_WATCH, tag = "tasks",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = Paginated<WatcherResponse>, description = "The watchers now"),
        (status = 404), (status = 409, description = "Not a member of the task's group"),
    )
)]
pub async fn watch(
    State(tasks): State<TaskService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Paginated<WatcherResponse>>> {
    Ok(Json(complete(tasks.watch(viewer(&caller), id).await?)))
}

/// Stop following the task (no-op if not following).
#[utoipa::path(
    delete, path = paths::tasks::MY_WATCH, tag = "tasks",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = Paginated<WatcherResponse>, description = "The watchers now"),
        (status = 404),
    )
)]
pub async fn unwatch(
    State(tasks): State<TaskService>,
    caller: Reader,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Paginated<WatcherResponse>>> {
    Ok(Json(complete(tasks.unwatch(viewer(&caller), id).await?)))
}

/// The task's history, oldest first, cursor-paginated.
#[utoipa::path(
    get, path = paths::tasks::ACTIVITY, tag = "tasks",
    params(("id" = Uuid, Path), PageQuery),
    responses(
        (status = 200, body = Paginated<ActivityResponse>), (status = 401), (status = 404),
        (status = 422, description = "Invalid limit or cursor"),
    )
)]
pub async fn activity(
    State(tasks): State<TaskService>,
    caller: Reader,
    Path(id): Path<Uuid>,
    ApiQuery(query): ApiQuery<PageQuery>,
) -> AppResult<Json<Paginated<ActivityResponse>>> {
    let page = pagination::page(query.limit, query.cursor.as_deref())?;
    let entries = tasks.activity(viewer(&caller), id, page).await?;
    Ok(Json(Paginated::from_rows(entries, page, |entry| entry.id)))
}
