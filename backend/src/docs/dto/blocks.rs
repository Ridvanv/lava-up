use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::docs::blocks::Block;

#[derive(Debug, Serialize, ToSchema)]
pub struct PageBlocksResponse {
    pub page_id: Uuid,
    pub version: i32,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ReplacePageBlocksRequest {
    /// The page version this edit is based on (optimistic concurrency).
    pub version: i32,
    /// Full block tree replacing the page body. Markdown is canonical; this is
    /// rendered to Markdown and validated through the normal page save path.
    pub blocks: Vec<Block>,
}
