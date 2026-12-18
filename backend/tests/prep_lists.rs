//! Prep lists: reusable sprint prep checklists, each the default of some projects.

mod common;

use common::{TestApp, groups::create, workspaces};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

const PREP_LISTS: &str = "/api/v1/prep-lists";

fn names(body: &serde_json::Value) -> Vec<String> {
    body.as_array()
        .into_iter()
        .flatten()
        .map(|list| list["name"].as_str().unwrap_or_default().to_owned())
        .collect()
}

#[sqlx::test]
async fn prep_lists_are_managed_and_picked_per_project(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (_, dev) = app.logged_in("dev@example.com", Role::Developer).await;
    let space = workspaces::create(&admin, "Clients").await;
    let web = create(&admin, &space, "Web").await;
    let app_project = create(&admin, &space, "App").await;

    // The migration's starting list is there for everyone.
    let seen = dev.get(PREP_LISTS).await;
    seen.assert_status(200);
    assert_eq!(names(&seen.body), vec!["Standard sprint"]);

    let created = admin
        .post(
            PREP_LISTS,
            json!({
                "name": " Client sprint ",
                "steps": [" Scope agreed ", "", "Kick-off planned"],
                "project_ids": [web]
            }),
        )
        .await;
    created.assert_status(201);
    assert_eq!(created.body["name"], "Client sprint");
    assert_eq!(
        created.body["steps"],
        json!(["Scope agreed", "Kick-off planned"])
    );
    assert_eq!(created.body["project_ids"], json!([web]));
    let client = created.body["id"].as_str().unwrap_or_default().to_owned();

    admin
        .post(PREP_LISTS, json!({ "name": "client SPRINT" }))
        .await
        .assert_status(409);
    admin
        .post(
            PREP_LISTS,
            json!({ "name": "Ghost", "project_ids": [client] }),
        )
        .await
        .assert_status(404);
    dev.post(PREP_LISTS, json!({ "name": "Mine" }))
        .await
        .assert_status(403);

    // A project has one default: giving "Web" to another list takes it off this one.
    let internal = admin
        .post(
            PREP_LISTS,
            json!({ "name": "Internal", "project_ids": [web, app_project] }),
        )
        .await;
    internal.assert_status(201);
    let lists = admin.get(PREP_LISTS).await;
    let client_list = lists
        .body
        .as_array()
        .into_iter()
        .flatten()
        .find(|list| list["name"] == "Client sprint")
        .cloned()
        .unwrap_or_default();
    assert_eq!(client_list["project_ids"], json!([]));

    let updated = admin
        .patch(
            &format!("{PREP_LISTS}/{client}"),
            json!({ "steps": ["Only step"], "project_ids": [web] }),
        )
        .await;
    updated.assert_status(200);
    assert_eq!(updated.body["steps"], json!(["Only step"]));
    assert_eq!(updated.body["project_ids"], json!([web]));

    admin
        .delete(&format!("{PREP_LISTS}/{client}"))
        .await
        .assert_status(204);
    admin
        .delete(&format!("{PREP_LISTS}/{client}"))
        .await
        .assert_status(404);
    assert_eq!(
        names(&admin.get(PREP_LISTS).await.body),
        vec!["Internal", "Standard sprint"]
    );
}
