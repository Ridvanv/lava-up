use utoipa::OpenApi;

use crate::dashboards::handlers;

#[derive(OpenApi)]
#[openapi(paths(
    handlers::dashboards::list,
    handlers::dashboards::create,
    handlers::dashboards::get,
    handlers::dashboards::update,
    handlers::dashboards::archive,
    handlers::dashboards::restore,
    handlers::dashboards::delete,
    handlers::widgets::create,
    handlers::widgets::update,
    handlers::widgets::delete,
    handlers::widgets::layout,
    handlers::widgets::dashboard_data,
    handlers::widgets::widget_data,
))]
pub struct DashboardPaths;
