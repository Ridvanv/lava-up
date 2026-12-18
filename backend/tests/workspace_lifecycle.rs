//! Workspace archiving, restoring and name uniqueness.

mod common;

use common::{
    TestApp,
    workspaces::{WORKSPACES, create, names},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn archiving_hides_the_workspace_and_restoring_brings_it_back(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let id = create(&admin, "Engineering").await;
    admin
        .put(
            &format!("{WORKSPACES}/{id}/members/{developer_id}"),
            json!({}),
        )
        .await
        .assert_status(204);

    let archived = admin
        .post(&format!("{WORKSPACES}/{id}/archive"), json!({}))
        .await;
    archived.assert_status(200);
    assert!(archived.body["archived_at"].is_string());
    developer
        .get(&format!("{WORKSPACES}/{id}"))
        .await
        .assert_status(404);
    assert!(names(&admin.get(WORKSPACES).await.body).is_empty());
    assert_eq!(
        names(&admin.get(&format!("{WORKSPACES}?archived=true")).await.body),
        ["Engineering"]
    );
    admin
        .patch(&format!("{WORKSPACES}/{id}"), json!({ "name": "Renamed" }))
        .await
        .assert_status(409);

    admin
        .post(&format!("{WORKSPACES}/{id}/restore"), json!({}))
        .await
        .assert_status(200);
    developer
        .get(&format!("{WORKSPACES}/{id}"))
        .await
        .assert_status(200);
}

#[sqlx::test]
async fn names_are_unique_among_active_workspaces(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let first = create(&admin, "Engineering").await;
    admin
        .post(WORKSPACES, json!({ "name": "ENGINEERING" }))
        .await
        .assert_status(409);

    admin
        .post(&format!("{WORKSPACES}/{first}/archive"), json!({}))
        .await
        .assert_status(200);
    create(&admin, "Engineering").await;
    admin
        .post(&format!("{WORKSPACES}/{first}/restore"), json!({}))
        .await
        .assert_status(409);
}
