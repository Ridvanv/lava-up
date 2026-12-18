//! Every activity trigger fires through the worker exactly once.

mod common;

use common::{
    TestApp, automations as api, checklists, fields, statuses, tags,
    tasks::{self, Board},
};
use lava_up::users::model::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

fn comment() -> Value {
    json!({ "kind": "post_comment", "body": "Fired" })
}

async fn succeeded(app: &TestApp, rule: &str) {
    common::live::run_jobs(app).await;
    assert_eq!(
        api::outcomes(&app.db, rule).await,
        [("succeeded".into(), None)]
    );
}

#[sqlx::test]
async fn created_assignee_priority_and_tag(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    board.join(&admin, user_id).await;

    let created = api::simple(
        &admin,
        &board.group,
        json!({ "kind": "task_created" }),
        comment(),
    )
    .await;
    let task = tasks::create(&admin, &board.group, "Triggered").await;
    succeeded(&app, &created).await;

    let assigned = api::simple(
        &admin,
        &board.group,
        json!({ "kind": "assignee_added" }),
        comment(),
    )
    .await;
    admin
        .put(&tasks::assignee(&task, user_id), json!({}))
        .await
        .assert_status(200);
    succeeded(&app, &assigned).await;

    let priority = api::simple(
        &admin,
        &board.group,
        json!({ "kind": "priority_changed" }),
        comment(),
    )
    .await;
    admin
        .patch(&tasks::task(&task), json!({ "priority": "high" }))
        .await
        .assert_status(200);
    succeeded(&app, &priority).await;

    let tagged = api::simple(
        &admin,
        &board.group,
        json!({ "kind": "tag_added" }),
        comment(),
    )
    .await;
    let tag = tags::create(&admin, &board.workspace, "Bug").await;
    admin
        .put(&tasks::task_tag(&task, &tag), json!({}))
        .await
        .assert_status(200);
    succeeded(&app, &tagged).await;
}

#[sqlx::test]
async fn status_changed_matches_statuses_and_categories(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let workflow = statuses::list(&admin, &board.group).await;
    let todo = statuses::id_of(&workflow, "To Do").to_owned();
    let progress = statuses::id_of(&workflow, "In Progress").to_owned();
    let task = tasks::create(&admin, &board.group, "Moving").await;

    let by_status = api::simple(
        &admin,
        &board.group,
        json!({
            "kind": "status_changed",
            "from": { "type": "status", "status_id": todo },
            "to": { "type": "status", "status_id": progress }
        }),
        comment(),
    )
    .await;
    admin
        .patch(&tasks::task(&task), json!({ "status_id": &progress }))
        .await
        .assert_status(200);
    succeeded(&app, &by_status).await;

    let done = statuses::id_of(&workflow, "Done").to_owned();
    let by_category = api::simple(
        &admin,
        &board.group,
        json!({
            "kind": "status_changed",
            "to": { "type": "category", "category": "completed" }
        }),
        comment(),
    )
    .await;
    let from_category = api::simple(
        &admin,
        &board.group,
        json!({
            "kind": "status_changed",
            "from": { "type": "category", "category": "active" },
            "to": { "type": "category", "category": "completed" }
        }),
        comment(),
    )
    .await;
    admin
        .patch(&tasks::task(&task), json!({ "status_id": &done }))
        .await
        .assert_status(200);
    succeeded(&app, &by_category).await;
    succeeded(&app, &from_category).await;
}

#[sqlx::test]
async fn field_and_checklist_changes(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let field = fields::create(&admin, &board.group, "Score", "number", &[]).await;
    let field_id = fields::id(&field);
    let task = tasks::create(&admin, &board.group, "Fields").await;

    let specific = api::simple(
        &admin,
        &board.group,
        json!({ "kind": "custom_field_changed", "field_id": field_id }),
        comment(),
    )
    .await;
    admin
        .put(&fields::value_of(&task, &field_id), json!({ "value": 7 }))
        .await
        .assert_status(200);
    succeeded(&app, &specific).await;

    let any = api::simple(
        &admin,
        &board.group,
        json!({ "kind": "custom_field_changed" }),
        comment(),
    )
    .await;
    admin
        .put(&fields::value_of(&task, &field_id), json!({ "value": 9 }))
        .await
        .assert_status(200);
    succeeded(&app, &any).await;

    let completed = api::simple(
        &admin,
        &board.group,
        json!({ "kind": "checklist_completed" }),
        comment(),
    )
    .await;
    let list = admin
        .post(
            &checklists::checklists_of(&task),
            json!({ "name": "Steps" }),
        )
        .await;
    let list_id = checklists::str_id(&list.body);
    let item = admin
        .post(&checklists::items_of(&list_id), json!({ "text": "Step" }))
        .await;
    let item_id = checklists::str_id(&item.body["items"][0]);
    admin
        .patch(&checklists::item(&item_id), json!({ "done": true }))
        .await
        .assert_status(200);
    succeeded(&app, &completed).await;
}
