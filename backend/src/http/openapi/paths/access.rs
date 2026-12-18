use utoipa::OpenApi;

use crate::access::handlers;

#[derive(OpenApi)]
#[openapi(paths(
    handlers::me,
    handlers::get_role,
    handlers::put_role,
    handlers::fields,
    handlers::put_field,
    handlers::features,
    handlers::put_features,
))]
pub struct AccessPaths;
