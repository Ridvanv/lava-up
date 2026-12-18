use std::collections::HashMap;
use uuid::Uuid;

use super::TaskService;
use crate::{
    error::AppResult,
    tasks::{dto::TaskResponse, group_links, model::Task},
};

impl TaskService {
    pub async fn task_response(&self, task: Task) -> AppResult<TaskResponse> {
        let mut resp = TaskResponse::from(task.clone());
        resp.linked_group_ids =
            group_links::repository::list_group_ids_for_task(&self.db, task.id).await?;
        Ok(resp)
    }

    pub async fn task_responses(&self, tasks: Vec<Task>) -> AppResult<Vec<TaskResponse>> {
        self.task_responses_in_group(tasks, None).await
    }

    pub async fn task_responses_in_group(
        &self,
        tasks: Vec<Task>,
        context_group: Option<Uuid>,
    ) -> AppResult<Vec<TaskResponse>> {
        let ids: Vec<Uuid> = tasks.iter().map(|t| t.id).collect();
        let pairs = group_links::repository::list_group_ids_for_tasks(&self.db, &ids).await?;
        let mut map: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
        for (task_id, group_id) in pairs {
            map.entry(task_id).or_default().push(group_id);
        }
        Ok(tasks
            .into_iter()
            .map(|t| {
                let mut r = TaskResponse::from(t.clone());
                r.linked_group_ids = map.remove(&t.id).unwrap_or_default();
                r.is_linked = context_group.is_some_and(|g| g != t.group_id);
                r
            })
            .collect())
    }

    pub async fn task_responses_from_responses(
        &self,
        rows: Vec<TaskResponse>,
    ) -> AppResult<Vec<TaskResponse>> {
        self.task_responses_in_group_items(rows, None).await
    }

    pub async fn task_responses_in_group_items(
        &self,
        mut rows: Vec<TaskResponse>,
        context_group: Option<Uuid>,
    ) -> AppResult<Vec<TaskResponse>> {
        let ids: Vec<Uuid> = rows.iter().map(|t| t.id).collect();
        let pairs = group_links::repository::list_group_ids_for_tasks(&self.db, &ids).await?;
        let mut map: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
        for (task_id, group_id) in pairs {
            map.entry(task_id).or_default().push(group_id);
        }
        for r in &mut rows {
            r.linked_group_ids = map.remove(&r.id).unwrap_or_default();
            r.is_linked = context_group.is_some_and(|g| g != r.group_id);
        }
        Ok(rows)
    }
}
