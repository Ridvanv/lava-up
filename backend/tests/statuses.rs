//! The default workflow, adding and editing statuses, and the default status.

mod common;

use common::{
    TestApp,
    statuses::{create, group, id_of, list, names, status, statuses_of},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn new_groups_start_with_the_default_workflow(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let group_id = group(&admin).await;

    let statuses = list(&admin, &group_id).await;
    assert_eq!(
        names(&statuses),
        ["To Do", "In Progress", "In Review", "Done"]
    );
    let categories: Vec<_> = statuses.iter().map(|status| &status["category"]).collect();
    assert_eq!(categories, ["not_started", "active", "active", "completed"]);
    let defaults: Vec<_> = statuses
        .iter()
        .map(|status| &status["is_default"])
        .collect();
    assert_eq!(defaults, [true, false, false, false]);
    let positions: Vec<_> = statuses.iter().map(|status| &status["position"]).collect();
    assert_eq!(positions, [1, 2, 3, 4]);
    assert_eq!(statuses[0]["group_id"], group_id.as_str());
    assert!(statuses[0]["color"].as_str().unwrap().starts_with('#'));
}

#[sqlx::test]
async fn new_statuses_go_to_the_end_and_names_stay_unique(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let group_id = group(&admin).await;

    let created = admin
        .post(
            &statuses_of(&group_id),
            json!({ "name": " Blocked ", "color": "#EF4444", "category": "cancelled" }),
        )
        .await;
    created.assert_status(201);
    assert_eq!(created.body["name"], "Blocked");
    assert_eq!(created.body["color"], "#ef4444");
    assert_eq!(created.body["position"], 5);
    assert_eq!(created.body["is_default"], false);

    let duplicate = admin
        .post(
            &statuses_of(&group_id),
            json!({ "name": "done", "color": "#000000", "category": "completed" }),
        )
        .await;
    duplicate.assert_status(409);
    assert_eq!(duplicate.error_code(), "conflict");

    let invalid = admin
        .post(
            &statuses_of(&group_id),
            json!({ "name": "", "color": "blue", "category": "active" }),
        )
        .await;
    invalid.assert_status(422);
    let fields = &invalid.body["error"]["fields"];
    assert!(
        fields["name"].is_string() && fields["color"].is_string(),
        "{fields}"
    );
    admin
        .post(
            &statuses_of(&group_id),
            json!({ "name": "Odd", "color": "#000000", "category": "someday" }),
        )
        .await
        .assert_status(400);
}

#[sqlx::test]
async fn statuses_are_edited_and_the_default_can_move(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let group_id = group(&admin).await;
    let statuses = list(&admin, &group_id).await;
    let review = id_of(&statuses, "In Review").to_owned();

    let edited = admin
        .patch(
            &status(&review),
            json!({ "name": "QA", "color": "#123ABC", "category": "completed" }),
        )
        .await;
    edited.assert_status(200);
    assert_eq!(edited.body["name"], "QA");
    assert_eq!(edited.body["color"], "#123abc");
    assert_eq!(edited.body["category"], "completed");
    admin
        .patch(&status(&review), json!({ "name": "TO DO" }))
        .await
        .assert_status(409);

    let backlog = create(&admin, &group_id, "Backlog", "not_started").await;
    let backlog_id = backlog["id"].as_str().unwrap();
    let promoted = admin
        .patch(&status(backlog_id), json!({ "is_default": true }))
        .await;
    promoted.assert_status(200);
    assert_eq!(promoted.body["is_default"], true);
    let after = list(&admin, &group_id).await;
    let defaults: Vec<&str> = after
        .iter()
        .filter(|status| status["is_default"] == true)
        .map(|status| status["name"].as_str().unwrap())
        .collect();
    assert_eq!(defaults, ["Backlog"]);

    let unset = admin
        .patch(&status(backlog_id), json!({ "is_default": false }))
        .await;
    unset.assert_status(422);
    assert!(unset.body["error"]["fields"]["is_default"].is_string());

    let fetched = admin.get(&status(backlog_id)).await;
    fetched.assert_status(200);
    assert_eq!(fetched.body["name"], "Backlog");
    admin
        .get(&status(&uuid::Uuid::now_v7().to_string()))
        .await
        .assert_status(404);
}
