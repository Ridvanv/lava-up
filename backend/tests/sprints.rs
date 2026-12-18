//! Planning, editing and listing sprints, and their validation.

mod common;

use common::{
    TestApp,
    sprints::{create, sprint, sprints_of, start},
    tasks::Board,
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn project_managers_plan_and_edit_sprints(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (lead_id, manager) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let board = Board::new(&admin).await;
    board.join(&admin, lead_id).await;

    let body = json!({
        "name": " Sprint 1 ", "goal": "Ship login", "start_date": "2026-11-23",
        "end_date": "2026-12-04", "lead_id": lead_id,
    });
    let created = manager.post(&sprints_of(&board.group), body).await;
    created.assert_status(201);
    assert_eq!(created.body["name"], "Sprint 1");
    assert_eq!(created.body["status"], "planned");
    assert_eq!(created.body["start_date"], "2026-11-23");
    assert_eq!(created.body["lead"]["user_id"], lead_id.to_string());
    assert_eq!(created.body["lead"]["display_name"], "Test User");
    assert!(created.body["started_at"].is_null() && created.body["completed_at"].is_null());
    let id = created.body["id"].as_str().unwrap();

    let duplicate = json!({
        "name": "SPRINT 1", "start_date": "2026-12-07", "end_date": "2026-12-18", "lead_id": lead_id,
    });
    let response = manager.post(&sprints_of(&board.group), duplicate).await;
    response.assert_status(409);

    // Edits: rename, clear the goal, move the end; dates stay in order.
    let edited = manager
        .patch(
            &sprint(id),
            json!({ "name": "Sprint One", "goal": null, "end_date": "2026-12-11" }),
        )
        .await;
    edited.assert_status(200);
    assert_eq!(edited.body["name"], "Sprint One");
    assert!(edited.body["goal"].is_null());
    assert_eq!(edited.body["end_date"], "2026-12-11");
    let reversed = manager
        .patch(&sprint(id), json!({ "start_date": "2026-12-12" }))
        .await;
    reversed.assert_status(422);
    assert!(reversed.body["error"]["fields"]["start_date"].is_string());

    // A change that changes nothing writes nothing.
    let unchanged = manager
        .patch(&sprint(id), json!({ "name": "Sprint One" }))
        .await;
    assert_eq!(unchanged.body["updated_at"], edited.body["updated_at"]);
}

#[sqlx::test]
async fn invalid_sprints_are_rejected_with_field_errors(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (member_id, _) = app.logged_in("dev@example.com", Role::Developer).await;
    let outsider_id = app
        .create_user("outsider@example.com", Role::Developer)
        .await;
    let board = Board::new(&admin).await;
    board.join(&admin, member_id).await;
    let path = sprints_of(&board.group);

    let invalid = admin
        .post(
            &path,
            json!({ "name": "", "start_date": "2026-12-04", "end_date": "2026-11-23", "lead_id": member_id }),
        )
        .await;
    invalid.assert_status(422);
    let fields = &invalid.body["error"]["fields"];
    assert!(
        fields["name"].is_string() && fields["end_date"].is_string(),
        "{fields}"
    );

    let bad_date = admin
        .post(
            &path,
            json!({ "name": "S", "start_date": "23.11.2026", "end_date": "2026-11-30", "lead_id": member_id }),
        )
        .await;
    bad_date.assert_status(422);
    assert!(bad_date.body["error"]["fields"]["start_date"].is_string());

    // The lead must be an active member of the group.
    let body = |lead: uuid::Uuid| json!({ "name": "S", "start_date": "2026-11-23", "end_date": "2026-11-30", "lead_id": lead });
    for lead in [outsider_id, uuid::Uuid::now_v7()] {
        let response = admin.post(&path, body(lead)).await;
        response.assert_status(422);
        assert!(response.body["error"]["fields"]["lead_id"].is_string());
    }
    sqlx::query!(
        "UPDATE auth.users SET status = 'deactivated' WHERE id = $1",
        member_id
    )
    .execute(&app.db)
    .await
    .unwrap();
    admin.post(&path, body(member_id)).await.assert_status(422);
    admin
        .post(&path, json!({ "name": "S", "extra": 1 }))
        .await
        .assert_status(400);
}

#[sqlx::test]
async fn sprints_list_by_status_and_page(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (lead_id, _) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, lead_id).await;
    let first = create(&admin, &board.group, "Sprint 1", lead_id).await;
    create(&admin, &board.group, "Sprint 2", lead_id).await;
    create(&admin, &board.group, "Sprint 3", lead_id).await;
    admin
        .post(&start(&first), json!({}))
        .await
        .assert_status(200);

    let path = sprints_of(&board.group);
    let active = admin.get(&format!("{path}?status=active")).await;
    assert_eq!(active.body["items"].as_array().unwrap().len(), 1);
    assert_eq!(active.body["items"][0]["id"], first.as_str());

    let page = admin.get(&format!("{path}?limit=2")).await;
    assert_eq!(page.body["items"].as_array().unwrap().len(), 2);
    let cursor = page.body["next_cursor"].as_str().unwrap();
    let rest = admin.get(&format!("{path}?limit=2&cursor={cursor}")).await;
    assert_eq!(rest.body["items"][0]["name"], "Sprint 3");
    assert!(rest.body["next_cursor"].is_null());
    admin
        .get(&format!("{path}?limit=0"))
        .await
        .assert_status(422);
    admin
        .get(&format!("{path}?status=someday"))
        .await
        .assert_status(400);
}
