//! The live RPC surface is in the `.proto` file, not here.

use utoipa::OpenApi;

use crate::live;

#[derive(OpenApi)]
#[openapi(paths(
    live::handlers::list,
    live::handlers::unread_count,
    live::handlers::mark_read,
    live::handlers::mark_all_read,
))]
pub struct LivePaths;
