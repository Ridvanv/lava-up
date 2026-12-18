//! Awareness is ephemeral: it fans out to subscribers but writes no CRDT row.

use base64::Engine as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::fixture::Fixture;
use crate::common::{coedit as rpc, live as stream, live::WatchStream};

async fn awareness_event(watch: &mut WatchStream) -> Value {
    loop {
        let event = watch.next().await;
        if event["event"]["awareness"].is_object() {
            return event;
        }
    }
}

#[sqlx::test]
async fn awareness_fans_out_without_storing_an_update(db: PgPool) {
    let fixture = Fixture::new(db).await;
    fixture
        .subscribe(&fixture.first.1, &rpc::connection())
        .await;
    fixture
        .subscribe(&fixture.second.1, &rpc::connection())
        .await;
    let mut watch = stream::watch(&fixture.second.1, "").await;

    let cursor = base64::engine::general_purpose::STANDARD.encode("cursor-7");
    let selection = base64::engine::general_purpose::STANDARD.encode("selection-7");
    let response = rpc::call(
        &fixture.first.1,
        "DocAwareness",
        json!({
            "page_id": fixture.page_id,
            "connection_id": rpc::connection(),
            "cursor": cursor,
            "selection": selection,
            "user_name": "Ada",
            "color": "#ff0088",
        }),
    )
    .await;
    response.assert_status(200);

    let event = awareness_event(&mut watch).await;
    let awareness = &event["event"]["awareness"];
    assert_eq!(awareness["userId"], fixture.first.0.to_string());
    assert_eq!(awareness["userName"], "Ada");
    assert_eq!(awareness["color"], "#ff0088");
    assert_eq!(awareness["cursor"], cursor);
    assert_eq!(awareness["selection"], selection);

    let count = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM docs.doc_page_updates WHERE page_id = $1",
        Uuid::parse_str(&fixture.page_id).unwrap()
    )
    .fetch_one(&fixture.app.db)
    .await
    .unwrap()
    .unwrap_or(0);
    assert_eq!(count, 1, "only the lazy Markdown seed should be stored");
}
