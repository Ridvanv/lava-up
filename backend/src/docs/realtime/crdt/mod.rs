//! The document root is `Y.XmlFragment "content"`. Every update is decoded,
//! applied in memory, and refused before write if it introduces nodes, marks,
//! or attributes outside the allow-list. The merged fragment is serialized to
//! GFM Markdown for storage, search, revisions and task links.

mod schema;
mod seed;
mod serialize;
mod validate;

#[cfg(test)]
mod tests;

use yrs::{
    Doc, ReadTxn, StateVector, Transact, Update, WriteTxn,
    updates::{decoder::Decode, encoder::Encode},
};

use crate::error::{AppError, AppResult};

/// Root `Y.XmlFragment` holding the structured editor content.
pub const ROOT: &str = "content";
/// Legacy root, kept only to detect old docs when seeding.
const LEGACY_BODY: &str = "body";

/// One client update, as accepted by the API.
pub const MAX_UPDATE_BYTES: usize = 1024 * 1024;
/// Merged document state, including CRDT metadata.
pub const MAX_DOCUMENT_BYTES: usize = 5 * 1024 * 1024;
/// Matches the page-body limit.
const MAX_BODY_CHARS: usize = 200_000;

/// An empty state vector, used to request the whole document.
pub fn empty_state_vector() -> Vec<u8> {
    StateVector::default().encode_v1()
}

/// Builds the initial update for a page from its stored Markdown body.
pub fn seed(body: &str) -> AppResult<Vec<u8>> {
    let doc = Doc::new();
    {
        let mut txn = doc.transact_mut();
        let root = txn.get_or_insert_xml_fragment(ROOT);
        seed::seed_markdown(&mut txn, &root, body)?;
    }
    let state = full_state(&doc);
    if state.len() > MAX_DOCUMENT_BYTES {
        return Err(AppError::field("update", "document is too large"));
    }
    Ok(state)
}

/// Applies an encoded state vector and returns the updates the server has that
/// the client is missing, plus the server's current state vector.
pub fn missing(snapshot: Option<&[u8]>, updates: &[Vec<u8>], client: &[u8]) -> AppResult<Missing> {
    let doc = merge(snapshot, updates)?;
    let vector = StateVector::decode_v1(client)
        .map_err(|_| AppError::field("state_vector", "malformed state vector"))?;
    let transaction = doc.transact();
    let update = transaction.encode_state_as_update_v1(&vector);
    if update.len() > MAX_DOCUMENT_BYTES {
        return Err(AppError::field("state_vector", "document is too large"));
    }
    Ok(Missing {
        update,
        state_vector: transaction.state_vector().encode_v1(),
    })
}

/// Validates one client update against the stored state before it is written.
pub fn apply(snapshot: Option<&[u8]>, updates: &[Vec<u8>], bytes: &[u8]) -> AppResult<()> {
    if bytes.is_empty() || bytes.len() > MAX_UPDATE_BYTES {
        return Err(AppError::field("update", "update is too large or empty"));
    }
    let doc = merge(snapshot, updates)?;
    let update =
        Update::decode_v1(bytes).map_err(|_| AppError::field("update", "malformed CRDT update"))?;
    {
        let mut transaction = doc.transact_mut();
        transaction
            .apply_update(update)
            .map_err(|_| AppError::field("update", "malformed CRDT update"))?;
    }
    validate_and_measure(&doc)?;
    Ok(())
}

/// Merged state after a batch of updates, for snapshots and the sync job.
pub fn merged(snapshot: Option<&[u8]>, updates: &[Vec<u8>]) -> AppResult<(Vec<u8>, String)> {
    let doc = merge(snapshot, updates)?;
    let (state, markdown) = validate_and_measure(&doc)?;
    Ok((state, markdown))
}

fn validate_and_measure(doc: &Doc) -> AppResult<(Vec<u8>, String)> {
    let markdown = {
        let txn = doc.transact();
        if let Some(root) = txn.get_xml_fragment(ROOT) {
            validate::validate_fragment(&txn, &root)?;
            let markdown = serialize::serialize_fragment(&txn, &root);
            if markdown.chars().count() > MAX_BODY_CHARS {
                return Err(AppError::field("update", "page body is too long"));
            }
            markdown
        } else {
            // Legacy empty/unsynced doc
            String::new()
        }
    };
    let state = full_state(doc);
    if state.len() > MAX_DOCUMENT_BYTES {
        return Err(AppError::field("update", "document is too large"));
    }
    Ok((state, markdown))
}

fn merge(snapshot: Option<&[u8]>, updates: &[Vec<u8>]) -> AppResult<Doc> {
    let doc = Doc::new();
    {
        let mut transaction = doc.transact_mut();
        for bytes in snapshot
            .into_iter()
            .chain(updates.iter().map(Vec::as_slice))
        {
            let update = Update::decode_v1(bytes)
                .map_err(|_| AppError::BadRequest("stored CRDT state is corrupt".into()))?;
            transaction
                .apply_update(update)
                .map_err(|_| AppError::BadRequest("stored CRDT state is corrupt".into()))?;
        }
    }
    migrate_legacy_text(&doc)?;
    Ok(doc)
}

/// Older pages stored `Y.Text "body"`. Convert once in memory so old
/// update logs remain readable; the next snapshot/save persists XmlFragment.
fn migrate_legacy_text(doc: &Doc) -> AppResult<()> {
    let legacy = {
        let txn = doc.transact();
        txn.get_text(LEGACY_BODY).map(|t| {
            use yrs::GetString;
            t.get_string(&txn)
        })
    };
    let Some(body) = legacy else { return Ok(()) };
    let has_content = {
        let txn = doc.transact();
        txn.get_xml_fragment(ROOT).is_some()
    };
    if has_content {
        return Ok(());
    }
    let mut txn = doc.transact_mut();
    let root = txn.get_or_insert_xml_fragment(ROOT);
    seed::seed_markdown(&mut txn, &root, &body)?;
    Ok(())
}

fn full_state(doc: &Doc) -> Vec<u8> {
    doc.transact()
        .encode_state_as_update_v1(&StateVector::default())
}

/// What a sync response needs to send back.
pub struct Missing {
    pub update: Vec<u8>,
    pub state_vector: Vec<u8>,
}
