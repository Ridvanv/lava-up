//! Authorization on subscribe and every update, and revocation on open streams.

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::fixture::{Editor, Fixture};
use crate::common::{coedit as rpc, live as stream, live::WatchStream};

/// The first event on a fresh stream after a page event, ignoring heartbeats.
async fn page_event(watch: &mut WatchStream) -> Value {
    loop {
        let event = watch.next().await;
        if event["event"]["docChanged"].is_object()
            || event["event"]["awareness"].is_object()
            || event["event"]["docSubscriptionEnded"].is_object()
        {
            return event;
        }
    }
}

#[sqlx::test]
async fn revoking_membership_ends_an_open_subscription_and_refuses_updates(db: PgPool) {
    let fixture = Fixture::new(db).await;
    let first_connection = rpc::connection();
    let second_connection = rpc::connection();
    fixture.subscribe(&fixture.first.1, &first_connection).await;
    fixture
        .subscribe(&fixture.second.1, &second_connection)
        .await;
    let mut first_watch = stream::watch(&fixture.first.1, "").await;
    let mut second_watch = stream::watch(&fixture.second.1, "").await;

    fixture
        .admin
        .delete(&format!(
            "/api/v1/workspaces/{}/members/{}",
            fixture.workspace_id, fixture.second.0
        ))
        .await
        .assert_status(204);

    let mut editor = Editor::join(&fixture, &fixture.first.1).await;
    editor.edit("after revocation").await;
    let ended = page_event(&mut second_watch).await;
    assert_eq!(
        ended["event"]["docSubscriptionEnded"]["reason"],
        "access_revoked"
    );
    assert_eq!(
        ended["event"]["docSubscriptionEnded"]["pageId"],
        fixture.page_id
    );

    let refused = rpc::call(
        &fixture.second.1,
        "DocUpdate",
        json!({
            "page_id": fixture.page_id,
            "connection_id": second_connection,
            "update": "gA==",
        }),
    )
    .await;
    assert_eq!(refused.code(), "not_found", "{refused:?}");
    assert!(page_event(&mut first_watch).await["event"]["docChanged"].is_object());
}

#[sqlx::test]
async fn archiving_a_page_ends_subscriptions_and_blocks_new_ones(db: PgPool) {
    let fixture = Fixture::new(db).await;
    let mut editor = Editor::join(&fixture, &fixture.first.1).await;
    let mut watch = stream::watch(&fixture.first.1, "").await;

    fixture
        .first
        .1
        .post(
            &crate::common::docs::page_action(&fixture.page_id, "archive"),
            json!({}),
        )
        .await
        .assert_status(200);

    // An already-open connection is refused on its next edit and told why.
    let refused = editor.edit("archived").await;
    assert_eq!(refused["code"], "resource_exhausted", "{refused}");
    let ended = page_event(&mut watch).await;
    assert_eq!(
        ended["event"]["docSubscriptionEnded"]["reason"],
        "page_archived"
    );
    let new_subscribe = rpc::call(
        &fixture.first.1,
        "DocSubscribe",
        rpc::target(&fixture.page_id, &rpc::connection()),
    )
    .await;
    assert_eq!(
        new_subscribe.code(),
        "resource_exhausted",
        "{new_subscribe:?}"
    );
}

#[sqlx::test]
async fn only_visible_pages_can_be_subscribed(db: PgPool) {
    let fixture = Fixture::new(db).await;
    let (_, outsider) = fixture
        .app
        .logged_in("outsider@example.com", rust_codegen_role())
        .await;
    let response = rpc::call(
        &outsider,
        "DocSubscribe",
        rpc::target(&fixture.page_id, &rpc::connection()),
    )
    .await;
    assert_eq!(response.code(), "not_found", "{response:?}");

    let bad_id = rpc::call(
        &fixture.first.1,
        "DocSubscribe",
        rpc::target("not-a-uuid", &rpc::connection()),
    )
    .await;
    assert_eq!(bad_id.code(), "invalid_argument", "{bad_id:?}");

    let missing = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM docs.doc_page_subscriptions WHERE user_id = $1",
        Uuid::nil()
    )
    .fetch_one(&fixture.app.db)
    .await
    .unwrap();
    assert_eq!(missing, Some(0));
}

fn rust_codegen_role() -> lava_up::users::model::Role {
    lava_up::users::model::Role::Developer
}
