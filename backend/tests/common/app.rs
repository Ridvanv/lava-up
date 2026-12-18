//! The real app wired with in-memory adapters for integration tests.

use std::sync::Arc;

use lava_up::{
    auth::password::{self, Password},
    config::Config,
    http,
    infra::{
        cache::{Cache, InMemoryCacheStore, RedisCacheStore},
        mailer::InMemoryMailer,
        rate_limit::{InMemoryRateLimiter, RateLimiter, RedisRateLimiter},
        redis::Redis,
        storage::InMemoryFileStore,
    },
    state::{Adapters, AppState},
    users::model::Role,
};
use sqlx::PgPool;
use uuid::Uuid;

use super::{Client, PASSWORD};

pub struct TestApp {
    pub db: PgPool,
    pub mailer: Arc<InMemoryMailer>,
    /// The in-memory cache store (`None` when the app uses real Redis).
    pub cache_store: Option<Arc<InMemoryCacheStore>>,
    /// The in-memory store holding attachment contents.
    pub files: Arc<InMemoryFileStore>,
    pub state: AppState,
}

impl TestApp {
    /// The app with in-memory cache and rate limiter (no Redis needed).
    pub fn new(db: PgPool) -> Self {
        let store = Arc::new(InMemoryCacheStore::default());
        let cache = Cache::new(store.clone(), "test");
        let mut app = Self::build(db, cache, Arc::new(InMemoryRateLimiter::default()));
        app.cache_store = Some(store);
        app
    }

    /// The app on a real Redis at `url`, using `namespace` for its keys.
    pub fn with_redis(db: PgPool, url: &str, namespace: &str) -> Self {
        let redis = Redis::connect(url).unwrap();
        let cache = Cache::new(Arc::new(RedisCacheStore::new(redis.clone())), namespace);
        let limiter = Arc::new(RedisRateLimiter::new(redis, namespace));
        Self::build(db, cache, limiter)
    }

    fn build(db: PgPool, cache: Cache, rate_limiter: Arc<dyn RateLimiter>) -> Self {
        let config = Config::from_lookup(|key| match key {
            "DATABASE_URL" => Some("postgres://unused@localhost/unused".into()),
            "APP_PUBLIC_URL" => Some("http://app.test".into()),
            _ => None,
        })
        .unwrap();
        let mailer = Arc::new(InMemoryMailer::default());
        let files = Arc::new(InMemoryFileStore::default());
        let adapters = Adapters {
            mailer: mailer.clone(),
            rate_limiter,
            cache,
            files: files.clone(),
        };
        let state = AppState::new(Arc::new(config), db.clone(), adapters);
        Self {
            db,
            mailer,
            cache_store: None,
            files,
            state,
        }
    }

    /// A client with its own cookie jar (one per simulated browser).
    pub fn client(&self) -> Client {
        Client::new(http::router(self.state.clone()))
    }

    /// Inserts an active user with the default test password.
    pub async fn create_user(&self, email: &str, role: Role) -> Uuid {
        let hash = password::hash(&Password::parse(PASSWORD.into()).unwrap())
            .await
            .unwrap();
        sqlx::query_scalar!(
            "INSERT INTO auth.users (email, display_name, role, status, password_hash)
             VALUES ($1, 'Test User', $2, 'active', $3) RETURNING id",
            email,
            role as Role,
            hash,
        )
        .fetch_one(&self.db)
        .await
        .unwrap()
    }

    /// Creates a user and returns a client logged in as them.
    pub async fn logged_in(&self, email: &str, role: Role) -> (Uuid, Client) {
        let id = self.create_user(email, role).await;
        let client = self.client();
        client.login(email, PASSWORD).await.assert_status(200);
        (id, client)
    }

    /// Extracts the token from the last link emailed to `address`.
    pub fn emailed_token(&self, address: &str) -> String {
        let email = self.mailer.last_to(address).expect("no email sent");
        let start = email.text.find("#token=").expect("no token link") + "#token=".len();
        email.text[start..]
            .split_whitespace()
            .next()
            .unwrap()
            .to_owned()
    }

    /// Makes the user's access sessions expire now (refresh tokens stay valid).
    pub async fn expire_access_sessions(&self, user_id: Uuid) {
        sqlx::query!(
            "UPDATE auth.sessions SET created_at = now() - interval '1 hour',
                                 expires_at = now() - interval '1 second'
             WHERE user_id = $1",
            user_id
        )
        .execute(&self.db)
        .await
        .unwrap();
    }

    pub async fn active_sessions(&self, user_id: Uuid) -> i64 {
        sqlx::query_scalar!(
            r#"SELECT count(*) AS "n!" FROM auth.sessions WHERE user_id = $1 AND revoked_at IS NULL"#,
            user_id
        )
        .fetch_one(&self.db)
        .await
        .unwrap()
    }

    /// Audit actions recorded about `user_id` (as target), oldest first.
    pub async fn audit_actions(&self, user_id: Uuid) -> Vec<String> {
        sqlx::query_scalar!(
            r#"SELECT action::text AS "action!" FROM ops.audit_events
               WHERE target_user_id = $1 ORDER BY id"#,
            user_id
        )
        .fetch_all(&self.db)
        .await
        .unwrap()
    }
}
