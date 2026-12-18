//! HTTP layer: router assembly and middleware.

pub mod extract;
mod health;
mod middleware;
mod openapi;
pub mod paths;

use axum::{Router, extract::DefaultBodyLimit, routing::get};

/// The OpenAPI document as pretty JSON, exactly as `GET /api/v1/openapi.json`
/// serves it. Needs no database or configuration (`lava-up openapi`).
pub fn openapi_json() -> String {
    serde_json::to_string_pretty(&openapi::document()).unwrap_or_else(|_| "{}".to_owned())
}

use crate::{
    access, audit, auth, automations, backup, dashboards, docs, epics, error::AppError, groups,
    integrations, live, prep_lists, push, reporting, search, sharing, sprints, state::AppState,
    statuses, tasks, teams, templates, todo_lists, users, workspaces,
};

/// Builds the full application router. Every path comes from [`paths`].
pub fn router(state: AppState) -> Router {
    // Connect RPC is a typed service, not a REST route. It captures the state
    // it needs at build time, so it can be mounted as an Axum service.
    // Doc updates are ~1 MB; the REST body limit stays 64 KiB. The inner
    // layer's extension wins over the global one in `middleware::apply`.
    let rpc = Router::new()
        .nest_service(
            paths::live::RPC_PREFIX,
            live::rpc::router(&state).into_axum_service(),
        )
        .layer(DefaultBodyLimit::max(docs::realtime::MAX_RPC_BODY_BYTES));
    let app = Router::new()
        .route(paths::health::CHECK, get(health::check))
        .route(paths::OPENAPI_SPEC, get(openapi::spec))
        .merge(auth::routes())
        .merge(access::routes())
        .merge(users::routes())
        .merge(audit::routes())
        .merge(workspaces::routes())
        .merge(groups::routes())
        .merge(teams::routes())
        .merge(prep_lists::routes())
        .merge(statuses::routes())
        .merge(automations::routes())
        .merge(sprints::routes())
        .merge(epics::routes())
        .merge(tasks::routes())
        .merge(reporting::routes())
        .merge(dashboards::routes())
        .merge(docs::routes())
        .merge(search::routes())
        .merge(live::routes())
        .merge(push::routes())
        .merge(sharing::routes())
        .merge(todo_lists::routes())
        .merge(crate::chat::routes())
        .merge(tasks::work_notes::routes())
        .merge(crate::planner::routes())
        .merge(crate::ai::routes())
        .merge(crate::people::routes())
        .merge(templates::routes())
        .merge(integrations::github::routes())
        .merge(backup::routes())
        .merge(crate::settings::routes())
        .merge(rpc)
        .fallback(|| async { AppError::NotFound })
        .with_state(state);

    middleware::apply(app)
}
