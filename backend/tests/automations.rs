//! Automation rules: CRUD, permissions, the per-group limit, dry runs and
//! cursor-paginated run history. Worker behaviour is covered in the other
//! automation test files.

mod common;

use common::{
    TestApp, automations as api, statuses,
    tasks::{self, Board},
};
use lava_up::users::model::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

fn config(name: &str) -> Value {
    json!({
        "name": name,
        "trigger": { "kind": "task_created" },
        "actions": [{ "kind": "post_comment", "body": "Automated" }]
    })
}

#[sqlx::test]
async fn managers_edit_and_readers_only_read(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (dev_id, dev) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, dev_id).await;

    let id = api::create(&admin, &board.group, config("On create")).await;
    let stored = admin.get(&api::rule(&id)).await;
    stored.assert_status(200);
    assert_eq!(stored.body["name"], "On create");
    assert_eq!(stored.body["created_by"], admin_id.to_string());
    assert_eq!(stored.body["trigger"]["kind"], "task_created");
    assert_eq!(stored.body["actions"][0]["body"], "Automated");

    let list = dev.get(&api::group_rules(&board.group)).await;
    list.assert_status(200);
    assert_eq!(list.body.as_array().unwrap().len(), 1);
    dev.get(&api::rule(&id)).await.assert_status(200);
    dev.patch(&api::rule(&id), json!({ "enabled": false }))
        .await
        .assert_status(403);
    dev.delete(&api::rule(&id)).await.assert_status(403);

    let patched = admin
        .patch(
            &api::rule(&id),
            json!({ "name": "Renamed", "enabled": false }),
        )
        .await;
    patched.assert_status(200);
    assert_eq!(patched.body["name"], "Renamed");
    assert_eq!(patched.body["enabled"], false);
    let toggled = admin
        .post(&api::enabled(&id), json!({ "enabled": true }))
        .await;
    toggled.assert_status(200);
    assert_eq!(toggled.body["enabled"], true);

    admin.delete(&api::rule(&id)).await.assert_status(204);
    admin.get(&api::rule(&id)).await.assert_status(404);
    let _ = admin_id;
}

#[sqlx::test]
async fn validation_rejects_invalid_rules_and_duplicate_names(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let other = Board::new(&admin).await;
    let foreign = statuses::list(&admin, &other.group).await;
    let done = statuses::id_of(&foreign, "Done").to_owned();

    api::create(&admin, &board.group, config("First")).await;
    admin
        .post(&api::group_rules(&board.group), config("first"))
        .await
        .assert_status(409);
    admin
        .post(
            &api::group_rules(&board.group),
            json!({ "name": "Empty", "trigger": { "kind": "task_created" }, "actions": [] }),
        )
        .await
        .assert_status(422);
    admin
        .post(
            &api::group_rules(&board.group),
            json!({
                "name": "Foreign status",
                "trigger": { "kind": "task_created" },
                "actions": [{ "kind": "set_status", "status_id": done.clone() }]
            }),
        )
        .await
        .assert_status(422);
    admin
        .post(
            &api::group_rules(&board.group),
            json!({
                "name": "Odd",
                "trigger": { "kind": "made_up" },
                "actions": [{ "kind": "post_comment", "body": "Hi" }]
            }),
        )
        .await
        .assert_status(400);
}

#[sqlx::test]
async fn a_group_holds_at_most_fifty_rules(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    for n in 0..50 {
        api::create(&admin, &board.group, config(&format!("Rule {n}"))).await;
    }
    admin
        .post(&api::group_rules(&board.group), config("One too many"))
        .await
        .assert_status(409);
    let list = admin.get(&api::group_rules(&board.group)).await;
    assert_eq!(list.body.as_array().unwrap().len(), 50);
}

#[sqlx::test]
async fn dry_run_reports_matching_conditions_without_changes(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let task = tasks::create(&admin, &board.group, "A task").await;
    let statuses = statuses::list(&admin, &board.group).await;
    let todo = statuses.first().unwrap().clone();
    let id = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Dry",
            "trigger": { "kind": "task_created" },
            "conditions": [
                { "kind": "status_in", "statuses": [todo["id"]], "categories": [] },
                { "kind": "subtask", "is_subtask": false }
            ],
            "actions": [{ "kind": "post_comment", "body": "Would post" }]
        }),
    )
    .await;

    let result = admin
        .post(&api::test(&id), json!({ "task_id": task }))
        .await;
    result.assert_status(200);
    assert_eq!(result.body["would_run"], true);
    assert_eq!(result.body["conditions"][0]["passed"], true);
    assert_eq!(result.body["conditions"][1]["passed"], true);
    assert_eq!(result.body["actions"][0]["kind"], "post_comment");
    assert_eq!(api::outcomes(&app.db, &id).await.len(), 0);
}

#[sqlx::test]
async fn runs_are_cursor_paginated_for_rules_and_tasks(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let id = api::create(&admin, &board.group, config("History")).await;
    for n in 0..3 {
        tasks::create(&admin, &board.group, &format!("Task {n}")).await;
    }
    common::live::run_jobs(&app).await;

    let first = admin.get(&format!("{}?limit=2", api::runs(&id))).await;
    first.assert_status(200);
    assert_eq!(first.body["items"].as_array().unwrap().len(), 2);
    let cursor = first.body["next_cursor"].as_str().unwrap();
    let second = admin
        .get(&format!("{}?limit=2&cursor={cursor}", api::runs(&id)))
        .await;
    second.assert_status(200);
    assert_eq!(second.body["items"].as_array().unwrap().len(), 1);
    assert!(second.body["next_cursor"].is_null());
    let task_id = first.body["items"][0]["task_id"].as_str().unwrap();
    let of_task = admin.get(&api::task_runs(task_id)).await;
    of_task.assert_status(200);
    assert_eq!(of_task.body["items"].as_array().unwrap().len(), 1);
}
