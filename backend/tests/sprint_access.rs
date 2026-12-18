//! Who may read and change sprints, leads leaving, and archived groups.

mod common;

use common::{
    TestApp,
    groups::group_member,
    sprints::{create, sprint, sprints_of, start},
    tasks::Board,
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn only_sprint_managers_change_sprints_and_only_members_see_them(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (owner_id, owner) = app.logged_in("po@example.com", Role::ProductOwner).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (_, stranger) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let board = Board::new(&admin).await;
    board.join(&admin, owner_id).await;
    board.join(&admin, developer_id).await;
    let id = create(&admin, &board.group, "Sprint 1", developer_id).await;

    // Members read; product owners and developers cannot manage sprints.
    for member in [&owner, &developer] {
        member
            .get(&sprints_of(&board.group))
            .await
            .assert_status(200);
        member.get(&sprint(&id)).await.assert_status(200);
        let attempts = [
            member.post(&sprints_of(&board.group), json!({})).await,
            member.patch(&sprint(&id), json!({ "name": "Mine" })).await,
            member.post(&start(&id), json!({})).await,
        ];
        for attempt in attempts {
            attempt.assert_status(403);
        }
    }
    // A project manager outside the group sees nothing.
    stranger
        .get(&sprints_of(&board.group))
        .await
        .assert_status(404);
    stranger.get(&sprint(&id)).await.assert_status(404);
    stranger
        .post(&start(&id), json!({}))
        .await
        .assert_status(404);
}

#[sqlx::test]
async fn leads_are_cleared_when_they_leave_and_archived_groups_are_read_only(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (lead_id, _) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, lead_id).await;
    let id = create(&admin, &board.group, "Sprint 1", lead_id).await;

    admin
        .delete(&group_member(&board.group, lead_id))
        .await
        .assert_status(204);
    assert!(admin.get(&sprint(&id)).await.body["lead"].is_null());

    admin
        .post(
            &format!("/api/v1/groups/{}/archive", board.group),
            json!({}),
        )
        .await
        .assert_status(200);
    admin.get(&sprint(&id)).await.assert_status(200);
    admin
        .patch(&sprint(&id), json!({ "name": "Renamed" }))
        .await
        .assert_status(409);
    admin.post(&start(&id), json!({})).await.assert_status(409);
}
