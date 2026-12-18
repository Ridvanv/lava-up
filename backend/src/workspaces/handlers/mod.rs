//! HTTP handlers for workspaces. Reading needs `work.view` (plus membership,
//! checked by the service); changes need `workspaces.manage`.

pub mod members;
pub mod point_scale;
pub mod time_zone;
pub mod workspaces;

use crate::{
    audit::AuditContext,
    auth::{
        Authorized,
        require::{ManageWorkspaces, ViewWork},
    },
    http::extract::ClientInfo,
    workspaces::model::Viewer,
};

type Reader = Authorized<ViewWork>;
type Admin = Authorized<ManageWorkspaces>;

fn viewer(caller: &Reader) -> Viewer {
    caller.viewer()
}

fn context(caller: &Admin, client: &ClientInfo) -> AuditContext {
    AuditContext::user(caller.session.user.id, client)
}
