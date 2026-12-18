//! Request, response and query shapes of the docs API.

mod blocks;
mod query;
mod requests;
mod responses;

pub use blocks::{PageBlocksResponse, ReplacePageBlocksRequest};
pub use query::{BacklinksQuery, DocsQuery, PagesQuery};
pub use requests::{
    CreateDocRequest, CreatePageRequest, MovePageRequest, RenameDocRequest, UpdatePageRequest,
};
pub use responses::{
    BacklinkResponse, DocResponse, PageResponse, PageRowResponse, RevisionDetailResponse,
    RevisionResponse,
};
