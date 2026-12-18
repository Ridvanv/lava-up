//! Custom field values on tasks: every kind, and validation by kind and
//! options.

mod common;

use common::{
    TestApp,
    fields::{create, id, option_id, value_in, value_of},
    tasks::{Board, create as create_task, task},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn every_kind_stores_a_typed_value(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, _) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let task_id = create_task(&admin, &board.group, "Typed").await;
    let area = create(
        &admin,
        &board.group,
        "Area",
        "dropdown",
        &["Backend", "Frontend"],
    )
    .await;
    let topics = create(
        &admin,
        &board.group,
        "Topics",
        "labels",
        &["Auth", "UI", "API"],
    )
    .await;
    let backend = option_id(&area, "Backend");
    let (auth, api) = (option_id(&topics, "Auth"), option_id(&topics, "API"));

    let cases = [
        ("text", json!("Line one\nline two")),
        ("number", json!(-2.5)),
        ("date", json!("2026-12-01")),
        ("checkbox", json!(true)),
        ("url", json!("https://example.com/spec")),
        ("email", json!("Ana@Example.com")),
        ("user", json!(developer_id.to_string())),
    ];
    for (kind, value) in cases {
        let created = create(&admin, &board.group, kind, kind, &[]).await;
        let set = admin
            .put(
                &value_of(&task_id, &id(&created)),
                json!({ "value": value }),
            )
            .await;
        set.assert_status(200);
        let expected = if kind == "email" {
            json!("ana@example.com")
        } else {
            value
        };
        assert_eq!(value_in(&set.body, &id(&created)), expected, "{kind}");
    }
    let chosen = admin
        .put(&value_of(&task_id, &id(&area)), json!({ "value": backend }))
        .await;
    assert_eq!(value_in(&chosen.body, &id(&area)), json!(backend));
    let labelled = admin
        .put(
            &value_of(&task_id, &id(&topics)),
            json!({ "value": [api, auth] }),
        )
        .await;
    // Labels come back in option order.
    assert_eq!(value_in(&labelled.body, &id(&topics)), json!([auth, api]));
    let listed = admin.get(&task(&task_id)).await;
    assert_eq!(listed.body["fields"].as_array().unwrap().len(), 9);
}

#[sqlx::test]
async fn values_are_validated_by_kind_and_options(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    let other = Board::new(&admin).await;
    let task_id = create_task(&admin, &board.group, "Checked").await;
    let points = id(&create(&admin, &board.group, "Points", "number", &[]).await);
    let area = create(&admin, &board.group, "Area", "dropdown", &["Backend"]).await;
    let owner = id(&create(&admin, &board.group, "Owner", "user", &[]).await);
    let foreign_field = create(&admin, &other.group, "Area", "dropdown", &["Elsewhere"]).await;

    for (field_id, value) in [
        (&points, json!("12")),
        (&points, json!(null)),
        (&id(&area), json!(option_id(&foreign_field, "Elsewhere"))),
        (&id(&area), json!("not an id")),
    ] {
        let refused = admin
            .put(&value_of(&task_id, field_id), json!({ "value": value }))
            .await;
        refused.assert_status(422);
        assert!(refused.body["error"]["fields"]["value"].is_string());
    }
    // Admins are not group members, so they cannot be a user value.
    let outsider = admin
        .put(
            &value_of(&task_id, &owner),
            json!({ "value": admin_id.to_string() }),
        )
        .await;
    outsider.assert_status(409);
    // A field of another group does not exist for this task.
    admin
        .put(
            &value_of(&task_id, &id(&foreign_field)),
            json!({ "value": "x" }),
        )
        .await
        .assert_status(404);
    admin
        .delete(&value_of(&task_id, &points))
        .await
        .assert_status(404);
}
