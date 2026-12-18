//! Archiving, restoring, deleting and reordering statuses, and the limits.

mod common;

use common::{
    TestApp,
    statuses::{create, group, id_of, list, names, status, statuses_of},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn the_default_status_cannot_be_archived_or_deleted(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let group_id = group(&admin).await;
    let to_do = id_of(&list(&admin, &group_id).await, "To Do").to_owned();

    admin
        .post(&format!("{}/archive", status(&to_do)), json!({}))
        .await
        .assert_status(409);
    admin.delete(&status(&to_do)).await.assert_status(409);
    assert_eq!(list(&admin, &group_id).await.len(), 4);
}

#[sqlx::test]
async fn archived_statuses_leave_the_board_until_restored(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let group_id = group(&admin).await;
    let review = id_of(&list(&admin, &group_id).await, "In Review").to_owned();

    let archived = admin
        .post(&format!("{}/archive", status(&review)), json!({}))
        .await;
    archived.assert_status(200);
    assert!(archived.body["archived_at"].is_string());
    assert_eq!(
        names(&list(&admin, &group_id).await),
        ["To Do", "In Progress", "Done"]
    );
    let archived_list = admin
        .get(&format!("{}?archived=true", statuses_of(&group_id)))
        .await;
    assert_eq!(archived_list.body["items"][0]["name"], "In Review");
    assert!(archived_list.body["next_cursor"].is_null());

    // Read-only while archived, and its name stays taken.
    admin
        .patch(&status(&review), json!({ "name": "Review" }))
        .await
        .assert_status(409);
    admin
        .patch(&status(&review), json!({ "is_default": true }))
        .await
        .assert_status(409);
    admin
        .post(
            &statuses_of(&group_id),
            json!({ "name": "In Review", "color": "#000000", "category": "active" }),
        )
        .await
        .assert_status(409);

    admin
        .post(&format!("{}/restore", status(&review)), json!({}))
        .await
        .assert_status(200);
    assert_eq!(list(&admin, &group_id).await.len(), 4);
}

#[sqlx::test]
async fn unused_statuses_can_be_deleted(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let group_id = group(&admin).await;
    let blocked = create(&admin, &group_id, "Blocked", "cancelled").await;
    let blocked_id = blocked["id"].as_str().unwrap();

    admin.delete(&status(blocked_id)).await.assert_status(204);
    admin.delete(&status(blocked_id)).await.assert_status(404);
    // The freed position and name can be reused.
    let again = create(&admin, &group_id, "Blocked", "cancelled").await;
    assert_eq!(again["position"], 5);
}

#[sqlx::test]
async fn the_board_is_reordered_with_the_full_list_of_active_statuses(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let group_id = group(&admin).await;
    let statuses = list(&admin, &group_id).await;
    let [to_do, progress, review, done] =
        ["To Do", "In Progress", "In Review", "Done"].map(|name| id_of(&statuses, name).to_owned());
    admin
        .post(&format!("{}/archive", status(&review)), json!({}))
        .await
        .assert_status(200);
    let order_path = format!("{}/order", statuses_of(&group_id));

    let reordered = admin
        .put(
            &order_path,
            json!({ "status_ids": [done, to_do, progress] }),
        )
        .await;
    reordered.assert_status(200);
    let items = reordered.body["items"].as_array().unwrap();
    assert_eq!(names(items), ["Done", "To Do", "In Progress"]);
    let positions: Vec<_> = items.iter().map(|status| &status["position"]).collect();
    assert_eq!(positions, [1, 2, 3]);
    // The archived status is placed after the active ones.
    assert_eq!(admin.get(&status(&review)).await.body["position"], 4);

    for invalid in [
        json!({ "status_ids": [done, to_do] }),
        json!({ "status_ids": [done, to_do, progress, review] }),
        json!({ "status_ids": [done, done, to_do] }),
        json!({ "status_ids": [done, to_do, uuid::Uuid::now_v7()] }),
    ] {
        let response = admin.put(&order_path, invalid).await;
        response.assert_status(422);
        assert!(response.body["error"]["fields"]["status_ids"].is_string());
    }
}

#[sqlx::test]
async fn a_group_has_at_most_fifty_statuses(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let group_id = group(&admin).await;
    for number in 5..=50 {
        create(&admin, &group_id, &format!("Step {number}"), "active").await;
    }
    admin
        .post(
            &statuses_of(&group_id),
            json!({ "name": "One too many", "color": "#000000", "category": "active" }),
        )
        .await
        .assert_status(409);
    assert_eq!(list(&admin, &group_id).await.len(), 50);
}
