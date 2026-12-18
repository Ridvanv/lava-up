//! The S3 file store against the real development store (the `storage`
//! service of docker-compose.yml, like the Redis tests use real Redis).

use lava_up::{
    config::Config,
    infra::storage::{FileStore, S3FileStore},
};
use uuid::Uuid;

#[tokio::test]
async fn the_s3_store_puts_gets_and_deletes_objects() {
    // main installs the provider for the app; tests install it themselves.
    rustls::crypto::ring::default_provider()
        .install_default()
        .ok();
    let config = Config::from_lookup(|key| match key {
        "DATABASE_URL" => Some("postgres://unused@localhost/unused".into()),
        _ => std::env::var(key).ok(),
    })
    .unwrap();
    let store = S3FileStore::new(&config.storage).unwrap();
    store.ensure_bucket().await.unwrap();

    let key = format!("tests/{}", Uuid::now_v7());
    assert_eq!(store.get(&key).await.unwrap(), None);
    store.put(&key, "hello".into(), "text/plain").await.unwrap();
    assert_eq!(
        store.get(&key).await.unwrap().as_deref(),
        Some(&b"hello"[..])
    );
    store.delete(&key).await.unwrap();
    assert_eq!(store.get(&key).await.unwrap(), None);
    store.delete(&key).await.unwrap();
}
