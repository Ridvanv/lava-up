//! Configuration references are validated when a rule is saved.

mod common;

use common::{TestApp, automations as api, sprints, tasks::Board};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn a_completed_sprint_cannot_be_an_action_target(db: PgPool) {
    let app = TestApp::new(db);
    let (user_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    board.join(&admin, user_id).await;
    let sprint = sprints::create_active(&admin, &board.group, "Done sprint", user_id).await;
    admin
        .post(&sprints::complete(&sprint), json!({}))
        .await
        .assert_status(200);

    let rejected = admin
        .post(
            &api::group_rules(&board.group),
            json!({
                "name": "Move to finished sprint",
                "trigger": { "kind": "task_created" },
                "actions": [{ "kind": "move_to_sprint", "sprint_id": sprint }]
            }),
        )
        .await;
    rejected.assert_status(422);
    assert!(rejected.body["error"]["fields"]["actions"].is_string());
}
