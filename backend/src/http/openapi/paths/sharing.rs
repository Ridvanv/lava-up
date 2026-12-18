use utoipa::OpenApi;

use crate::sharing::handlers;

#[derive(OpenApi)]
#[openapi(paths(
    handlers::create_link,
    handlers::create_grant,
    handlers::list,
    handlers::revoke,
    handlers::view_public,
    handlers::view_granted,
))]
pub struct SharingPaths;
