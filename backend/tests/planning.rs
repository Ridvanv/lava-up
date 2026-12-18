//! The workspace planning list: creating it, planning tasks per month, the
//! roll-ups of estimates and logged time, and members' capacity.

mod common;

use common::{
    TestApp,
    groups::join_workspace,
    sprints::create as create_sprint,
    tasks::{Board, create as create_task, create_with, task},
    workspaces::{TEAM, create_team},
};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

fn planning(workspace_id: &str) -> String {
    format!("/api/v1/workspaces/{workspace_id}/planning")
}

fn hierarchy(workspace_id: &str) -> String {
    format!("/api/v1/workspaces/{workspace_id}/hierarchy")
}

#[sqlx::test]
async fn one_team_space_holds_the_planning_and_everyone_joins_it(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (dev_id, dev) = app.logged_in("dev@example.com", Role::Developer).await;
    let board = Board::new(&admin).await;

    dev.get(TEAM).await.assert_status(404);
    dev.post(TEAM, json!({})).await.assert_status(403);
    let (team, group_id) = create_team(&admin).await;
    admin.post(TEAM, json!({})).await.assert_status(409);

    // Every user is in the team space and its planning list, without being added by hand.
    let seen = dev.get(TEAM).await;
    seen.assert_status(200);
    assert_eq!(seen.body["name"], "Lava Team");
    let overview = dev.get(&planning(&team)).await;
    overview.assert_status(200);
    assert_eq!(overview.body["group_id"], group_id.as_str());
    let members = overview.body["members"].as_array().unwrap();
    assert!(
        members
            .iter()
            .any(|member| member["user_id"] == dev_id.to_string())
    );
    assert!(
        members
            .iter()
            .all(|member| member["weekly_capacity_minutes"] == 2400)
    );

    // Users who arrive later join it too.
    let (late_id, _) = app.logged_in("late@example.com", Role::Developer).await;
    let later = admin.get(&planning(&team)).await;
    let members = later.body["members"].as_array().unwrap();
    assert!(
        members
            .iter()
            .any(|member| member["user_id"] == late_id.to_string())
    );

    // The planning list is kept out of the tree; other spaces have no planning.
    let tree = dev.get(&hierarchy(&team)).await;
    assert_eq!(tree.body["is_team"], true);
    assert_eq!(tree.body["planning_group_id"], group_id.as_str());
    assert_eq!(tree.body["root_groups"], json!([]));
    let other = admin.get(&hierarchy(&board.workspace)).await;
    assert_eq!(other.body["is_team"], false);
    assert_eq!(other.body["planning_group_id"], serde_json::Value::Null);
    admin
        .get(&planning(&board.workspace))
        .await
        .assert_status(404);
}

#[sqlx::test]
async fn tasks_are_planned_per_month_with_rolled_up_estimates_and_time(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (team, group_id) = create_team(&admin).await;

    let sprint = create_task(&admin, &group_id, "Nederwoon Sprint 5").await;
    let child = create_with(
        &admin,
        &group_id,
        json!({ "title": "Review", "parent_task_id": sprint }),
    )
    .await;
    let child_id = child["id"].as_str().unwrap();
    let month = format!("{}/planned-month", task(&sprint));
    let set = admin
        .put(&month, json!({ "planned_month": "2026-11-19" }))
        .await;
    set.assert_status(200);
    assert_eq!(set.body["planned_month"], "2026-11-01");
    admin
        .put(&month, json!({ "planned_month": "november" }))
        .await
        .assert_status(422);
    admin
        .put(
            &format!("{}/time-estimate", task(&sprint)),
            json!({ "minutes": 600 }),
        )
        .await
        .assert_status(200);
    admin
        .put(
            &format!("{}/time-estimate", task(child_id)),
            json!({ "minutes": 90 }),
        )
        .await
        .assert_status(200);
    admin
        .post(
            &format!("{}/time-entries", task(child_id)),
            json!({ "started_at": "2026-11-02T09:00:00Z", "duration_seconds": 3600 }),
        )
        .await
        .assert_status(201);
    create_task(&admin, &group_id, "Unplanned").await;

    let overview = admin.get(&planning(&team)).await;
    overview.assert_status(200);
    let items = overview.body["items"].as_array().unwrap();
    // Top-level tasks only: planned months first, then unplanned.
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["task"]["title"], "Nederwoon Sprint 5");
    assert_eq!(items[0]["planned_month"], "2026-11-01");
    assert_eq!(items[0]["estimate_minutes"], 690);
    assert_eq!(items[0]["tracked_seconds"], 3600);
    assert_eq!(items[1]["planned_month"], serde_json::Value::Null);

    admin
        .put(&month, json!({ "planned_month": null }))
        .await
        .assert_status(200);
}

