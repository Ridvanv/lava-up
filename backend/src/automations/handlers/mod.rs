//! HTTP adapters. Permissions and JSON parsing live here; the service owns
//! every access and validation rule.

pub mod rules;
pub mod runs;

pub use rules::{create, delete, get, list, set_enabled, test, update};
pub use runs::{of_automation, of_task};

use crate::{
    auth::{Authorized, require},
    workspaces::model::Viewer,
};

type Reader = Authorized<require::ViewWork>;
type Manager = Authorized<require::ManageStatuses>;

fn viewer(caller: &Reader) -> Viewer {
    Viewer::of(&caller.session)
}

fn manager(caller: &Manager) -> Viewer {
    Viewer::of(&caller.session)
}
