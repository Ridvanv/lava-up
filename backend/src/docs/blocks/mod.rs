//! Block projection over canonical Markdown.
//!
//! Markdown (`doc_pages.body`) remains canonical. Blocks are a stable-ID
//! projection derived from Markdown and serialized back to Markdown on writes.
//! Unknown block types/attrs are refused.

mod model;
mod parse;
mod render;
pub(crate) mod snapshot;

pub use model::{Block, BlockAttrs, BlockType, RichText, RichTextMark};
pub use parse::parse_markdown;
pub use render::render_markdown;
pub use snapshot::{load_or_build, store, validate_and_render};

pub const MAX_BLOCKS: usize = 500;
pub const MAX_DEPTH: usize = 6;
