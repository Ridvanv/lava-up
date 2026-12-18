//! Workspace settings: the profile, and the GitHub and OneDrive connections saved from the
//! settings page (secrets encrypted, never returned, falling back to the environment).

mod common;

use common::TestApp;
use lava_up::users::model::Role;
use serde_json::json;
use sqlx::PgPool;

const PROFILE: &str = "/api/v1/workspace-profile";
const INTEGRATIONS: &str = "/api/v1/admin/integrations";
const GITHUB: &str = "/api/v1/admin/integrations/github";
const TOKEN: &str = "ghp_supersecrettokenvalue1234";

#[sqlx::test]
async fn admins_rename_the_workspace_and_everyone_reads_it(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (_, dev) = app.logged_in("dev@example.com", Role::Developer).await;

    let initial = dev.get(PROFILE).await;
    initial.assert_status(200);
    assert_eq!(initial.body["name"], "Lava Up Workspace");
    assert!(initial.body["updated_at"].is_null());

    dev.put(PROFILE, json!({ "name": "Nope", "color": "#000000" }))
        .await
        .assert_status(403);
    admin
        .put(PROFILE, json!({ "name": "  ", "color": "#000000" }))
        .await
        .assert_status(422);
    admin
        .put(PROFILE, json!({ "name": "Acme", "color": "red" }))
        .await
        .assert_status(422);

    let saved = admin
        .put(PROFILE, json!({ "name": " Acme Inc ", "color": "#FF5500" }))
        .await;
    saved.assert_status(200);
    assert_eq!(saved.body["name"], "Acme Inc");
    assert_eq!(saved.body["color"], "#ff5500");
    assert_eq!(dev.get(PROFILE).await.body["name"], "Acme Inc");

    let actions: Vec<String> = sqlx::query_scalar("SELECT action::text FROM ops.audit_events")
        .fetch_all(&app.db)
        .await
        .unwrap();
    assert!(actions.contains(&"workspace_profile_updated".to_owned()));
}

#[sqlx::test]
async fn github_secrets_are_encrypted_and_never_returned(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
    let (_, dev) = app.logged_in("dev@example.com", Role::Developer).await;
    dev.get(INTEGRATIONS).await.assert_status(403);

    let before = admin.get(INTEGRATIONS).await;
    before.assert_status(200);
    assert_eq!(before.body["github"]["connected"], false);
    assert_eq!(
        before.body["github"]["webhook_url"],
        "http://app.test/api/v1/webhooks/github"
    );

    admin
        .put(GITHUB, json!({ "default_repo": "web" }))
        .await
        .assert_status(422);
    admin
        .put(GITHUB, json!({ "default_owner": "a/b" }))
        .await
        .assert_status(422);
    admin
        .put(
            GITHUB,
            json!({ "token": TOKEN, "webhook_secret": "whsec-abcdef", "default_owner": "acme", "default_repo": "web" }),
        )
        .await
        .assert_status(204);

    let after = admin.get(INTEGRATIONS).await;
    let github = &after.body["github"];
    assert_eq!(github["connected"], true);
    assert_eq!(github["token"]["hint"], "1234");
    assert_eq!(github["token"]["source"], "workspace");
    assert_eq!(github["webhook_secret"]["set"], true);
    assert_eq!(github["default_owner"], "acme");
    assert!(
        !after.body.to_string().contains(TOKEN),
        "the token is never returned"
    );

    let stored: Vec<u8> =
        sqlx::query_scalar("SELECT token_ciphertext FROM integrations.github_settings")
            .fetch_one(&app.db)
            .await
            .unwrap();
    assert!(
        !String::from_utf8_lossy(&stored).contains(TOKEN),
        "stored encrypted"
    );

    let effective = app.state.settings.github().await.unwrap();
    assert_eq!(effective.token.as_deref(), Some(TOKEN));
    assert_eq!(effective.webhook_secret.as_deref(), Some("whsec-abcdef"));

    // Leaving a secret out keeps it; clearing removes it.
    admin
        .put(GITHUB, json!({ "default_owner": "acme" }))
        .await
        .assert_status(204);
    assert_eq!(
        app.state.settings.github().await.unwrap().token.as_deref(),
        Some(TOKEN)
    );
    admin
        .put(GITHUB, json!({ "clear_token": true }))
        .await
        .assert_status(204);
    assert!(app.state.settings.github().await.unwrap().token.is_none());

    admin.delete(GITHUB).await.assert_status(204);
    let cleared = admin.get(INTEGRATIONS).await;
    assert_eq!(cleared.body["github"]["webhook_secret"]["set"], false);
}
