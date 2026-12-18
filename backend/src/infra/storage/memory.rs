//! In-process file store for tests.

use std::{
    collections::HashMap,
    sync::{Mutex, PoisonError},
};

use axum::body::Bytes;

use super::{FileStore, StorageError};
use crate::infra::BoxFuture;

#[derive(Default)]
pub struct InMemoryFileStore {
    objects: Mutex<HashMap<String, Bytes>>,
}

impl InMemoryFileStore {
    /// Every stored key, for tests that check deletion.
    pub fn keys(&self) -> Vec<String> {
        let objects = self.objects.lock().unwrap_or_else(PoisonError::into_inner);
        objects.keys().cloned().collect()
    }
}

impl FileStore for InMemoryFileStore {
    fn put<'a>(
        &'a self,
        key: &'a str,
        content: Bytes,
        _content_type: &'a str,
    ) -> BoxFuture<'a, Result<(), StorageError>> {
        let mut objects = self.objects.lock().unwrap_or_else(PoisonError::into_inner);
        objects.insert(key.to_owned(), content);
        Box::pin(async { Ok(()) })
    }

    fn get<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<Option<Bytes>, StorageError>> {
        let objects = self.objects.lock().unwrap_or_else(PoisonError::into_inner);
        let content = objects.get(key).cloned();
        Box::pin(async move { Ok(content) })
    }

    fn delete<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<(), StorageError>> {
        let mut objects = self.objects.lock().unwrap_or_else(PoisonError::into_inner);
        objects.remove(key);
        Box::pin(async { Ok(()) })
    }
}
