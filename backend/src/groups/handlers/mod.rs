//! HTTP handlers for groups. Reading needs `work.view`; changes need
//! `groups.manage`. Which groups a caller can reach is decided by the service.

pub mod groups;
pub mod members;
pub mod tags;
pub mod teams;

use crate::{
    audit::AuditContext,
    auth::{
        Authorized,
        require::{ManageGroups, ViewWork},
    },
    http::extract::ClientInfo,
    workspaces::model::Viewer,
};

type Reader = Authorized<ViewWork>;
type Manager = Authorized<ManageGroups>;

fn reader(caller: &Reader) -> Viewer {
    caller.viewer()
}

/// The manager as a viewer (what they can reach) and as an audit actor.
fn manager(caller: &Manager, client: &ClientInfo) -> (Viewer, AuditContext) {
    let session = &caller.session;
    (caller.viewer(), AuditContext::user(session.user.id, client))
}
