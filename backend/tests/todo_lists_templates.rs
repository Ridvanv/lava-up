mod common;

use common::{TestApp, workspaces};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn todo_list_crud_and_items(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let ws = workspaces::create(&admin, "Engineering").await;

    let created = admin
        .post(
            &format!("/api/v1/workspaces/{ws}/todo-lists"),
            json!({"name":"Launch","description":"prep"}),
        )
        .await;
    created.assert_status(201);
    let list_id = created.body["id"].as_str().unwrap().to_string();

    let listed = admin
        .get(&format!("/api/v1/workspaces/{ws}/todo-lists"))
        .await;
    listed.assert_status(200);
    assert_eq!(listed.body.as_array().unwrap().len(), 1);

    let item = admin
        .post(
            &format!("/api/v1/todo-lists/{list_id}/items"),
            json!({"text":"Write docs"}),
        )
        .await;
    item.assert_status(201);
    let item_id = item.body["id"].as_str().unwrap().to_string();
    assert_eq!(item.body["done"], false);

    let updated = admin
        .patch(
            &format!("/api/v1/todo-items/{item_id}"),
            json!({"done":true}),
        )
        .await;
    updated.assert_status(200);
    assert_eq!(updated.body["done"], true);

    let items = admin
        .get(&format!("/api/v1/todo-lists/{list_id}/items"))
        .await;
    items.assert_status(200);
    assert_eq!(items.body.as_array().unwrap().len(), 1);

    let del = admin.delete(&format!("/api/v1/todo-items/{item_id}")).await;
    del.assert_status(204);

    let archived = admin
        .post(&format!("/api/v1/todo-lists/{list_id}/archive"), json!({}))
        .await;
    archived.assert_status(200);
    let blocked = admin
        .post(
            &format!("/api/v1/todo-lists/{list_id}/items"),
            json!({"text":"nope"}),
        )
        .await;
    blocked.assert_status(409);
}

#[sqlx::test]
async fn template_create_and_instantiate_todo_list(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let ws = workspaces::create(&admin, "Engineering").await;

    let tpl = admin
        .post(
            &format!("/api/v1/workspaces/{ws}/templates"),
            json!({
                "kind":"todo_list",
                "name":"Launch checklist",
                "payload":{"items":[{"text":"Plan"},{"text":"Ship"}]}
            }),
        )
        .await;
    tpl.assert_status(201);
    let tpl_id = tpl.body["id"].as_str().unwrap().to_string();

    let listed = admin
        .get(&format!("/api/v1/workspaces/{ws}/templates?kind=todo_list"))
        .await;
    listed.assert_status(200);
    assert_eq!(listed.body.as_array().unwrap().len(), 1);

    let inst = admin
        .post(
            &format!("/api/v1/templates/{tpl_id}/instantiate"),
            json!({"title":"Release"}),
        )
        .await;
    inst.assert_status(201);
    assert_eq!(inst.body["kind"], "todo_list");
    let new_list_id = inst.body["todo_list_id"].as_str().unwrap();

    let items = admin
        .get(&format!("/api/v1/todo-lists/{new_list_id}/items"))
        .await;
    items.assert_status(200);
    assert_eq!(items.body.as_array().unwrap().len(), 2);
}

#[sqlx::test]
async fn template_other_kinds_not_instantiable_in_23g(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let ws = workspaces::create(&admin, "Engineering").await;
    let tpl = admin
        .post(
            &format!("/api/v1/workspaces/{ws}/templates"),
            json!({"kind":"task","name":"Task tpl","payload":{"title":"T"}}),
        )
        .await;
    tpl.assert_status(201);
    let tpl_id = tpl.body["id"].as_str().unwrap();
    let inst = admin
        .post(
            &format!("/api/v1/templates/{tpl_id}/instantiate"),
            json!({}),
        )
        .await;
    inst.assert_status(409);
}
