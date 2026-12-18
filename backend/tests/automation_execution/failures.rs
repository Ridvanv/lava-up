//! Archived targets and failing actions are recorded without undoing the
//! triggering change.

use super::{Board, PgPool, Role, TestApp, api, comment, common, json, tasks};

#[sqlx::test]
async fn archived_groups_fail_the_run_and_keep_the_trigger(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let id = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Archived",
            "trigger": { "kind": "priority_changed" },
            "actions": [comment()]
        }),
    )
    .await;
    let task = tasks::create(&admin, &board.group, "Keep me").await;
    admin
        .patch(&tasks::task(&task), json!({ "priority": "high" }))
        .await
        .assert_status(200);
    admin
        .post(
            &format!("/api/v1/groups/{}/archive", board.group),
            json!({}),
        )
        .await
        .assert_status(200);
    common::live::run_jobs(&app).await;
    assert_eq!(api::outcomes(&app.db, &id).await.len(), 1);
    assert_eq!(api::outcomes(&app.db, &id).await[0].0, "failed");
    assert_eq!(
        admin.get(&tasks::task(&task)).await.body["priority"],
        "high"
    );
}

#[sqlx::test]
async fn a_failing_action_does_not_undo_the_change(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let workflow = common::statuses::list(&admin, &board.group).await;
    let in_review = common::statuses::id_of(&workflow, "In Review").to_owned();
    let id = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Break",
            "trigger": { "kind": "priority_changed" },
            "actions": [{ "kind": "set_status", "status_id": &in_review }]
        }),
    )
    .await;
    admin
        .post(
            &format!("{}/archive", common::statuses::status(&in_review)),
            json!({}),
        )
        .await
        .assert_status(200);
    let task = tasks::create(&admin, &board.group, "Still changed").await;
    admin
        .patch(&tasks::task(&task), json!({ "priority": "high" }))
        .await
        .assert_status(200);
    common::live::run_jobs(&app).await;
    let runs = api::outcomes(&app.db, &id).await;
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].0, "failed");
    assert!(
        runs[0]
            .1
            .as_deref()
            .is_some_and(|e| e.contains("set_status"))
    );
    assert_eq!(
        admin.get(&tasks::task(&task)).await.body["priority"],
        "high"
    );
}

#[sqlx::test]
async fn archived_tasks_fail_the_run_and_keep_the_trigger(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let id = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Archived task",
            "trigger": { "kind": "priority_changed" },
            "actions": [comment()]
        }),
    )
    .await;
    let task = tasks::create(&admin, &board.group, "Archive me").await;
    admin
        .patch(&tasks::task(&task), json!({ "priority": "high" }))
        .await
        .assert_status(200);
    admin
        .post(&format!("{}/archive", tasks::task(&task)), json!({}))
        .await
        .assert_status(200);
    common::live::run_jobs(&app).await;
    assert_eq!(api::outcomes(&app.db, &id).await[0].0, "failed");
    assert_eq!(
        admin.get(&tasks::task(&task)).await.body["priority"],
        "high"
    );
}

#[sqlx::test]
async fn archived_workspaces_fail_the_run(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let id = api::create(
        &admin,
        &board.group,
        json!({
            "name": "Archived workspace",
            "trigger": { "kind": "priority_changed" },
            "actions": [comment()]
        }),
    )
    .await;
    let task = tasks::create(&admin, &board.group, "Keep me").await;
    admin
        .patch(&tasks::task(&task), json!({ "priority": "high" }))
        .await
        .assert_status(200);
    admin
        .post(
            &format!(
                "{}/{}/archive",
                common::workspaces::WORKSPACES,
                board.workspace
            ),
            json!({}),
        )
        .await
        .assert_status(200);
    common::live::run_jobs(&app).await;
    assert_eq!(api::outcomes(&app.db, &id).await[0].0, "failed");
}
