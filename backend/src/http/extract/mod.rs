//! Request extractors shared by all modules.

mod client;
mod json;
mod query;
mod upload;

pub use client::ClientInfo;
pub use json::{ApiJson, present};
pub use query::ApiQuery;
pub use upload::FileUpload;
