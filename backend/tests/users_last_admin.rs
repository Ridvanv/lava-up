//! The last-admin rule: an active admin must always remain, also under concurrency.

mod common;

use common::{TestApp, role_path};
use lava_up::{audit::AuditContext, error::AppError, users::model::Role};
use sqlx::PgPool;

#[sqlx::test]
async fn the_last_active_admin_cannot_be_demoted_or_deactivated(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.logged_in("admin@example.com", Role::Admin).await;

    let demote_self = admin
        .put(
            &role_path(admin_id),
            serde_json::json!({ "role": "developer" }),
        )
        .await;
    demote_self.assert_status(409);

    let (other_id, other) = app.logged_in("other@example.com", Role::Admin).await;
    other
        .post(
            &format!("/api/v1/users/{admin_id}/deactivate"),
            serde_json::json!({}),
        )
        .await
        .assert_status(200);
    other
        .put(
            &role_path(other_id),
            serde_json::json!({ "role": "developer" }),
        )
        .await
        .assert_status(409);

    // Reactivated admins count again.
    other
        .post(
            &format!("/api/v1/users/{admin_id}/reactivate"),
            serde_json::json!({}),
        )
        .await
        .assert_status(200);
    other
        .put(
            &role_path(other_id),
            serde_json::json!({ "role": "developer" }),
        )
        .await
        .assert_status(200);
}

#[sqlx::test]
async fn two_admins_demoting_each_other_at_once_leave_one_admin(db: PgPool) {
    let app = TestApp::new(db);
    let first_id = app.create_user("first@example.com", Role::Admin).await;
    let second_id = app.create_user("second@example.com", Role::Admin).await;

    // Both requests are already authorized; their transactions run concurrently
    // and the admin row lock must serialize them.
    let demote = |actor_id, target_id| {
        let auth = app.state.auth.clone();
        tokio::spawn(async move {
            let context = AuditContext {
                actor_id: Some(actor_id),
                ip: None,
            };
            auth.change_role(context, target_id, Role::Developer).await
        })
    };
    let (first_result, second_result) =
        tokio::join!(demote(first_id, second_id), demote(second_id, first_id));
    let outcomes = [first_result.unwrap(), second_result.unwrap()];
    let succeeded = outcomes.iter().filter(|outcome| outcome.is_ok()).count();
    assert_eq!(succeeded, 1, "{outcomes:?}");
    assert!(
        outcomes
            .iter()
            .any(|outcome| matches!(outcome, Err(AppError::Conflict(_))))
    );

    let admins: i64 = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM auth.users WHERE role = 'admin' AND status = 'active'"#
    )
    .fetch_one(&app.db)
    .await
    .unwrap();
    assert_eq!(admins, 1);
}
