//! A sprint overview shows the completions recorded when sprints were closed.

use crate::common::{
    TestApp, reporting, sprints, statuses,
    tasks::{self, Board},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn sprint_overview_shows_recorded_completions(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (lead_id, _) = app.logged_in("lead@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;
    board.join(&admin, lead_id).await;
    let workflow = statuses::list(&admin, &board.group).await;
    let done = statuses::id_of(&workflow, "Done").to_owned();

    let first = sprints::create_active(&admin, &board.group, "Sprint 1", lead_id).await;
    let task = tasks::id(
        &tasks::create_with(
            &admin,
            &board.group,
            json!({ "title": "Done work", "status_id": done, "story_points": 5 }),
        )
        .await,
    );
    admin
        .post(
            &sprints::sprint_tasks(&first),
            json!({ "task_ids": [task] }),
        )
        .await
        .assert_status(204);
    admin
        .post(&sprints::complete(&first), json!({}))
        .await
        .assert_status(200);
    let second = sprints::create_active(&admin, &board.group, "Sprint 2", lead_id).await;

    let current = admin.get(&reporting::sprint_overview(&second)).await;
    current.assert_status(200);
    let history = current.body["sprint_history"].as_array().unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0]["id"], first);
    assert_eq!(history[0]["name"], "Sprint 1");
    assert_eq!(history[0]["completion"]["total_tasks"], 1);
    assert_eq!(history[0]["completion"]["completed_tasks"], 1);
    assert_eq!(history[0]["completion"]["completed_points"], 5);
    assert_eq!(history[0]["completion"]["moved_tasks"], 0);

    assert_eq!(
        admin
            .get(&reporting::group_overview(&board.group))
            .await
            .body["sprint_history"],
        json!([])
    );
}