#[sqlx::test]
async fn managers_set_members_weekly_capacity(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (dev_id, dev) = app.logged_in("dev@example.com", Role::Developer).await;
    let (outsider_id, _) = app.logged_in("out@example.com", Role::Developer).await;
    let (team, _) = create_team(&admin).await;
    let board = Board::new(&admin).await;
    join_workspace(&admin, &board.workspace, dev_id).await;
    let capacity =
        |space: &str, user: &str| format!("/api/v1/workspaces/{space}/members/{user}/capacity");
    let dev_capacity = capacity(&team, &dev_id.to_string());

    let set = admin
        .put(&dev_capacity, json!({ "weekly_capacity_minutes": 960 }))
        .await;
    set.assert_status(200);
    assert_eq!(set.body["weekly_capacity_minutes"], 960);
    admin
        .put(&dev_capacity, json!({ "weekly_capacity_minutes": 20000 }))
        .await
        .assert_status(422);
    // Not a member of that space.
    admin
        .put(
            &capacity(&board.workspace, &outsider_id.to_string()),
            json!({ "weekly_capacity_minutes": 60 }),
        )
        .await
        .assert_status(404);
    dev.put(&dev_capacity, json!({ "weekly_capacity_minutes": 60 }))
        .await
        .assert_status(403);

    let overview = dev.get(&planning(&team)).await;
    let members = overview.body["members"].as_array().unwrap();
    let me = members
        .iter()
        .find(|member| member["user_id"] == dev_id.to_string())
        .unwrap();
    assert_eq!(me["weekly_capacity_minutes"], 960);
}

#[sqlx::test]
async fn sprints_show_in_the_planning_and_prep_work_is_planned_into_a_project(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    board.join(&admin, admin_id).await;
    // A sprint from before the team existed is adopted when the team is set up.
    let earlier = create_sprint(&admin, &board.group, "Web Sprint 1", admin_id).await;
    let (team, group_id) = create_team(&admin).await;
    let later = create_sprint(&admin, &board.group, "Web Sprint 2", admin_id).await;

    let overview = admin.get(&planning(&team)).await;
    overview.assert_status(200);
    let items = overview.body["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    for (item, sprint) in items.iter().zip([&earlier, &later]) {
        assert_eq!(item["sprint"]["id"], sprint.as_str());
        assert_eq!(item["sprint"]["status"], "planned");
        assert_eq!(item["sprint"]["group_name"], "Web");
        assert_eq!(item["planned_month"], "2026-11-01");
    }
    assert_eq!(items[0]["task"]["title"], "Web Sprint 1");

    // Prep work: a planning task without a sprint, then "Plan" puts it in the project.
    let prep = create_with(
        &admin,
        &group_id,
        json!({ "title": "Web Sprint 3", "description": "Checkout redesign" }),
    )
    .await;
    let prep_id = prep["id"].as_str().unwrap();
    let plan = format!("/api/v1/planning/tasks/{prep_id}/sprint");
    let body = json!({
        "group_id": board.group,
        "start_date": "2026-12-07",
        "end_date": "2026-12-18",
        "lead_id": admin_id,
    });
    let planned = admin.post(&plan, body.clone()).await;
    planned.assert_status(201);
    assert_eq!(planned.body["name"], "Web Sprint 3");
    assert_eq!(planned.body["goal"], "Checkout redesign");
    assert_eq!(planned.body["status"], "planned");
    admin.post(&plan, body).await.assert_status(409);

    let overview = admin.get(&planning(&team)).await;
    let items = overview.body["items"].as_array().unwrap();
    // Linked, moved to the sprint's month, and not adopted a second time.
    assert_eq!(items.len(), 3);
    let item = items
        .iter()
        .find(|item| item["task"]["id"] == prep_id)
        .unwrap();
    assert_eq!(item["sprint"]["id"], planned.body["id"]);
    assert_eq!(item["planned_month"], "2026-12-01");

    // Only tasks of the planning list can be planned.
    let other = create_task(&admin, &board.group, "Not planning").await;
    admin
        .post(
            &format!("/api/v1/planning/tasks/{other}/sprint"),
            json!({
                "group_id": board.group,
                "start_date": "2026-12-07",
                "end_date": "2026-12-18",
                "lead_id": admin_id,
            }),
        )
        .await
        .assert_status(404);
}

#[sqlx::test]
async fn the_planning_is_searched_by_title_key_sprint_and_project(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let board = Board::new(&admin).await;
    board.join(&admin, admin_id).await;
    let (team, group_id) = create_team(&admin).await;
    create_sprint(&admin, &board.group, "Checkout Sprint", admin_id).await;
    let nederwoon = create_task(&admin, &group_id, "Nederwoon onboarding").await;
    create_task(&admin, &group_id, "Hiring").await;

    let titles = |q: &str| {
        let admin = &admin;
        let url = format!("{}?q={q}", planning(&team));
        async move {
            let found = admin.get(&url).await;
            found.assert_status(200);
            // Members are never narrowed by the search.
            assert!(!found.body["members"].as_array().unwrap().is_empty());
            found.body["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|item| item["task"]["title"].as_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        }
    };

    assert_eq!(titles("NEDERWOON").await, ["Nederwoon onboarding"]);
    // The sprint's project ("Web") and the sprint name find its planning task.
    assert_eq!(titles("web").await, ["Checkout Sprint"]);
    assert_eq!(titles("checkout").await, ["Checkout Sprint"]);
    // The task key.
    let key = admin.get(&task(&nederwoon)).await.body["key"]
        .as_str()
        .unwrap()
        .to_lowercase();
    assert_eq!(titles(&key).await, ["Nederwoon onboarding"]);
    assert!(titles("nothing-like-this").await.is_empty());
    // Blank search is no search.
    assert_eq!(titles("%20").await.len(), 3);
    admin
        .get(&format!("{}?q={}", planning(&team), "x".repeat(201)))
        .await
        .assert_status(422);
}
