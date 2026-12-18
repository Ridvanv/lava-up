//! Helpers for automation tests.

use serde_json::{Value, json};
use uuid::Uuid;

use super::Client;

pub fn group_rules(group_id: &str) -> String {
    format!("/api/v1/groups/{group_id}/automations")
}

pub fn rule(id: &str) -> String {
    format!("/api/v1/automations/{id}")
}

pub fn enabled(id: &str) -> String {
    format!("/api/v1/automations/{id}/enabled")
}

pub fn runs(id: &str) -> String {
    format!("/api/v1/automations/{id}/runs")
}

pub fn task_runs(task_id: &str) -> String {
    format!("/api/v1/tasks/{task_id}/automation-runs")
}

pub fn test(id: &str) -> String {
    format!("/api/v1/automations/{id}/test")
}

/// Creates a rule and returns its id.
pub async fn create(client: &Client, group_id: &str, config: Value) -> String {
    let response = client.post(&group_rules(group_id), config).await;
    response.assert_status(201);
    response.body["id"].as_str().unwrap().to_owned()
}

/// Creates a rule with one trigger, no conditions and one action.
pub async fn simple(client: &Client, group_id: &str, trigger: Value, action: Value) -> String {
    create(
        client,
        group_id,
        json!({
            "name": format!("Rule {}", Uuid::now_v7().simple()),
            "trigger": trigger,
            "actions": [action]
        }),
    )
    .await
}

/// Outcome and error of each run of a rule, oldest first.
pub async fn outcomes(db: &sqlx::PgPool, automation_id: &str) -> Vec<(String, Option<String>)> {
    let id = Uuid::parse_str(automation_id).unwrap();
    sqlx::query_as!(
        Row,
        r#"SELECT outcome::text AS "outcome!", error FROM automations.automation_runs
           WHERE automation_id = $1 ORDER BY id"#,
        id,
    )
    .fetch_all(db)
    .await
    .unwrap()
    .into_iter()
    .map(|row| (row.outcome, row.error))
    .collect()
}

struct Row {
    outcome: String,
    error: Option<String>,
}

/// Chain depth of each activity of a task, oldest first.
pub async fn activity_depths(db: &sqlx::PgPool, task_id: &str) -> Vec<i32> {
    let id = Uuid::parse_str(task_id).unwrap();
    sqlx::query_scalar!(
        "SELECT chain_depth FROM tasks.task_activity WHERE task_id = $1 ORDER BY id",
        id,
    )
    .fetch_all(db)
    .await
    .unwrap()
}

/// Automation ids stamped on a task's activity, oldest first.
pub async fn activity_automations(db: &sqlx::PgPool, task_id: &str) -> Vec<Option<Uuid>> {
    let id = Uuid::parse_str(task_id).unwrap();
    sqlx::query_scalar!(
        "SELECT automation_id FROM tasks.task_activity WHERE task_id = $1 ORDER BY id",
        id,
    )
    .fetch_all(db)
    .await
    .unwrap()
}
