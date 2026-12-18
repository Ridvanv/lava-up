//! HTTP handlers for time tracking. Everything needs `work.view` and access
//! to the task; changes to an entry need to be the owner's or `tasks.manage`
//! (checked by the service).

pub mod entries;
pub mod mine;
pub mod summary;
pub mod timer;

use crate::{
    auth::{Authorized, require::ViewWork},
    tasks::service::TaskEditor,
};

type Reader = Authorized<ViewWork>;

fn editor(caller: &Reader) -> TaskEditor {
    TaskEditor::of(&caller.session)
}
