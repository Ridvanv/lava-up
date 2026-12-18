//! HTTP handlers for tags. Reading and adding tags needs `work.view` (plus
//! access to the workspace, checked by the service); tidying the list and
//! tagging the workspace itself need `workspaces.manage`.

pub mod applied;
pub mod catalogue;

use crate::auth::{
    Authorized,
    require::{ManageWorkspaces, ViewWork},
};

type Reader = Authorized<ViewWork>;
type Admin = Authorized<ManageWorkspaces>;
