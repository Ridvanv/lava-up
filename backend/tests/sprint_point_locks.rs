//! Hiding a sprint's story points from chosen people: only the locker changes or removes it.

mod common;

use common::{
    TestApp,
    sprints::{create, sprint},
    tasks::Board,
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

fn point_lock(id: &str) -> String {
    format!("/api/v1/sprints/{id}/point-lock")
}

#[sqlx::test]
async fn only_the_locker_changes_or_removes_a_point_lock(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (manager_id, manager) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, manager_id).await;
    board.join(&admin, developer_id).await;
    let id = create(&admin, &board.group, "Sprint 1", developer_id).await;

    // No lock yet; developers (no sprints.manage) cannot set one.
    let fresh = admin.get(&sprint(&id)).await;
    fresh.assert_status(200);
    assert!(fresh.body["point_lock"].is_null());
    developer
        .put(&point_lock(&id), json!({ "hidden_from": [manager_id] }))
        .await
        .assert_status(403);

    // Hiding only from yourself (or no one) is rejected; an unknown user too.
    admin
        .put(&point_lock(&id), json!({ "hidden_from": [admin_id] }))
        .await
        .assert_status(422);
    admin
        .put(
            &point_lock(&id),
            json!({ "hidden_from": [uuid::Uuid::now_v7()] }),
        )
        .await
        .assert_status(422);

    // The admin locks; the caller and duplicates are left out.
    let locked = admin
        .put(
            &point_lock(&id),
            json!({ "hidden_from": [developer_id, developer_id, admin_id] }),
        )
        .await;
    locked.assert_status(200);
    assert_eq!(locked.body["point_lock"]["locked_by"], json!(admin_id));
    assert_eq!(
        locked.body["point_lock"]["hidden_from"],
        json!([developer_id])
    );

    // Hidden people still read the sprint and see the lock.
    let seen = developer.get(&sprint(&id)).await;
    seen.assert_status(200);
    assert_eq!(
        seen.body["point_lock"]["hidden_from"],
        json!([developer_id])
    );

    // Another manager can neither change nor remove the admin's lock.
    manager
        .put(&point_lock(&id), json!({ "hidden_from": [developer_id] }))
        .await
        .assert_status(403);
    manager.delete(&point_lock(&id)).await.assert_status(403);

    // The locker changes it, then unlocks.
    let changed = admin
        .put(
            &point_lock(&id),
            json!({ "hidden_from": [developer_id, manager_id] }),
        )
        .await;
    changed.assert_status(200);
    assert_eq!(
        changed.body["point_lock"]["hidden_from"],
        json!([developer_id, manager_id])
    );
    let unlocked = admin.delete(&point_lock(&id)).await;
    unlocked.assert_status(200);
    assert!(unlocked.body["point_lock"].is_null());

    // Unlocking without a lock changes nothing.
    admin.delete(&point_lock(&id)).await.assert_status(200);
}

fn backlog_lock(workspace_id: &str) -> String {
    format!("/api/v1/workspaces/{workspace_id}/backlog/point-lock")
}

#[sqlx::test]
async fn a_space_backlog_has_its_own_point_lock(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (owner_id, owner) = app.logged_in("po@example.com", Role::ProductOwner).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, owner_id).await;
    board.join(&admin, developer_id).await;
    let path = backlog_lock(&board.workspace);

    let none = developer.get(&path).await;
    none.assert_status(200);
    assert!(none.body["point_lock"].is_null());

    // Developers cannot plan the backlog, so they cannot lock it.
    developer
        .put(&path, json!({ "hidden_from": [owner_id] }))
        .await
        .assert_status(403);

    // A product owner (backlog.manage) locks it; the admin cannot change or remove that lock.
    let locked = owner
        .put(&path, json!({ "hidden_from": [developer_id] }))
        .await;
    locked.assert_status(200);
    assert_eq!(locked.body["point_lock"]["locked_by"], json!(owner_id));
    let seen = developer.get(&path).await;
    assert_eq!(
        seen.body["point_lock"]["hidden_from"],
        json!([developer_id])
    );
    admin
        .put(&path, json!({ "hidden_from": [developer_id] }))
        .await
        .assert_status(403);
    admin.delete(&path).await.assert_status(403);

    let unlocked = owner.delete(&path).await;
    unlocked.assert_status(200);
    assert!(developer.get(&path).await.body["point_lock"].is_null());
}
