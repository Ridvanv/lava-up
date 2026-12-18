//! CRDT convergence, state-vector catch-up, search and revisions.

use base64::Engine as _;
use serde_json::json;
use sqlx::PgPool;
use yrs::{
    ReadTxn, StateVector, Transact, XmlFragment, updates::decoder::Decode, updates::encoder::Encode,
};

use super::fixture::{Editor, Fixture};
use crate::common::{coedit as rpc, docs};

#[sqlx::test]
async fn two_editors_converge_and_a_stale_client_catches_up(db: PgPool) {
    let fixture = Fixture::new(db).await;
    let mut first = Editor::join(&fixture, &fixture.first.1).await;
    let mut second = Editor::join(&fixture, &fixture.second.1).await;
    assert_eq!(first.body(), "Start");
    assert_eq!(second.body(), "Start");

    // A reconnecting client already has the seeded page state locally.
    let recovered = yrs::Doc::new();
    let seed = rpc::call(
        &fixture.second.1,
        "DocSync",
        json!({
            "page_id": fixture.page_id,
            "connection_id": rpc::connection(),
            "state_vector": base64::engine::general_purpose::STANDARD
                .encode(StateVector::default().encode_v1()),
        }),
    )
    .await;
    seed.assert_status(200);
    let seed = yrs::Update::decode_v1(&seed.bytes("update")).unwrap();
    recovered.transact_mut().apply_update(seed).unwrap();
    let stale = recovered.transact().state_vector().encode_v1();

    let one = first.edit("Hello ").await;
    let two = second.edit("world").await;
    assert_eq!(rpc::sequence(&one), 2);
    assert_eq!(rpc::sequence(&two), 3);

    first.pull().await;
    second.pull().await;
    for editor in [&first, &second] {
        let body = editor.body();
        assert!(body.contains("Hello "), "{body}");
        assert!(body.contains("world"), "{body}");
    }

    // A reconnecting client sends the vector from before both edits and gets
    // one update containing everything it missed.
    let response = rpc::call(
        &fixture.second.1,
        "DocSync",
        json!({
            "page_id": fixture.page_id,
            "connection_id": rpc::connection(),
            "state_vector": base64::engine::general_purpose::STANDARD.encode(&stale),
        }),
    )
    .await;
    response.assert_status(200);
    let update = yrs::Update::decode_v1(&response.bytes("update")).unwrap();
    recovered.transact_mut().apply_update(update).unwrap();
    let txn = recovered.transact();
    let root = txn.get_xml_fragment("content").unwrap();
    let mut text = String::new();
    for child in root.children(&txn) {
        if let yrs::XmlOut::Element(el) = child {
            for c in el.children(&txn) {
                if let yrs::XmlOut::Text(t) = c {
                    use yrs::GetString;
                    text.push_str(&t.get_string(&txn));
                }
            }
        }
    }
    drop(txn);
    assert!(text.contains("Hello ") && text.contains("world"), "{text}");
    let vector = StateVector::decode_v1(&response.bytes("state_vector")).unwrap();
    assert!(vector.iter().count() > 0);
}

#[sqlx::test]
async fn coedited_content_reaches_search_revisions_and_explicit_saves(db: PgPool) {
    let fixture = Fixture::new(db).await;
    let mut editor = Editor::join(&fixture, &fixture.first.1).await;
    editor.edit(" A unique coeditword here.").await;
    assert_eq!(fixture.stored().await.0, "# Start");

    fixture.sync().await;
    let (body, plain, revisions) = fixture.stored().await;
    assert!(body.contains("coeditword"), "{body}");
    assert!(plain.contains("coeditword"), "{plain}");
    assert!(revisions >= 2, "a new revision should be recorded");

    let hits = fixture
        .first
        .1
        .get(&docs::search(&fixture.workspace_id, "coeditword"))
        .await;
    hits.assert_status(200);
    let titles = docs::titles(&hits.body);
    assert!(titles.contains(&"Page".to_owned()), "{titles:?}");

    let before = revisions;
    let saved = rpc::call(
        &fixture.first.1,
        "DocSaveVersion",
        json!({ "page_id": fixture.page_id }),
    )
    .await;
    saved.assert_status(200);
    fixture.sync().await;
    assert!(fixture.stored().await.2 >= before);
}
