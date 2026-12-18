//! Hashed public links resolve exactly one live resource without a session.

mod common;

use common::{TestApp, docs, groups, sharing, sprints, tasks, workspaces, workspaces::WORKSPACES};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test]
async fn a_link_works_at_every_resource_level(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let anonymous = app.client();
    let workspace = workspaces::create(&admin, "Engineering").await;
    let group = groups::create(&admin, &workspace, "Backend").await;
    let task = tasks::create(&admin, &group, "Ship sharing").await;
    let doc = docs::create_doc(&admin, &workspace, "Notes", None).await;
    let doc_id = docs::id(&doc);
    let page = docs::create_page(&admin, &doc_id, "Intro", "Hello").await;
    let page_id = docs::id(&page);

    let targets = [
        ("workspace", workspace.as_str(), "Engineering"),
        ("group", group.as_str(), "Backend"),
        ("task", task.as_str(), "Ship sharing"),
        ("doc", doc_id.as_str(), "Notes"),
        ("doc_page", page_id.as_str(), "Intro"),
    ];
    for (kind, id, title) in targets {
        let link = sharing::create_link(&admin, kind, id).await;
        assert_eq!(link["resource_type"], kind);
        assert_eq!(link["scope"], "view");
        assert!(
            link["token"]
                .as_str()
                .is_some_and(|token| token.len() == 43)
        );

        let viewed =
            sharing::view_public(&anonymous, link["token"].as_str().unwrap(), kind, id).await;
        viewed.assert_status(200);
        assert_eq!(viewed.body["resource_type"], kind);
        assert_eq!(viewed.body["resource_id"], id);
        assert_eq!(viewed.body["scope"], "view");
        assert_eq!(viewed.body["title"], title);
        assert!(!viewed.body["resource"].is_null());
    }
}

#[sqlx::test]
async fn a_link_reaches_only_its_resource_and_scope(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let anonymous = app.client();
    let workspace = workspaces::create(&admin, "Engineering").await;
    let group = groups::create(&admin, &workspace, "Backend").await;
    let link = sharing::create_link(&admin, "workspace", &workspace).await;
    let token = link["token"].as_str().unwrap();

    sharing::view_public(&anonymous, token, "group", &workspace)
        .await
        .assert_status(400);
    sharing::view_public(&anonymous, token, "workspace", &group)
        .await
        .assert_status(400);
    sharing::view_public(&anonymous, "not-a-token", "workspace", &workspace)
        .await
        .assert_status(400);
    anonymous
        .post(
            sharing::PUBLIC_VIEW,
            json!({
                "token": token,
                "resource_type": "workspace",
                "resource_id": workspace,
                "scope": "edit",
            }),
        )
        .await
        .assert_status(200);
}

#[sqlx::test]
async fn revoked_expired_and_archived_links_stop_working(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let anonymous = app.client();
    let workspace = workspaces::create(&admin, "Engineering").await;
    let group = groups::create(&admin, &workspace, "Backend").await;
    let workspace_id = Uuid::parse_str(&workspace).unwrap();

    let revoked = sharing::create_link(&admin, "group", &group).await;
    let token = revoked["token"].as_str().unwrap();
    sharing::view_public(&anonymous, token, "group", &group)
        .await
        .assert_status(200);
    admin
        .delete(&sharing::item(revoked["id"].as_str().unwrap()))
        .await
        .assert_status(204);
    sharing::view_public(&anonymous, token, "group", &group)
        .await
        .assert_status(400);

    let expiring =
        sharing::create_link_expiring(&admin, "workspace", &workspace, "2027-01-01T00:00:00Z")
            .await;
    sqlx::query!(
        "UPDATE sharing.shares SET created_at = now() - interval '2 days',
                            expires_at = now() - interval '1 day'
         WHERE id = $1",
        Uuid::parse_str(expiring["id"].as_str().unwrap()).unwrap(),
    )
    .execute(&app.db)
    .await
    .unwrap();
    sharing::view_public(
        &anonymous,
        expiring["token"].as_str().unwrap(),
        "workspace",
        &workspace,
    )
    .await
    .assert_status(400);

    let archived = sharing::create_link(&admin, "group", &group).await;
    sqlx::query!(
        "UPDATE workspaces.workspaces SET archived_at = now() WHERE id = $1",
        workspace_id
    )
    .execute(&app.db)
    .await
    .unwrap();
    sharing::view_public(
        &anonymous,
        archived["token"].as_str().unwrap(),
        "group",
        &group,
    )
    .await
    .assert_status(400);
}

#[sqlx::test]
async fn only_managers_with_visibility_create_links(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (_, developer) = app
        .logged_in("developer@example.com", Role::Developer)
        .await;
    let (_, owner) = app.logged_in("owner@example.com", Role::ProductOwner).await;
    let workspace = workspaces::create(&admin, "Engineering").await;

    admin
        .post(
            sharing::LINKS,
            json!({ "resource_type": "nope", "resource_id": workspace }),
        )
        .await
        .assert_status(400);
    developer
        .post(
            sharing::LINKS,
            json!({ "resource_type": "workspace", "resource_id": workspace }),
        )
        .await
        .assert_status(403);
    owner
        .post(
            sharing::LINKS,
            json!({ "resource_type": "workspace", "resource_id": workspace }),
        )
        .await
        .assert_status(404);
    admin.get(WORKSPACES).await.assert_status(200);
}

