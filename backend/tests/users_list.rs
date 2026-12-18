//! Cursor-paginated user listing.

mod common;

use common::TestApp;
use lava_up::users::model::Role;
use sqlx::PgPool;

#[sqlx::test]
async fn pages_follow_the_cursor_without_gaps_or_repeats(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let mut created = vec![admin_id];
    for number in 0..4 {
        let email = format!("user{number}@example.com");
        created.push(app.create_user(&email, Role::Developer).await);
    }

    let mut seen = Vec::new();
    let mut path = "/api/v1/users?limit=2".to_owned();
    loop {
        let page = admin.get(&path).await;
        page.assert_status(200);
        let items = page.body["items"].as_array().unwrap();
        assert!(items.len() <= 2);
        seen.extend(
            items
                .iter()
                .map(|item| item["id"].as_str().unwrap().to_owned()),
        );
        match page.body["next_cursor"].as_str() {
            Some(cursor) => path = format!("/api/v1/users?limit=2&cursor={cursor}"),
            None => break,
        }
    }

    let expected: Vec<String> = created.iter().map(ToString::to_string).collect();
    assert_eq!(seen, expected, "creation order, each user exactly once");
}

#[sqlx::test]
async fn filters_narrow_the_list(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    app.create_user("dev@example.com", Role::Developer).await;
    app.create_user("po@example.com", Role::ProductOwner).await;

    let developers = admin.get("/api/v1/users?role=developer").await;
    developers.assert_status(200);
    let items = developers.body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["email"], "dev@example.com");
    assert!(developers.body["next_cursor"].is_null());

    let invited = admin.get("/api/v1/users?status=invited").await;
    assert_eq!(invited.body["items"].as_array().unwrap().len(), 0);
}

#[sqlx::test]
async fn invalid_paging_parameters_are_rejected(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;

    let too_big = admin.get("/api/v1/users?limit=1000").await;
    too_big.assert_status(422);
    assert!(too_big.body["error"]["fields"]["limit"].is_string());

    let bad_cursor = admin.get("/api/v1/users?cursor=garbage").await;
    bad_cursor.assert_status(422);
    assert!(bad_cursor.body["error"]["fields"]["cursor"].is_string());

    admin
        .get("/api/v1/users?offset=10")
        .await
        .assert_status(400);
}
