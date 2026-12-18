//! Docs: who sees them, who may change them, and archiving.

mod common;

use common::{
    TestApp,
    docs::{create_doc, doc, id, workspace_docs},
    groups, sprints,
    tasks::Board,
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn group_docs_are_seen_by_the_group_and_workspace_docs_by_the_workspace(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (colleague_id, colleague) = app.logged_in("ana@example.com", Role::Developer).await;
    let (_, outsider) = app.logged_in("outsider@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    board.join(&admin, colleague_id).await;

    let runbook = create_doc(&developer, &board.workspace, "Runbook", Some(&board.group)).await;
    let runbook_id = id(&runbook);
    colleague.get(&doc(&runbook_id)).await.assert_status(200);
    admin.get(&doc(&runbook_id)).await.assert_status(200);
    outsider.get(&doc(&runbook_id)).await.assert_status(404);

    let handbook = create_doc(&admin, &board.workspace, "Handbook", None).await;
    colleague.get(&doc(&id(&handbook))).await.assert_status(200);

    let listed = colleague.get(&workspace_docs(&board.workspace)).await;
    assert_eq!(listed.body["items"].as_array().unwrap().len(), 2);
    let of_group = developer
        .get(&format!(
            "{}?group_id={}",
            workspace_docs(&board.workspace),
            board.group
        ))
        .await;
    assert_eq!(of_group.body["items"].as_array().unwrap().len(), 1);
    outsider
        .get(&workspace_docs(&board.workspace))
        .await
        .assert_status(404);
}

#[sqlx::test]
async fn archived_docs_are_read_only_until_restored(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let (colleague_id, colleague) = app.logged_in("ana@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    board.join(&admin, colleague_id).await;
    let doc_id = id(&create_doc(&developer, &board.workspace, "Runbook", Some(&board.group)).await);

    // Only the creator and holders of groups.manage archive a doc.
    colleague
        .post(&format!("{}/archive", doc(&doc_id)), json!({}))
        .await
        .assert_status(403);
    let archived = developer
        .post(&format!("{}/archive", doc(&doc_id)), json!({}))
        .await;
    archived.assert_status(200);
    assert_eq!(archived.body["archived"], true);
    developer
        .patch(&doc(&doc_id), json!({ "name": "Renamed" }))
        .await
        .assert_status(409);
    developer.get(&doc(&doc_id)).await.assert_status(200);

    // An admin (groups.manage) may restore a doc someone else created.
    admin
        .post(&format!("{}/restore", doc(&doc_id)), json!({}))
        .await
        .assert_status(200);
    developer
        .patch(&doc(&doc_id), json!({ "name": "Renamed" }))
        .await
        .assert_status(200);
}

#[sqlx::test]
async fn archiving_a_group_makes_its_docs_read_only(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let doc_id = id(&create_doc(&developer, &board.workspace, "Runbook", Some(&board.group)).await);

    admin
        .post(
            &format!("{}/archive", groups::group(&board.group)),
            json!({}),
        )
        .await
        .assert_status(200);
    // Members of an archived group cannot see its docs; admins see them, read-only.
    developer.get(&doc(&doc_id)).await.assert_status(404);
    admin
        .patch(&doc(&doc_id), json!({ "name": "Renamed" }))
        .await
        .assert_status(409);
    admin
        .post(
            &format!("{}/pages", doc(&doc_id)),
            json!({ "title": "Late" }),
        )
        .await
        .assert_status(409);
}

#[sqlx::test]
async fn a_doc_can_belong_to_a_sprint_of_its_list(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    board.join(&admin, admin_id).await;
    let sprint = sprints::create(&admin, &board.group, "Sprint 1", admin_id).await;
    let other = Board::new(&admin).await;

    let retro = admin
        .post(
            &workspace_docs(&board.workspace),
            json!({ "name": "Retro", "group_id": board.group, "sprint_id": sprint }),
        )
        .await;
    retro.assert_status(201);
    assert_eq!(retro.body["sprint_id"], sprint.as_str());
    create_doc(&admin, &board.workspace, "List notes", Some(&board.group)).await;

    // Only the sprint's docs when filtered by it.
    let listed = admin
        .get(&format!(
            "{}?sprint_id={sprint}",
            workspace_docs(&board.workspace)
        ))
        .await;
    listed.assert_status(200);
    let names: Vec<&str> = listed.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|doc| doc["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Retro"]);

    // A sprint needs its own list: none, or another list, is refused.
    for group in [None, Some(other.group.as_str())] {
        admin
            .post(
                &workspace_docs(&board.workspace),
                json!({ "name": "Stray", "group_id": group, "sprint_id": sprint }),
            )
            .await
            .assert_status(422);
    }
}

#[sqlx::test]
async fn a_space_doc_can_belong_to_one_of_its_folders(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let folder = admin
        .post(
            &format!("/api/v1/workspaces/{}/folders", board.workspace),
            json!({ "name": "Go to market" }),
        )
        .await;
    folder.assert_status(201);
    let folder_id = folder.body["id"].as_str().unwrap().to_owned();

    let plan = admin
        .post(
            &workspace_docs(&board.workspace),
            json!({ "name": "Launch plan", "folder_id": folder_id }),
        )
        .await;
    plan.assert_status(201);
    assert_eq!(plan.body["folder_id"], folder_id.as_str());
    create_doc(&admin, &board.workspace, "Space notes", None).await;

    let listed = admin
        .get(&format!(
            "{}?folder_id={folder_id}",
            workspace_docs(&board.workspace)
        ))
        .await;
    listed.assert_status(200);
    let names: Vec<&str> = listed.body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|doc| doc["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Launch plan"]);

    // In a list or in a folder, never both; an unknown folder is not found.
    admin
        .post(
            &workspace_docs(&board.workspace),
            json!({ "name": "Both", "folder_id": folder_id, "group_id": board.group }),
        )
        .await
        .assert_status(422);
    admin
        .post(
            &workspace_docs(&board.workspace),
            json!({ "name": "Nowhere", "folder_id": "00000000-0000-7000-8000-000000000000" }),
        )
        .await
        .assert_status(404);
}
