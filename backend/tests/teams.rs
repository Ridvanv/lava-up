//! Teams: company-wide groups of people that can be put on lists and stay linked.

mod common;

use common::{
    TestApp,
    groups::{create, group, group_member, join_workspace},
    workspaces,
};
use lava_up::users::model::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

const TEAMS: &str = "/api/v1/teams";

fn team_member(team: &str, user: impl std::fmt::Display) -> String {
    format!("{TEAMS}/{team}/members/{user}")
}

/// (email, direct, number of teams) of every member of the list, by email.
async fn list_members(client: &common::Client, list: &str) -> Vec<(String, bool, usize)> {
    let response = client.get(&format!("{}/members", group(list))).await;
    response.assert_status(200);
    let mut members: Vec<_> = response.body["items"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|member| {
            (
                member["email"].as_str().unwrap_or_default().to_owned(),
                member["direct"] == true,
                member["team_ids"].as_array().map_or(0, Vec::len),
            )
        })
        .collect();
    members.sort();
    members
}

fn member(email: &str, direct: bool, teams: usize) -> (String, bool, usize) {
    (email.to_owned(), direct, teams)
}

#[sqlx::test]
async fn teams_are_created_renamed_and_only_managers_change_them(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (dev_id, dev) = app.logged_in("dev@example.com", Role::Developer).await;

    let created = admin
        .post(
            TEAMS,
            json!({ "name": " Frontend ", "color": "#FF5733", "member_ids": [dev_id] }),
        )
        .await;
    created.assert_status(201);
    assert_eq!(created.body["name"], "Frontend");
    assert_eq!(created.body["color"], "#ff5733");
    assert_eq!(created.body["members"][0]["email"], "dev@example.com");
    let id = created.body["id"].as_str().unwrap().to_owned();

    admin
        .post(TEAMS, json!({ "name": "frontend" }))
        .await
        .assert_status(409);
    admin
        .post(TEAMS, json!({ "name": "Bad", "color": "red" }))
        .await
        .assert_status(422);
    dev.post(TEAMS, json!({ "name": "Mine" }))
        .await
        .assert_status(403);

    // Everyone can see the teams.
    let seen = dev.get(TEAMS).await;
    seen.assert_status(200);
    assert_eq!(seen.body.as_array().unwrap().len(), 1);

    let renamed = admin
        .patch(
            &format!("{TEAMS}/{id}"),
            json!({ "name": "Web", "description": "The web app" }),
        )
        .await;
    renamed.assert_status(200);
    assert_eq!(renamed.body["name"], "Web");
    assert_eq!(renamed.body["description"], "The web app");
    assert_eq!(renamed.body["color"], "#ff5733");

    admin
        .delete(&format!("{TEAMS}/{id}"))
        .await
        .assert_status(204);
    assert_eq!(admin.get(TEAMS).await.body, Value::Array(vec![]));
}

#[sqlx::test]
async fn a_team_on_a_list_keeps_the_list_in_step_with_its_people(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let ann = app.create_user("ann@example.com", Role::Developer).await;
    let bob = app.create_user("bob@example.com", Role::Developer).await;
    let cat = app.create_user("cat@example.com", Role::Developer).await;
    let space = workspaces::create(&admin, "Engineering").await;
    for user in [ann, bob] {
        join_workspace(&admin, &space, user).await;
    }
    let list = create(&admin, &space, "Web").await;
    let team = admin
        .post(
            TEAMS,
            json!({ "name": "Frontend", "member_ids": [ann, cat] }),
        )
        .await
        .body["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let link = format!("{}/teams/{team}", group(&list));

    // Bob is in on his own; the team brings Ann (Cat is not in the space).
    admin
        .put(&group_member(&list, bob), json!({}))
        .await
        .assert_status(204);
    admin.put(&link, json!({})).await.assert_status(204);
    assert_eq!(
        list_members(&admin, &list).await,
        [
            member("ann@example.com", false, 1),
            member("bob@example.com", true, 0)
        ]
    );
    let teams = admin.get(&format!("{}/teams", group(&list))).await;
    assert_eq!(teams.body[0]["name"], "Frontend");
    assert_eq!(teams.body[0]["list_count"], 1);

    // People who join the team, or the space later, follow.
    admin
        .put(&team_member(&team, bob), json!({}))
        .await
        .assert_status(200);
    join_workspace(&admin, &space, cat).await;
    assert_eq!(
        list_members(&admin, &list).await,
        [
            member("ann@example.com", false, 1),
            member("bob@example.com", true, 1),
            member("cat@example.com", false, 1),
        ]
    );

    // Someone only in through the team cannot be removed from the list on their own; removing
    // a direct member who is also in the team keeps them in through it.
    admin
        .delete(&group_member(&list, ann))
        .await
        .assert_status(409);
    admin
        .delete(&group_member(&list, bob))
        .await
        .assert_status(204);
    // Leaving the team takes them off the list.
    admin
        .delete(&team_member(&team, cat))
        .await
        .assert_status(200);
    assert_eq!(
        list_members(&admin, &list).await,
        [
            member("ann@example.com", false, 1),
            member("bob@example.com", false, 1)
        ]
    );

    // A direct add sticks after the team leaves.
    admin
        .put(&group_member(&list, ann), json!({}))
        .await
        .assert_status(204);
    admin.delete(&link).await.assert_status(204);
    admin.delete(&link).await.assert_status(404);
    assert_eq!(
        list_members(&admin, &list).await,
        [member("ann@example.com", true, 0)]
    );

    // Deleting a team takes its people off its lists.
    admin.put(&link, json!({})).await.assert_status(204);
    admin
        .delete(&format!("{TEAMS}/{team}"))
        .await
        .assert_status(204);
    assert_eq!(
        list_members(&admin, &list).await,
        [member("ann@example.com", true, 0)]
    );
}
