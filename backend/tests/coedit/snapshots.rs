//! Snapshot compaction keeps reconnect state bounded and restorable.

use base64::Engine as _;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;
use yrs::{
    ReadTxn, StateVector, Transact, XmlFragment, updates::decoder::Decode, updates::encoder::Encode,
};

use super::fixture::{Editor, Fixture};
use crate::common::coedit as rpc;

#[sqlx::test]
async fn a_compacted_page_can_restore_a_fresh_client(db: PgPool) {
    let fixture = Fixture::new(db).await;
    let mut editor = Editor::join(&fixture, &fixture.first.1).await;
    for index in 0..12 {
        let response = editor.edit(&format!("chunk{index} ")).await;
        assert_eq!(rpc::sequence(&response), index + 2, "{response}");
    }

    fixture.sync().await;
    let page_id = Uuid::parse_str(&fixture.page_id).unwrap();
    let snapshots = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM docs.doc_page_snapshots WHERE page_id = $1",
        page_id
    )
    .fetch_one(&fixture.app.db)
    .await
    .unwrap()
    .unwrap_or(0);
    assert!(snapshots >= 1, "the sync job should compact the update log");
    let updates = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM docs.doc_page_updates WHERE page_id = $1",
        page_id
    )
    .fetch_one(&fixture.app.db)
    .await
    .unwrap()
    .unwrap_or(0);
    assert!(updates <= 1, "merged updates should be removed");

    // A later edit must continue the sequence rather than reuse a compacted
    // position, and must still be visible after another sync pass.
    let after = editor.edit("after compaction ").await;
    assert_eq!(rpc::sequence(&after), 14, "{after}");
    fixture.sync().await;

    // A brand-new client asks for everything and rebuilds from the snapshot.
    let response = rpc::call(
        &fixture.first.1,
        "DocSync",
        json!({
            "page_id": fixture.page_id,
            "connection_id": rpc::connection(),
            "state_vector": base64::engine::general_purpose::STANDARD
                .encode(StateVector::default().encode_v1()),
        }),
    )
    .await;
    response.assert_status(200);
    let update = yrs::Update::decode_v1(&response.bytes("update")).unwrap();
    let recovered = yrs::Doc::new();
    recovered.transact_mut().apply_update(update).unwrap();
    let txn = recovered.transact();
    let root = txn.get_xml_fragment("content").unwrap();
    let mut body = String::new();
    for child in root.children(&txn) {
        if let yrs::XmlOut::Element(el) = child {
            for c in el.children(&txn) {
                if let yrs::XmlOut::Text(t) = c {
                    use yrs::GetString;
                    body.push_str(&t.get_string(&txn));
                }
            }
        }
    }
    drop(txn);
    assert!(
        body.contains("chunk0 ") && body.contains("chunk11 ") && body.contains("after compaction "),
        "{body}"
    );
}
