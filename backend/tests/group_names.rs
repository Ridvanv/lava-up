//! Group names (unique among the active groups of one workspace, ignoring case)
//! and group keys (unique in the workspace, permanent, never reused).

mod common;

use common::{
    TestApp,
    groups::{create, create_with_key, group, groups_of},
    workspaces::{self, names},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn names_are_unique_per_workspace_ignoring_case(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let engineering = workspaces::create(&admin, "Engineering").await;
    let marketing = workspaces::create(&admin, "Marketing").await;
    let backend = create(&admin, &engineering, "Backend").await;

    let duplicate = admin
        .post(
            &groups_of(&engineering),
            json!({ "name": "BACKEND", "key": "BE2" }),
        )
        .await;
    duplicate.assert_status(409);
    assert_eq!(duplicate.error_code(), "conflict");
    // The same name is fine in another workspace.
    create(&admin, &marketing, "Backend").await;

    let frontend = create(&admin, &engineering, "Frontend").await;
    admin
        .patch(&group(&frontend), json!({ "name": "backend" }))
        .await
        .assert_status(409);

    // An archived group frees its name; restoring then conflicts.
    admin
        .post(&format!("{}/archive", group(&backend)), json!({}))
        .await
        .assert_status(200);
    create(&admin, &engineering, "Backend").await;
    admin
        .post(&format!("{}/restore", group(&backend)), json!({}))
        .await
        .assert_status(409);
}

#[sqlx::test]
async fn concurrent_creates_with_one_name_leave_one_group(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    let path = groups_of(&workspace);

    let (first, second) = tokio::join!(
        admin.post(&path, json!({ "name": "Backend", "key": "BEA" })),
        admin.post(&path, json!({ "name": "backend", "key": "BEB" })),
    );
    let mut statuses = [first.status, second.status];
    statuses.sort_unstable();
    assert_eq!(statuses, [201, 409]);
    assert_eq!(names(&admin.get(&path).await.body).len(), 1);
}

#[sqlx::test]
async fn keys_are_permanent_and_never_reused_in_a_workspace(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let engineering = workspaces::create(&admin, "Engineering").await;
    let marketing = workspaces::create(&admin, "Marketing").await;
    let web = create_with_key(&admin, &engineering, "Web", "WEB").await;

    let taken = admin
        .post(
            &groups_of(&engineering),
            json!({ "name": "Website", "key": "web" }),
        )
        .await;
    taken.assert_status(409);
    assert_eq!(taken.error_code(), "conflict");
    // Another workspace may use the same key.
    create_with_key(&admin, &marketing, "Web", "WEB").await;

    // An archived group keeps its key, so it is never handed out again.
    admin
        .post(&format!("{}/archive", group(&web)), json!({}))
        .await
        .assert_status(200);
    admin
        .post(
            &groups_of(&engineering),
            json!({ "name": "Web", "key": "WEB" }),
        )
        .await
        .assert_status(409);

    // The key cannot be changed, and it is required.
    admin
        .patch(&group(&web), json!({ "key": "NEW" }))
        .await
        .assert_status(400);
    admin
        .post(&groups_of(&engineering), json!({ "name": "Keyless" }))
        .await
        .assert_status(400);
}
