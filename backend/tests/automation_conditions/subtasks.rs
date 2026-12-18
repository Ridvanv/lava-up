//! Subtask and sprint conditions on the triggering task.

use super::{
    PgPool, Role, TestApp, api, assert_outcomes, common, json,
    tasks::{self, Board},
};

#[sqlx::test]
async fn subtask_and_sprint_conditions(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    board.join(&admin, user_id).await;
    let parent = tasks::create(&admin, &board.group, "Parent").await;
    let child = tasks::create_with(
        &admin,
        &board.group,
        json!({ "title": "Child", "parent_task_id": &parent }),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let is_subtask = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Subtask",
            "trigger": { "kind": "priority_changed" },
            "conditions": [{ "kind": "subtask", "is_subtask": true }],
            "actions": [super::comment()]
        }),
    )
    .await;
    let top_level = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Top",
            "trigger": { "kind": "priority_changed" },
            "conditions": [{ "kind": "subtask", "is_subtask": false }],
            "actions": [super::comment()]
        }),
    )
    .await;
    admin
        .patch(&tasks::task(&child), json!({ "priority": "high" }))
        .await
        .assert_status(200);
    common::live::run_jobs(&app).await;
    assert_outcomes(&app, &is_subtask, &["succeeded"]).await;
    assert_outcomes(&app, &top_level, &["skipped"]).await;

    let sprint = common::sprints::create_active(&admin, &board.group, "Sprint", user_id).await;
    common::sprints::put_in_sprint(&app.db, &parent, &sprint).await;
    let in_sprint = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Sprint",
            "trigger": { "kind": "priority_changed" },
            "conditions": [{ "kind": "sprint", "in_sprint": true }],
            "actions": [super::comment()]
        }),
    )
    .await;
    admin
        .patch(&tasks::task(&parent), json!({ "priority": "high" }))
        .await
        .assert_status(200);
    common::live::run_jobs(&app).await;
    assert_outcomes(&app, &in_sprint, &["succeeded"]).await;

    // One rule per sprint: only the rule of the task's own sprint runs.
    let other = common::sprints::create(&admin, &board.group, "Next", user_id).await;
    let this_sprint = api::create(
        &admin,
        &board.group,
        json!({
            "name": "This sprint",
            "trigger": { "kind": "priority_changed" },
            "conditions": [{ "kind": "sprint", "in_sprint": true, "sprint_id": sprint }],
            "actions": [super::comment()]
        }),
    )
    .await;
    let next_sprint = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Next sprint",
            "trigger": { "kind": "priority_changed" },
            "conditions": [{ "kind": "sprint", "in_sprint": true, "sprint_id": other }],
            "actions": [super::comment()]
        }),
    )
    .await;
    admin
        .patch(&tasks::task(&parent), json!({ "priority": "low" }))
        .await
        .assert_status(200);
    common::live::run_jobs(&app).await;
    assert_outcomes(&app, &this_sprint, &["succeeded"]).await;
    assert_outcomes(&app, &next_sprint, &["skipped"]).await;

    // One rule per ticket: only the rule naming the changed task runs.
    let this_ticket = api::create(
        &admin,
        &board.group,
        json!({
            "name": "This ticket",
            "trigger": { "kind": "priority_changed" },
            "conditions": [{ "kind": "task_in", "task_ids": [parent] }],
            "actions": [super::comment()]
        }),
    )
    .await;
    let other_ticket = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Other ticket",
            "trigger": { "kind": "priority_changed" },
            "conditions": [{ "kind": "task_in", "task_ids": [child] }],
            "actions": [super::comment()]
        }),
    )
    .await;
    admin
        .patch(&tasks::task(&parent), json!({ "priority": "urgent" }))
        .await
        .assert_status(200);
    common::live::run_jobs(&app).await;
    assert_outcomes(&app, &this_ticket, &["succeeded"]).await;
    assert_outcomes(&app, &other_ticket, &["skipped"]).await;
    admin
        .post(
            &common::automations::group_rules(&board.group),
            json!({
                "name": "Empty",
                "trigger": { "kind": "task_created" },
                "conditions": [{ "kind": "task_in", "task_ids": [] }],
                "actions": [super::comment()]
            }),
        )
        .await
        .assert_status(422);

    let backlog = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Backlog",
            "trigger": { "kind": "priority_changed" },
            "conditions": [{ "kind": "sprint", "in_sprint": false }],
            "actions": [super::comment()]
        }),
    )
    .await;
    let loose = tasks::create(&admin, &board.group, "Backlog").await;
    admin
        .patch(&tasks::task(&loose), json!({ "priority": "high" }))
        .await
        .assert_status(200);
    common::live::run_jobs(&app).await;
    assert_outcomes(&app, &backlog, &["succeeded"]).await;
}
