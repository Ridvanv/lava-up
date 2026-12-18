//! Services own transactions, access rules and validation;
//! repositories only run SQL and handlers only map HTTP.

mod data;
mod manage;
mod validate;
mod visibility;
mod widgets;

use sqlx::PgPool;

use crate::{access::service::AccessService, reporting::ReportingService, tasks::TaskService};

#[derive(Clone)]
pub struct DashboardService {
    pub(super) db: PgPool,
    pub(super) access: AccessService,
    pub(super) reporting: ReportingService,
    pub(super) tasks: TaskService,
}

impl DashboardService {
    pub fn new(
        db: PgPool,
        access: AccessService,
        reporting: ReportingService,
        tasks: TaskService,
    ) -> Self {
        Self {
            db,
            access,
            reporting,
            tasks,
        }
    }
}
