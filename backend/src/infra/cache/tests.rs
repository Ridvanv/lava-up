use std::{sync::Arc, time::Duration};

use super::{Cache, InMemoryCacheStore};

const MINUTE: Duration = Duration::from_secs(60);

fn cache() -> (Arc<InMemoryCacheStore>, Cache) {
    let store = Arc::new(InMemoryCacheStore::default());
    (store.clone(), Cache::new(store, "test"))
}

#[test]
fn keys_are_namespaced_and_versioned() {
    let (_, cache) = cache();
    assert_eq!(cache.key("session", "abc"), "test:v2:session:abc");
    assert_eq!(cache.module_prefix("session"), "test:v2:session:");
}

#[tokio::test]
async fn set_then_get_returns_the_value_until_deleted() {
    let (_, cache) = cache();
    let key = cache.key("thing", "1");
    assert_eq!(cache.get::<String>(&key).await, None, "miss");

    cache.set(&key, &"value".to_owned(), MINUTE).await;
    assert_eq!(cache.get::<String>(&key).await.as_deref(), Some("value"));

    cache.delete(std::slice::from_ref(&key)).await;
    assert_eq!(cache.get::<String>(&key).await, None, "invalidated");
}

#[tokio::test]
async fn entries_expire() {
    let (_, cache) = cache();
    let key = cache.key("thing", "1");
    cache.set(&key, &1_u32, Duration::from_millis(20)).await;
    tokio::time::sleep(Duration::from_millis(40)).await;
    assert_eq!(cache.get::<u32>(&key).await, None);
}

#[tokio::test]
async fn delete_prefix_only_removes_that_module() {
    let (store, cache) = cache();
    cache.set(&cache.key("session", "1"), &1_u32, MINUTE).await;
    cache.set(&cache.key("session", "2"), &2_u32, MINUTE).await;
    cache.set(&cache.key("other", "1"), &3_u32, MINUTE).await;

    cache.delete_prefix(&cache.module_prefix("session")).await;
    assert_eq!(store.len(), 1);
    assert_eq!(cache.get::<u32>(&cache.key("other", "1")).await, Some(3));
}

#[tokio::test]
async fn get_or_load_caches_found_values_but_not_missing_ones() {
    let (store, cache) = cache();
    let key = cache.key("thing", "1");

    let missing: Result<Option<u32>, ()> =
        cache.get_or_load(&key, MINUTE, || async { Ok(None) }).await;
    assert_eq!(missing, Ok(None));
    assert!(store.is_empty(), "not-found results are not cached");

    let loaded: Result<Option<u32>, ()> = cache
        .get_or_load(&key, MINUTE, || async { Ok(Some(7)) })
        .await;
    assert_eq!(loaded, Ok(Some(7)));
    let cached: Result<Option<u32>, ()> = cache
        .get_or_load(&key, MINUTE, || async { panic!("must not reload") })
        .await;
    assert_eq!(cached, Ok(Some(7)));
}

#[tokio::test]
async fn an_unavailable_store_degrades_to_misses() {
    let (store, cache) = cache();
    let key = cache.key("thing", "1");
    cache.set(&key, &1_u32, MINUTE).await;
    store.set_unavailable(true);

    assert!(!cache.is_available().await);
    assert_eq!(cache.get::<u32>(&key).await, None);
    cache.set(&key, &2_u32, MINUTE).await;
    let loaded: Result<Option<u32>, ()> = cache
        .get_or_load(&key, MINUTE, || async { Ok(Some(3)) })
        .await;
    assert_eq!(loaded, Ok(Some(3)), "falls through to the loader");

    store.set_unavailable(false);
    assert_eq!(
        cache.get::<u32>(&key).await,
        Some(1),
        "writes during the outage were skipped"
    );
}

#[tokio::test]
async fn bytes_round_trip_without_json() {
    let (_, cache) = cache();
    let key = cache.key("image", "1");
    cache
        .set_bytes(&key, vec![0x89, b'P', b'N', b'G'], MINUTE)
        .await;
    assert_eq!(
        cache.get_bytes(&key).await,
        Some(vec![0x89, b'P', b'N', b'G'])
    );
}

#[tokio::test]
async fn get_many_keeps_order_and_reads_misses_as_none() {
    let (store, cache) = cache();
    let (one, two, three) = (
        cache.key("n", "1"),
        cache.key("n", "2"),
        cache.key("n", "3"),
    );
    cache.set(&one, &1_u32, MINUTE).await;
    cache.set(&three, &3_u32, MINUTE).await;
    let keys = [one, two, three];
    assert_eq!(
        cache.get_many::<u32>(&keys).await,
        vec![Some(1), None, Some(3)]
    );

    store.set_unavailable(true);
    assert_eq!(cache.get_many::<u32>(&keys).await, vec![None, None, None]);
}

#[tokio::test]
async fn claim_succeeds_once_until_it_expires() {
    let (store, cache) = cache();
    let key = cache.key("lock", "1");
    assert_eq!(
        cache.claim(&key, Duration::from_millis(20)).await,
        Some(true)
    );
    assert_eq!(
        cache.claim(&key, Duration::from_millis(20)).await,
        Some(false)
    );
    tokio::time::sleep(Duration::from_millis(40)).await;
    assert_eq!(
        cache.claim(&key, MINUTE).await,
        Some(true),
        "free again after expiry"
    );

    store.set_unavailable(true);
    assert_eq!(
        cache.claim(&key, MINUTE).await,
        None,
        "unknown while the store is down"
    );
}
