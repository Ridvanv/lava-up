//! The request body for planning tasks into a sprint or the backlog.

use std::collections::HashSet;

use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    sprints::service::MAX_TASKS_PER_REQUEST,
};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanTasksRequest {
    /// 1 to 100 distinct top-level tasks of the group. Subtasks follow their
    /// parent.
    pub task_ids: Vec<Uuid>,
}

impl PlanTasksRequest {
    /// The task ids, checked for count and duplicates (`422`).
    pub fn into_task_ids(self) -> AppResult<Vec<Uuid>> {
        if !(1..=MAX_TASKS_PER_REQUEST).contains(&self.task_ids.len()) {
            return Err(AppError::field(
                "task_ids",
                format!("must list 1 to {MAX_TASKS_PER_REQUEST} tasks"),
            ));
        }
        let mut seen = HashSet::new();
        if !self.task_ids.iter().all(|id| seen.insert(*id)) {
            return Err(AppError::field("task_ids", "must not list a task twice"));
        }
        Ok(self.task_ids)
    }
}
