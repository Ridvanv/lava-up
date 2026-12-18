//! Actions run in order through the normal task services as the system actor.

#![allow(
    clippy::unwrap_used,
    reason = "a panic in an assertion helper is a test failure"
)]

mod common;

use common::{
    TestApp, automations as api, checklists, collaboration, fields, sprints, statuses, tags,
    tasks::{self, Board},
};
use lava_up::users::model::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

fn rule(name: &str, actions: Value) -> Value {
    rule_with(name, json!({ "kind": "task_created" }), actions)
}

fn rule_with(name: &str, trigger: Value, actions: Value) -> Value {
    json!({ "name": name, "trigger": trigger, "actions": actions })
}

async fn run(app: &TestApp) {
    common::live::run_jobs(app).await;
}

#[sqlx::test]
async fn status_priority_people_tags_and_fields_change(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (other_id, _) = app.logged_in("other@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, user_id).await;
    board.join(&admin, other_id).await;
    let workflow = statuses::list(&admin, &board.group).await;
    let done = statuses::id_of(&workflow, "Done").to_owned();
    let tag = tags::create(&admin, &board.workspace, "Bug").await;
    let field = fields::create(&admin, &board.group, "Score", "number", &[]).await;
    let field_id = fields::id(&field);

    let id = api::create(
        &admin,
        &board.group,
        rule(
            "Change everything",
            json!([
                { "kind": "set_status", "status_id": &done },
                { "kind": "set_priority", "priority": "high" },
                { "kind": "add_assignee", "user_id": user_id },
                { "kind": "add_tag", "tag_id": &tag },
                { "kind": "set_field", "field_id": &field_id, "value": 42 },
                { "kind": "post_comment", "body": "Done by automation" }
            ]),
        ),
    )
    .await;
    let task = tasks::create(&admin, &board.group, "Change me").await;
    run(&app).await;

    let stored = admin.get(&tasks::task(&task)).await.body;
    assert_eq!(stored["status"]["name"], "Done");
    assert_eq!(stored["priority"], "high");
    assert_eq!(stored["assignees"][0]["user_id"], user_id.to_string());
    assert_eq!(stored["tags"][0]["id"], tag);
    assert_eq!(fields::value_in(&stored, &field_id), json!(42.0));
    let comments = admin.get(&collaboration::comments_of(&task)).await.body;
    assert_eq!(comments["items"].as_array().unwrap().len(), 1);
    assert_eq!(comments["items"][0]["body"], "Done by automation");
    assert_eq!(api::outcomes(&app.db, &id).await.len(), 1);

    let removal = api::create(
        &admin,
        &board.group,
        rule(
            "Remove",
            json!([
                { "kind": "remove_assignee", "user_id": user_id },
                { "kind": "remove_tag", "tag_id": &tag }
            ]),
        ),
    )
    .await;
    let second = tasks::create(&admin, &board.group, "Remove from me").await;
    admin
        .put(&tasks::assignee(&second, user_id), json!({}))
        .await
        .assert_status(200);
    admin
        .put(&tasks::task_tag(&second, &tag), json!({}))
        .await
        .assert_status(200);
    run(&app).await;
    let stored = admin.get(&tasks::task(&second)).await.body;
    assert!(stored["assignees"].as_array().unwrap().is_empty());
    assert!(stored["tags"].as_array().unwrap().is_empty());
    assert_eq!(api::outcomes(&app.db, &removal).await.len(), 1);
}

#[sqlx::test]
async fn due_dates_subtasks_checklists_and_sprints(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    board.join(&admin, user_id).await;
    let sprint = sprints::create_active(&admin, &board.group, "Sprint", user_id).await;
    let tag = tags::create(&admin, &board.workspace, "Bug").await;

    let id = api::create(
        &admin,
        &board.group,
        rule_with(
            "Structure",
            json!({ "kind": "priority_changed" }),
            json!([
                { "kind": "set_relative_due_date", "days": 3, "base": "start_date" },
                { "kind": "create_subtask", "title": "Follow up" },
                { "kind": "add_checklist", "name": "Steps" },
                { "kind": "move_to_sprint", "sprint_id": &sprint }
            ]),
        ),
    )
    .await;
    let backlog = api::create(
        &admin,
        &board.group,
        rule_with(
            "Backlog",
            json!({ "kind": "tag_added" }),
            json!([{ "kind": "move_to_backlog" }]),
        ),
    )
    .await;
    let today = api::create(
        &admin,
        &board.group,
        rule_with(
            "Today",
            json!({ "kind": "status_changed" }),
            json!([{ "kind": "set_relative_due_date", "days": 1, "base": "today" }]),
        ),
    )
    .await;
    let task = tasks::create_with(
        &admin,
        &board.group,
        json!({ "title": "Plan", "start_date": "2026-11-20" }),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();

    admin
        .patch(&tasks::task(&task), json!({ "priority": "high" }))
        .await
        .assert_status(200);
    run(&app).await;
    let stored = admin.get(&tasks::task(&task)).await.body;
    assert_eq!(stored["due_date"], "2026-11-23");
    assert_eq!(stored["sprint_id"], sprint);
    assert_eq!(
        tasks::all_titles(&admin, &format!("/api/v1/tasks/{task}/subtasks"), 10).await,
        ["Follow up"]
    );
    let lists = admin.get(&checklists::checklists_of(&task)).await.body;
    assert_eq!(lists["items"][0]["name"], "Steps");
    assert_eq!(api::outcomes(&app.db, &id).await.len(), 1);

    admin
        .put(&tasks::task_tag(&task, &tag), json!({}))
        .await
        .assert_status(200);
    run(&app).await;
    assert!(admin.get(&tasks::task(&task)).await.body["sprint_id"].is_null());
    assert_eq!(api::outcomes(&app.db, &backlog).await.len(), 1);

    let workflow = statuses::list(&admin, &board.group).await;
    admin
        .patch(
            &tasks::task(&task),
            json!({ "status_id": statuses::id_of(&workflow, "In Progress") }),
        )
        .await
        .assert_status(200);
    run(&app).await;
    assert!(admin.get(&tasks::task(&task)).await.body["due_date"].is_string());
    assert_eq!(api::outcomes(&app.db, &today).await.len(), 1);
}
