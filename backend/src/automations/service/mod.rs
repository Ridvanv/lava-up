//! Automations use cases: rule management, dry runs and worker execution.
//!
//! Inherent impls are split by subject so each file stays small. REST checks
//! `statuses.manage` before calling the write methods; the worker calls them
//! with no HTTP session at all.

mod actions;
mod conditions;
mod due_date;
mod engine;
mod jobs;
mod manage;
mod manage_reads;
mod matcher;

use sqlx::PgPool;

use crate::{
    access::service::AccessService,
    groups::GroupService,
    live::NotificationService,
    sprints::SprintService,
    tasks::{
        TaskService, checklists::ChecklistService, comments::CommentService, fields::FieldService,
    },
};

/// Every service an action needs, so automation changes go through the same
/// validation and activity writes as a human change.
#[derive(Clone)]
pub struct AutomationDeps {
    pub groups: GroupService,
    pub tasks: TaskService,
    pub checklists: ChecklistService,
    pub comments: CommentService,
    pub fields: FieldService,
    pub sprints: SprintService,
    pub notifications: NotificationService,
}

#[derive(Clone)]
pub struct AutomationService {
    db: PgPool,
    access: AccessService,
    deps: AutomationDeps,
}

impl AutomationService {
    pub fn new(db: PgPool, access: AccessService, deps: AutomationDeps) -> Self {
        Self { db, access, deps }
    }

    pub fn db(&self) -> &PgPool {
        &self.db
    }
}
