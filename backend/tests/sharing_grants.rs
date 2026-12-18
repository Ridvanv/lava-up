//! Account grants resolve for the named user only, with audit and
//! no account-enumeration surface for anonymous callers.

mod common;

use common::{TestApp, groups, sharing, workspaces};
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test]
async fn a_grant_is_view_only_and_bound_to_one_account_and_resource(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (grantee_id, grantee) = app.logged_in("grantee@example.com", Role::Developer).await;
    let (_, stranger) = app.logged_in("stranger@example.com", Role::Developer).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    let group = groups::create(&admin, &workspace, "Backend").await;

    let grant = sharing::create_grant(&admin, "workspace", &workspace, "grantee@example.com").await;
    assert_eq!(grant["kind"], "grant");
    assert_eq!(grant["grantee_email"], "grantee@example.com");
    assert_eq!(grant["scope"], "view");

    let viewed = sharing::view_granted(&grantee, "workspace", &workspace).await;
    viewed.assert_status(200);
    assert_eq!(viewed.body["resource_type"], "workspace");
    assert_eq!(viewed.body["scope"], "view");
    sharing::view_granted(&grantee, "group", &workspace)
        .await
        .assert_status(404);
    sharing::view_granted(&grantee, "workspace", &group)
        .await
        .assert_status(404);
    sharing::view_granted(&stranger, "workspace", &workspace)
        .await
        .assert_status(404);
    sharing::view_granted(&app.client(), "workspace", &workspace)
        .await
        .assert_status(401);
    assert_eq!(app.audit_actions(grantee_id).await, ["share_grant_created"]);
}

#[sqlx::test]
async fn grant_creation_lists_and_revocation_are_audited(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (grantee_id, grantee) = app.logged_in("grantee@example.com", Role::Developer).await;
    let workspace = workspaces::create(&admin, "Engineering").await;

    admin
        .post(
            sharing::GRANTS,
            json!({
                "resource_type": "workspace",
                "resource_id": workspace,
                "grantee_email": "nobody@example.com",
            }),
        )
        .await
        .assert_status(422);
    let grant = sharing::create_grant(&admin, "workspace", &workspace, "grantee@example.com").await;
    admin
        .post(
            sharing::GRANTS,
            json!({
                "resource_type": "workspace",
                "resource_id": workspace,
                "grantee_email": "grantee@example.com",
            }),
        )
        .await
        .assert_status(409);

    let listed = admin
        .get(&sharing::collection("workspace", &workspace))
        .await;
    listed.assert_status(200);
    assert_eq!(listed.body.as_array().map(Vec::len), Some(1));
    assert_eq!(listed.body[0]["grantee_email"], "grantee@example.com");
    assert!(listed.body[0].get("token_hash").is_none());
    assert!(listed.body[0].get("token").is_none());

    admin
        .delete(&sharing::item(grant["id"].as_str().unwrap()))
        .await
        .assert_status(204);
    sharing::view_granted(&grantee, "workspace", &workspace)
        .await
        .assert_status(404);
    assert_eq!(
        app.audit_actions(grantee_id).await,
        ["share_grant_created", "share_grant_revoked"]
    );
    // A revoked grant can be recreated; the partial unique index allows it.
    sharing::create_grant(&admin, "workspace", &workspace, "grantee@example.com").await;
}

#[sqlx::test]
async fn anonymous_callers_cannot_probe_accounts_or_grants(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let workspace = workspaces::create(&admin, "Engineering").await;
    let anonymous = app.client();

    let with_unknown_account = anonymous
        .post(
            sharing::PUBLIC_VIEW,
            json!({
                "token": "not-a-token",
                "resource_type": "workspace",
                "resource_id": workspace,
                "grantee_email": "nobody@example.com",
            }),
        )
        .await;
    let without_account = anonymous
        .post(
            sharing::PUBLIC_VIEW,
            json!({
                "token": "not-a-token",
                "resource_type": "workspace",
                "resource_id": workspace,
            }),
        )
        .await;
    with_unknown_account.assert_status(400);
    without_account.assert_status(400);
    assert_eq!(
        with_unknown_account.body, without_account.body,
        "anonymous errors must not depend on an email"
    );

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
}
