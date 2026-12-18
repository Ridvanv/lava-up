//! Custom field values follow the task's edit rule, archived fields, and
//! cascades from options and group membership; every change is recorded.

mod common;

use common::{
    TestApp,
    fields::{create, field, id, option_id, value_in, value_of},
    tasks::{Board, assignee, create as create_task, task},
};
use lava_up::users::model::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

#[sqlx::test]
async fn values_follow_permissions_archiving_and_cascades(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (developer_id, developer) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, developer_id).await;
    let task_id = create_task(&admin, &board.group, "Shared").await;
    let points = id(&create(&admin, &board.group, "Points", "number", &[]).await);
    let area = create(&admin, &board.group, "Area", "dropdown", &["Backend"]).await;
    let owner = id(&create(&admin, &board.group, "Owner", "user", &[]).await);

    // Only people who may edit the task set values.
    let set_points = json!({ "value": 3 });
    developer
        .put(&value_of(&task_id, &points), set_points.clone())
        .await
        .assert_status(403);
    admin
        .put(&assignee(&task_id, developer_id), json!({}))
        .await
        .assert_status(200);
    developer
        .put(&value_of(&task_id, &points), set_points)
        .await
        .assert_status(200);
    admin
        .put(
            &value_of(&task_id, &owner),
            json!({ "value": developer_id.to_string() }),
        )
        .await
        .assert_status(200);
    admin
        .put(
            &value_of(&task_id, &id(&area)),
            json!({ "value": option_id(&area, "Backend") }),
        )
        .await
        .assert_status(200);

    // Archived fields are hidden and cannot be set; restoring brings the value back.
    admin
        .post(&format!("{}/archive", field(&points)), json!({}))
        .await
        .assert_status(200);
    assert_eq!(
        value_in(&admin.get(&task(&task_id)).await.body, &points),
        Value::Null
    );
    admin
        .put(&value_of(&task_id, &points), json!({ "value": 4 }))
        .await
        .assert_status(409);
    admin
        .post(&format!("{}/restore", field(&points)), json!({}))
        .await
        .assert_status(200);
    assert_eq!(
        value_in(&admin.get(&task(&task_id)).await.body, &points),
        json!(3.0)
    );

    // Deleting an option, or leaving the group, removes the values using them.
    admin
        .delete(&format!(
            "/api/v1/field-options/{}",
            option_id(&area, "Backend")
        ))
        .await
        .assert_status(200);
    admin
        .delete(&format!(
            "/api/v1/groups/{}/members/{developer_id}",
            board.group
        ))
        .await
        .assert_status(204);
    let after = admin.get(&task(&task_id)).await;
    assert_eq!(value_in(&after.body, &id(&area)), Value::Null);
    assert_eq!(value_in(&after.body, &owner), Value::Null);

    // Clearing works once; every change is recorded.
    admin
        .delete(&value_of(&task_id, &points))
        .await
        .assert_status(200);
    let changes: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM tasks.task_activity WHERE task_id = $1 AND kind = 'field_changed'",
    )
    .bind(uuid::Uuid::parse_str(&task_id).unwrap())
    .fetch_one(&app.db)
    .await
    .unwrap();
    assert_eq!(changes, 4);
}