#[sqlx::test]
async fn a_shared_doc_carries_its_live_pages_in_tree_order(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let anonymous = app.client();
    let workspace = workspaces::create(&admin, "Engineering").await;
    let doc = docs::create_doc(&admin, &workspace, "Handbook", None).await;
    let doc_id = docs::id(&doc);
    let intro = docs::id(&docs::create_page(&admin, &doc_id, "Intro", "# Hello").await);
    let setup = docs::id(&docs::create_child(&admin, &doc_id, &intro, "Setup").await);
    let old = docs::id(&docs::create_page(&admin, &doc_id, "Old", "gone").await);
    docs::create_child(&admin, &doc_id, &old, "Under old").await;
    admin
        .post(&docs::page_action(&old, "archive"), json!({}))
        .await
        .assert_status(200);

    let link = sharing::create_link(&admin, "doc", &doc_id).await;
    let viewed =
        sharing::view_public(&anonymous, link["token"].as_str().unwrap(), "doc", &doc_id).await;
    viewed.assert_status(200);
    let resource = &viewed.body["resource"];
    assert_eq!(resource["doc"]["name"], "Handbook");
    let pages = resource["pages"].as_array().unwrap();
    // Parents first; the archived page and its subpage are left out.
    let ids: Vec<&str> = pages
        .iter()
        .map(|page| page["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, [intro.as_str(), setup.as_str()]);
    assert_eq!(pages[0]["body"], "# Hello");
    assert_eq!(pages[1]["parent_page_id"], intro.as_str());
}

#[sqlx::test]
async fn a_shared_page_carries_only_itself_and_its_subpages(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let anonymous = app.client();
    let workspace = workspaces::create(&admin, "Engineering").await;
    let doc_id = docs::id(&docs::create_doc(&admin, &workspace, "Handbook", None).await);
    let intro = docs::id(&docs::create_page(&admin, &doc_id, "Intro", "# Hello").await);
    let setup = docs::id(&docs::create_child(&admin, &doc_id, &intro, "Setup").await);
    let deeper = docs::id(&docs::create_child(&admin, &doc_id, &setup, "Deeper").await);
    docs::create_page(&admin, &doc_id, "Sibling", "not shared").await;

    let link = sharing::create_link(&admin, "doc_page", &setup).await;
    let viewed = sharing::view_public(
        &anonymous,
        link["token"].as_str().unwrap(),
        "doc_page",
        &setup,
    )
    .await;
    viewed.assert_status(200);
    assert_eq!(viewed.body["title"], "Setup");
    let resource = &viewed.body["resource"];
    assert_eq!(resource["doc"]["name"], "Handbook");
    let ids: Vec<&str> = resource["pages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|page| page["id"].as_str().unwrap())
        .collect();
    // The page first, then what is under it; never its parent or siblings.
    assert_eq!(ids, [setup.as_str(), deeper.as_str()]);
}

#[sqlx::test]
async fn a_sprint_link_shows_the_sprint_with_its_tasks_and_subtasks(db: PgPool) {
    let app = TestApp::new(db.clone());
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let anonymous = app.client();
    let board = tasks::Board::new(&admin).await;
    board.join(&admin, admin_id).await;
    let sprint = sprints::create(&admin, &board.group, "Sprint 1", admin_id).await;
    let planned = tasks::create(&admin, &board.group, "Planned work").await;
    tasks::create_with(
        &admin,
        &board.group,
        json!({ "title": "A step", "parent_task_id": planned }),
    )
    .await;
    tasks::create(&admin, &board.group, "Backlog work").await;
    sprints::put_in_sprint(&db, &planned, &sprint).await;

    let link = sharing::create_link(&admin, "sprint", &sprint).await;
    let viewed = sharing::view_public(
        &anonymous,
        link["token"].as_str().unwrap(),
        "sprint",
        &sprint,
    )
    .await;

    viewed.assert_status(200);
    assert_eq!(viewed.body["title"], "Sprint 1");
    let shared = &viewed.body["resource"];
    assert_eq!(shared["sprint"]["id"], sprint.as_str());
    assert_eq!(shared["group_name"], "Web");
    assert!(
        shared["statuses"]
            .as_array()
            .is_some_and(|all| !all.is_empty())
    );
    let mut titles: Vec<&str> = shared["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|task| task["title"].as_str())
        .collect();
    titles.sort_unstable();
    // The subtask follows its parent into the sprint; the backlog task stays out.
    assert_eq!(titles, ["A step", "Planned work"]);
    let step = shared["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|task| task["title"] == "A step")
        .unwrap();
    assert_eq!(step["parent_task_id"], planned.as_str());
}
