//! Every condition is checked on the task as it stands when the job runs.

mod common;
#[path = "automation_conditions/once.rs"]
mod once;
#[path = "automation_conditions/subtasks.rs"]
mod subtasks;

use common::{
    TestApp, automations as api, fields, statuses, tags,
    tasks::{self, Board},
};
use lava_up::users::model::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

fn comment() -> Value {
    json!({ "kind": "post_comment", "body": "Matched" })
}

async fn assert_outcomes(app: &TestApp, rule: &str, expected: &[&str]) {
    let found = api::outcomes(&app.db, rule).await;
    let outcomes: Vec<&str> = found.iter().map(|row| row.0.as_str()).collect();
    assert_eq!(outcomes, expected, "rule {rule}");
}

#[sqlx::test]
async fn status_and_priority_conditions(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let workflow = statuses::list(&admin, &board.group).await;
    let progress = statuses::id_of(&workflow, "In Progress").to_owned();
    let task = tasks::create(&admin, &board.group, "Conditional").await;

    let status = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Status",
            "trigger": { "kind": "status_changed" },
            "conditions": [{ "kind": "status_in", "statuses": [&progress], "categories": [] }],
            "actions": [comment()]
        }),
    )
    .await;
    let category = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Category",
            "trigger": { "kind": "status_changed" },
            "conditions": [{ "kind": "status_in", "statuses": [], "categories": ["active"] }],
            "actions": [comment()]
        }),
    )
    .await;
    admin
        .patch(&tasks::task(&task), json!({ "status_id": &progress }))
        .await
        .assert_status(200);
    common::live::run_jobs(&app).await;
    assert_outcomes(&app, &status, &["succeeded"]).await;
    assert_outcomes(&app, &category, &["succeeded"]).await;

    let priority = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Priority",
            "trigger": { "kind": "priority_changed" },
            "conditions": [{ "kind": "priority_in", "priorities": ["high"] }],
            "actions": [comment()]
        }),
    )
    .await;
    let wrong = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Wrong priority",
            "trigger": { "kind": "priority_changed" },
            "conditions": [{ "kind": "priority_in", "priorities": ["low"] }],
            "actions": [comment()]
        }),
    )
    .await;
    admin
        .patch(&tasks::task(&task), json!({ "priority": "high" }))
        .await
        .assert_status(200);
    common::live::run_jobs(&app).await;
    assert_outcomes(&app, &priority, &["succeeded"]).await;
    assert_outcomes(&app, &wrong, &["skipped"]).await;
}

#[sqlx::test]
async fn tag_assignee_and_field_conditions(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    board.join(&admin, user_id).await;
    let tag = tags::create(&admin, &board.workspace, "Bug").await;
    let field = fields::create(&admin, &board.group, "Score", "number", &[]).await;
    let field_id = fields::id(&field);
    let task = tasks::create(&admin, &board.group, "Fields").await;

    let has_tag = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Tag",
            "trigger": { "kind": "tag_added" },
            "conditions": [{ "kind": "has_tag", "tag_id": &tag }],
            "actions": [comment()]
        }),
    )
    .await;
    let has_assignee = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Assignee",
            "trigger": { "kind": "assignee_added" },
            "conditions": [{ "kind": "assignee_includes", "user_id": user_id }],
            "actions": [comment()]
        }),
    )
    .await;
    admin
        .put(&tasks::task_tag(&task, &tag), json!({}))
        .await
        .assert_status(200);
    admin
        .put(&tasks::assignee(&task, user_id), json!({}))
        .await
        .assert_status(200);
    common::live::run_jobs(&app).await;
    assert_outcomes(&app, &has_tag, &["succeeded"]).await;
    assert_outcomes(&app, &has_assignee, &["succeeded"]).await;

    for (name, comparison, value, stored, expected) in [
        ("equals", "equals", json!(7), json!(7), "succeeded"),
        ("greater", "greater_than", json!(7), json!(5), "skipped"),
        ("less", "less_than", json!(7), json!(5), "succeeded"),
    ] {
        let rule = api::create(
            &admin,
            &board.group,
            json!({
                "name": name,
                "trigger": { "kind": "custom_field_changed" },
                "conditions": [{ "kind": "field", "field_id": &field_id,
                                 "comparison": comparison, "value": value }],
                "actions": [comment()]
            }),
        )
        .await;
        admin
            .put(
                &fields::value_of(&task, &field_id),
                json!({ "value": stored }),
            )
            .await
            .assert_status(200);
        common::live::run_jobs(&app).await;
        assert_outcomes(&app, &rule, &[expected]).await;
    }
}
