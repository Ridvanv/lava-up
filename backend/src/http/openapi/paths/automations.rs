use utoipa::OpenApi;

use crate::automations::handlers;

#[derive(OpenApi)]
#[openapi(paths(
    handlers::rules::create,
    handlers::rules::delete,
    handlers::rules::get,
    handlers::rules::list,
    handlers::rules::set_enabled,
    handlers::rules::test,
    handlers::rules::update,
    handlers::runs::of_automation,
    handlers::runs::of_task,
))]
pub struct AutomationPaths;
