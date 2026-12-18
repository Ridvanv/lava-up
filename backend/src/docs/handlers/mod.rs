//! HTTP handlers for docs. Reading needs `work.view` and sight of the doc;
//! changes are checked by the service (scope, archive state, versions).

pub mod backlinks;
pub mod blocks;
pub mod docs;
pub mod files;
pub mod pages;
pub mod revisions;
