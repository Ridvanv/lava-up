//! FCM delivery against a local mock of the OAuth2 and FCM HTTP v1 APIs.

#![allow(
    clippy::unwrap_used,
    reason = "a panic in a test helper is a test failure"
)]

mod common;
#[path = "push_delivery/mock.rs"]
mod mock;

use std::sync::atomic::Ordering;

use common::TestApp;
use lava_up::{
    live::model::{Notification, NotificationKind},
    push::PushService,
    users::model::Role,
};
use mock::{provider, start_mock};
use serde_json::json;
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

fn notification(user_id: Uuid, kind: NotificationKind) -> Notification {
    Notification {
        id: Uuid::now_v7(),
        user_id,
        workspace_id: Uuid::now_v7(),
        kind,
        resource_type: "task".into(),
        resource_id: Uuid::now_v7(),
        actor_id: None,
        title: "Private title".into(),
        body: None,
        created_at: OffsetDateTime::now_utc(),
        read_at: None,
    }
}

async fn active_tokens(db: &PgPool, user_id: Uuid) -> Vec<String> {
    sqlx::query_scalar("SELECT token FROM notifications.push_devices WHERE user_id = $1 AND invalidated_at IS NULL ORDER BY token")
        .bind(user_id)
        .fetch_all(db)
        .await
        .unwrap()
}

#[sqlx::test]
async fn delivery_caches_the_token_and_invalidates_unregistered_devices(db: PgPool) {
    let app = TestApp::new(db.clone());
    let (user_id, client) = app.logged_in("phone@example.com", Role::Developer).await;
    client
        .put("/api/v1/push/preferences", json!({"push_enabled": true}))
        .await
        .assert_status(200);
    for token in ["ok-1", "gone-1", "bad-1"] {
        client
            .post(
                "/api/v1/push/devices",
                json!({"platform": "android", "token": token}),
            )
            .await
            .assert_status(200);
    }
    let (base, mock) = start_mock().await;
    let push = PushService::with_provider(db.clone(), Some(provider(&base)), true);

    push.deliver_now(&notification(user_id, NotificationKind::TaskAssigned))
        .await
        .unwrap();
    push.deliver_now(&notification(user_id, NotificationKind::MentionCreated))
        .await
        .unwrap();

    assert_eq!(
        mock.token_requests.load(Ordering::SeqCst),
        1,
        "access token is cached"
    );
    assert_eq!(
        mock.sent_to.lock().unwrap().len(),
        5,
        "3 devices, then 2 still active"
    );
    assert_eq!(
        active_tokens(&db, user_id).await,
        vec!["bad-1".to_owned(), "ok-1".to_owned()]
    );
}

#[sqlx::test]
async fn only_high_value_kinds_and_opted_in_users_are_pushed(db: PgPool) {
    let app = TestApp::new(db.clone());
    let (user_id, client) = app.logged_in("quiet@example.com", Role::Developer).await;
    client
        .post(
            "/api/v1/push/devices",
            json!({"platform": "ios", "token": "ok-quiet"}),
        )
        .await
        .assert_status(200);
    let (base, mock) = start_mock().await;
    let push = PushService::with_provider(db.clone(), Some(provider(&base)), true);

    // push_enabled defaults to false.
    push.deliver_now(&notification(user_id, NotificationKind::TaskAssigned))
        .await
        .unwrap();
    client
        .put("/api/v1/push/preferences", json!({"push_enabled": true}))
        .await
        .assert_status(200);
    push.deliver_now(&notification(user_id, NotificationKind::CommentCreated))
        .await
        .unwrap();
    assert!(mock.sent_to.lock().unwrap().is_empty());

    let disabled = PushService::with_provider(db, Some(provider(&base)), false);
    disabled
        .deliver_now(&notification(user_id, NotificationKind::TaskAssigned))
        .await
        .unwrap();
    assert!(
        mock.sent_to.lock().unwrap().is_empty(),
        "FCM_ENABLED=false sends nothing"
    );
}

/// Regression: a token registered by a second account used to stay attached
/// to the first one too, so the first account's pushes reached the new owner's phone.
#[sqlx::test]
async fn a_token_belongs_to_the_account_that_registered_it_last(db: PgPool) {
    let app = TestApp::new(db.clone());
    let (first_id, first) = app.logged_in("first@example.com", Role::Developer).await;
    let (second_id, second) = app.logged_in("second@example.com", Role::Developer).await;
    let device = json!({"platform": "android", "token": "shared-phone"});
    first
        .post("/api/v1/push/devices", device.clone())
        .await
        .assert_status(200);
    second
        .post("/api/v1/push/devices", device)
        .await
        .assert_status(200);

    assert!(active_tokens(&db, first_id).await.is_empty());
    assert_eq!(
        active_tokens(&db, second_id).await,
        vec!["shared-phone".to_owned()]
    );
    let listed = first.get("/api/v1/push/devices").await;
    assert_eq!(listed.body.as_array().unwrap().len(), 0);
}

#[sqlx::test]
async fn an_account_has_a_bounded_number_of_active_devices(db: PgPool) {
    let app = TestApp::new(db);
    let (_id, client) = app.logged_in("many@example.com", Role::Developer).await;
    for number in 0..lava_up::push::MAX_ACTIVE_DEVICES {
        let device = json!({"platform": "android", "token": format!("tok-{number}")});
        client
            .post("/api/v1/push/devices", device)
            .await
            .assert_status(200);
    }
    let extra = json!({"platform": "android", "token": "tok-extra"});
    client
        .post("/api/v1/push/devices", extra)
        .await
        .assert_status(409);
    // Re-registering (token refresh of a known device) still works at the limit.
    let known = json!({"platform": "android", "token": "tok-0", "device_name": "Pixel"});
    client
        .post("/api/v1/push/devices", known)
        .await
        .assert_status(200);
}
