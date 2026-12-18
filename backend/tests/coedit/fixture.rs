//! Shared setup: a live workspace doc page and logged-in editors.

use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::{
    Client, TestApp,
    coedit::{self as rpc, connection},
    docs, groups, workspaces,
};
use lava_up::users::model::Role;

use super::text::collect_text;

/// A workspace doc with a page and two editor clients.
pub struct Fixture {
    pub app: TestApp,
    pub admin: Client,
    pub workspace_id: String,
    pub page_id: String,
    pub first: (Uuid, Client),
    pub second: (Uuid, Client),
}

impl Fixture {
    pub async fn new(db: PgPool) -> Self {
        let app = TestApp::new(db);
        let (_, admin) = app.logged_in("admin@example.com", Role::Admin).await;
        let first = app.logged_in("first@example.com", Role::Developer).await;
        let second = app.logged_in("second@example.com", Role::Developer).await;
        let workspace_id = workspaces::create(&admin, "Co-edited workspace").await;
        groups::join_workspace(&admin, &workspace_id, first.0).await;
        groups::join_workspace(&admin, &workspace_id, second.0).await;
        let doc = docs::create_doc(&admin, &workspace_id, "Notes", None).await;
        let page = docs::create_page(&admin, &docs::id(&doc), "Page", "# Start").await;
        Self {
            app,
            admin,
            workspace_id,
            page_id: docs::id(&page),
            first,
            second,
        }
    }

    /// Opens one editor connection and returns its server state vector.
    pub async fn subscribe(&self, client: &Client, connection_id: &str) -> Value {
        rpc::call(
            client,
            "DocSubscribe",
            rpc::target(&self.page_id, connection_id),
        )
        .await
        .message
    }

    /// Runs the debounced page-sync job so search and revisions catch up.
    pub async fn sync(&self) {
        rpc::run_jobs(&self.app).await;
    }

    /// The stored Markdown body, search plain text and revision count.
    pub async fn stored(&self) -> (String, String, i64) {
        sqlx::query_as!(
            Stored,
            r#"SELECT body, plain_text,
                      (SELECT COUNT(*) FROM docs.doc_page_revisions rev
                       WHERE rev.page_id = page.id) AS "revisions!"
               FROM docs.doc_pages page WHERE page.id = $1"#,
            Uuid::parse_str(&self.page_id).unwrap(),
        )
        .fetch_one(&self.app.db)
        .await
        .map(|row| (row.body, row.plain_text, row.revisions))
        .unwrap()
    }
}

/// One query row for [`Fixture::stored`].
struct Stored {
    body: String,
    plain_text: String,
    revisions: i64,
}

/// A `yrs` editor speaking the unary RPCs. It never writes Postgres directly.
pub struct Editor<'a> {
    pub doc: yrs::Doc,
    pub connection_id: String,
    client: &'a Client,
    page_id: String,
}

impl<'a> Editor<'a> {
    pub async fn join(fixture: &Fixture, client: &'a Client) -> Self {
        let connection_id = connection();
        fixture.subscribe(client, &connection_id).await;
        let mut editor = Self {
            doc: yrs::Doc::new(),
            connection_id,
            client,
            page_id: fixture.page_id.clone(),
        };
        editor.pull().await;
        editor
    }

    /// Applies a local edit and sends only its diff to the server.
    pub async fn edit(&mut self, insert: &str) -> Value {
        use yrs::{GetString, ReadTxn, Text, Transact, WriteTxn, XmlFragment, XmlTextPrelim};
        let before = self.doc.transact().state_vector();
        {
            let mut txn = self.doc.transact_mut();
            let root = txn.get_or_insert_xml_fragment("content");
            // Ensure at least one paragraph with text.
            let len = root.len(&txn);
            if len == 0 {
                let p = root.insert(&mut txn, 0, yrs::XmlElementPrelim::empty("paragraph"));
                p.insert(&mut txn, 0, XmlTextPrelim::new(""));
            }
            // Find last paragraph's text node and append.
            let last = root.get(&txn, root.len(&txn) - 1);
            if let Some(yrs::XmlOut::Element(p)) = last {
                let child = p.get(&txn, 0);
                if let Some(yrs::XmlOut::Text(t)) = child {
                    let at = t.get_string(&txn).len() as u32;
                    t.insert(&mut txn, at, insert);
                } else {
                    let t = p.insert(&mut txn, 0, XmlTextPrelim::new(insert));
                    let _ = t;
                }
            }
        }
        let update = self.doc.transact().encode_state_as_update_v1(&before);
        use base64::Engine as _;
        let encoded = base64::engine::general_purpose::STANDARD.encode(&update);
        rpc::call(
            self.client,
            "DocUpdate",
            serde_json::json!({
                "page_id": self.page_id,
                "connection_id": self.connection_id,
                "update": encoded,
            }),
        )
        .await
        .message
    }

    /// Fetches the updates the server has that this editor lacks.
    pub async fn pull(&mut self) {
        use yrs::{ReadTxn, Transact, updates::decoder::Decode, updates::encoder::Encode};
        let vector = self.doc.transact().state_vector().encode_v1();
        use base64::Engine as _;
        let response = rpc::call(
            self.client,
            "DocSync",
            serde_json::json!({
                "page_id": self.page_id,
                "connection_id": self.connection_id,
                "state_vector": base64::engine::general_purpose::STANDARD.encode(&vector),
            }),
        )
        .await;
        response.assert_status(200);
        let update = response.bytes("update");
        if !update.is_empty() {
            let update = yrs::Update::decode_v1(&update).unwrap();
            self.doc.transact_mut().apply_update(update).unwrap();
        }
    }

    /// The merged content as plain-ish text for assertions.
    pub fn body(&self) -> String {
        use yrs::{GetString, ReadTxn, Transact};
        let txn = self.doc.transact();
        if let Some(root) = txn.get_xml_fragment("content") {
            let mut out = String::new();
            collect_text(&txn, &root, &mut out);
            return out;
        }
        if let Some(text) = txn.get_text("body") {
            return text.get_string(&txn);
        }
        String::new()
    }
}
