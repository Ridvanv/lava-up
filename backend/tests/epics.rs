//! Creating, editing, archiving and listing epics.

mod common;

use common::{
    TestApp,
    epics::{create, epic, epics_of},
    tasks::Board,
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn product_owners_create_and_edit_epics(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (owner_id, owner) = app.logged_in("po@example.com", Role::ProductOwner).await;
    let board = Board::new(&admin).await;
    board.join(&admin, owner_id).await;

    let body = json!({
        "name": " Accounts ", "description": "Login and signup", "color": "#10B981",
        "start_date": "2026-12-01", "target_date": "2027-02-26",
    });
    let created = owner.post(&epics_of(&board.group), body).await;
    created.assert_status(201);
    assert_eq!(created.body["name"], "Accounts");
    assert_eq!(created.body["color"], "#10b981");
    assert_eq!(created.body["target_date"], "2027-02-26");
    let empty =
        json!({ "not_started": 0, "active": 0, "completed": 0, "cancelled": 0, "percent": null });
    let expected = json!({ "tasks": empty, "points": empty });
    assert_eq!(created.body["progress"], expected);
    let id = created.body["id"].as_str().unwrap();

    let plain = owner
        .post(&epics_of(&board.group), json!({ "name": "Billing" }))
        .await;
    assert_eq!(plain.body["color"], "#6366f1");
    assert!(plain.body["start_date"].is_null());
    owner
        .post(&epics_of(&board.group), json!({ "name": "ACCOUNTS" }))
        .await
        .assert_status(409);

    let edited = owner
        .patch(
            &epic(id),
            json!({ "description": null, "start_date": null, "name": "Identity" }),
        )
        .await;
    edited.assert_status(200);
    assert!(edited.body["description"].is_null() && edited.body["start_date"].is_null());
    let reversed = owner
        .patch(&epic(id), json!({ "start_date": "2027-03-01" }))
        .await;
    reversed.assert_status(422);
    assert!(reversed.body["error"]["fields"]["start_date"].is_string());
    let unchanged = owner.patch(&epic(id), json!({ "name": "Identity" })).await;
    assert_eq!(unchanged.body["updated_at"], edited.body["updated_at"]);
}

#[sqlx::test]
async fn invalid_epics_get_field_errors(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let response = admin
        .post(
            &epics_of(&board.group),
            json!({ "name": "", "color": "blue", "start_date": "2027-01-02", "target_date": "2027-01-01" }),
        )
        .await;
    response.assert_status(422);
    let fields = &response.body["error"]["fields"];
    assert!(
        fields["name"].is_string()
            && fields["color"].is_string()
            && fields["target_date"].is_string(),
        "{fields}"
    );
}

#[sqlx::test]
async fn archived_epics_are_read_only_and_listed_separately(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let first = create(&admin, &board.group, "Accounts").await;
    create(&admin, &board.group, "Billing").await;
    create(&admin, &board.group, "Search").await;

    let archived = admin
        .post(&format!("{}/archive", epic(&first)), json!({}))
        .await;
    archived.assert_status(200);
    assert!(archived.body["archived_at"].is_string());
    admin
        .patch(&epic(&first), json!({ "name": "Renamed" }))
        .await
        .assert_status(409);

    let path = epics_of(&board.group);
    let active = admin.get(&format!("{path}?limit=1")).await;
    assert_eq!(active.body["items"][0]["name"], "Billing");
    let cursor = active.body["next_cursor"].as_str().unwrap();
    let rest = admin.get(&format!("{path}?limit=1&cursor={cursor}")).await;
    assert_eq!(rest.body["items"][0]["name"], "Search");
    let archived_list = admin.get(&format!("{path}?archived=true")).await;
    assert_eq!(archived_list.body["items"][0]["name"], "Accounts");

    // A new epic may take the archived one's name; restoring then conflicts.
    create(&admin, &board.group, "Accounts").await;
    admin
        .post(&format!("{}/restore", epic(&first)), json!({}))
        .await
        .assert_status(409);
}

#[sqlx::test]
async fn only_backlog_managers_change_epics_and_only_members_see_them(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (_, stranger) = app.logged_in("pm@example.com", Role::ProjectManager).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let id = create(&admin, &board.group, "Accounts").await;

    developer
        .get(&epics_of(&board.group))
        .await
        .assert_status(200);
    developer.get(&epic(&id)).await.assert_status(200);
    developer
        .post(&epics_of(&board.group), json!({ "name": "Mine" }))
        .await
        .assert_status(403);
    developer
        .patch(&epic(&id), json!({ "name": "Mine" }))
        .await
        .assert_status(403);
    stranger.get(&epic(&id)).await.assert_status(404);
    stranger
        .get(&epics_of(&board.group))
        .await
        .assert_status(404);
}
