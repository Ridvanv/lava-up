//! The documented operations, in three halves merged by [`super::document`]
//! (one list would make the file too long). Every REST route must appear here.

mod access;
mod automations;
mod chat;
mod core;
mod dashboards;
mod integrations;
mod live;
mod push;
mod sharing;
mod work;

pub use access::AccessPaths;
pub use automations::AutomationPaths;
pub use chat::ChatPaths;
pub use core::CorePaths;
pub use dashboards::DashboardPaths;
pub use integrations::IntegrationPaths;
pub use live::LivePaths;
#[allow(unused_imports, reason = "re-exported for openapi document merge")]
pub use push::PushPaths;
pub use sharing::SharingPaths;
pub use work::WorkPaths;
