use utoipa::OpenApi;

use crate::push;

#[derive(OpenApi)]
#[openapi(paths(
    push::handlers::list_devices,
    push::handlers::register_device,
    push::handlers::unregister_device,
    push::handlers::get_preference,
    push::handlers::set_preference,
))]
pub struct PushPaths;
