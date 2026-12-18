//! HTTP handlers for sprints. Reading needs `work.view`; changing sprints
//! needs `sprints.manage`, planning tasks into them `backlog.manage`. Which
//! groups a caller can reach is decided by the service.

pub mod lifecycle;
pub mod planning;
pub mod point_locks;
pub mod sprints;

use crate::auth::{
    Authorized,
    require::{ManageBacklog, ManageSprints, ViewWork},
};

type Reader = Authorized<ViewWork>;
type Manager = Authorized<ManageSprints>;
type Planner = Authorized<ManageBacklog>;
