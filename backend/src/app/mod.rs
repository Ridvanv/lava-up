//! Application lifecycle: start up, serve, shut down cleanly.

mod scheduler;
mod shutdown;

use std::{net::SocketAddr, sync::Arc, time::Duration};

use anyhow::Context;
use sqlx::PgPool;
use tokio::net::TcpListener;
use tokio_util::{sync::CancellationToken, task::TaskTracker};

use crate::{
    auth::password,
    config::Config,
    db, http,
    infra::{
        cache::{Cache, RedisCacheStore},
        mailer::SmtpMailer,
        rate_limit::{RateLimiter, RedisRateLimiter},
        redis::Redis,
        storage::S3FileStore,
    },
    jobs, live, maintenance,
    state::{Adapters, AppState},
};

/// How long shutdown waits for background work (e.g. queued emails) to finish.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(10);
/// Prefix of every Redis key this application writes.
const REDIS_NAMESPACE: &str = "lavaup";

pub struct App {
    pub state: AppState,
    db: PgPool,
    rate_limiter: Arc<dyn RateLimiter>,
    /// Every background task is spawned here, so shutdown can wait for all of them.
    tasks: TaskTracker,
    shutdown: CancellationToken,
}

impl App {
    /// Connects to the database, applies migrations and wires all services.
    pub async fn start(config: Arc<Config>) -> anyhow::Result<Self> {
        tokio::task::spawn_blocking(password::warm_up)
            .await?
            .context("password hasher self-check failed")?;

        let db = db::connect(&config)
            .await
            .context("failed to connect to the database")?;
        db::MIGRATOR
            .run(&db)
            .await
            .context("failed to run database migrations")?;
        tracing::info!("database migrations applied");

        let tasks = TaskTracker::new();
        let shutdown = CancellationToken::new();
        let redis = Redis::connect(&config.redis_url).context("invalid REDIS_URL")?;
        let cache = Cache::new(
            Arc::new(RedisCacheStore::new(redis.clone())),
            REDIS_NAMESPACE,
        );
        if cache.is_available().await {
            tracing::info!("redis connected");
        } else {
            tracing::warn!("redis unavailable at startup; running without cache until it is back");
        }
        let rate_limiter: Arc<dyn RateLimiter> =
            Arc::new(RedisRateLimiter::new(redis, REDIS_NAMESPACE));
        let mailer = Arc::new(SmtpMailer::new(&config.smtp, tasks.clone())?);

        let files =
            Arc::new(S3FileStore::new(&config.storage).context("invalid file storage settings")?);
        if !config.is_production() {
            // Like Redis, storage may come up later; uploads fail with 503 until then.
            if let Err(error) = files.ensure_bucket().await {
                tracing::warn!(%error, "file storage unavailable at startup");
            }
        }
        let adapters = Adapters {
            mailer,
            rate_limiter: rate_limiter.clone(),
            cache,
            files,
        };
        let state = AppState::new(config, db.clone(), adapters);
        // FCM saved in settings wins over the environment; a bad stored value leaves env push.
        if let Err(error) = state.settings.reload_push().await {
            tracing::error!(%error, "could not load FCM settings; using the environment");
        }
        if let Some(admin) = &state.config.dev_admin {
            state
                .auth
                .ensure_dev_admin(admin)
                .await
                .context("failed to create the development admin")?;
        }

        Ok(Self {
            state,
            db,
            rate_limiter,
            tasks,
            shutdown,
        })
    }

    /// Serves HTTP until Ctrl+C or SIGTERM, running the cleanup job alongside.
    pub async fn serve(&self) -> anyhow::Result<()> {
        maintenance::spawn(
            &self.tasks,
            self.shutdown.clone(),
            self.db.clone(),
            self.rate_limiter.clone(),
        );
        // The first scan covers work due on the current local day; later ticks
        // cover a server that stays up across local midnights.
        if let Err(error) = self.state.automations.seed_due_date_jobs().await {
            tracing::error!(error = %error, "could not seed due-date jobs");
        }
        let scheduler = self.state.automations.clone();
        let scheduler_shutdown = self.shutdown.clone();
        self.tasks.spawn(async move {
            let mut ticker = tokio::time::interval(Duration::from_secs(3600));
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                tokio::select! {
                    () = scheduler_shutdown.cancelled() => break,
                    _ = ticker.tick() => {}
                }
                if let Err(error) = scheduler.seed_due_date_jobs().await {
                    tracing::error!(error = %error, "due-date scan scheduling failed");
                }
            }
        });
        jobs::spawn(
            &self.tasks,
            self.shutdown.clone(),
            self.db.clone(),
            Arc::new(
                live::LiveJobs::with_all(
                    Arc::new(self.state.recurrence.clone()),
                    self.state.notifications.clone(),
                    Arc::new(self.state.automations.clone()),
                    Arc::new(crate::docs::realtime::DocSyncJobs::new(
                        self.state.db.clone(),
                        self.state.docs.clone(),
                    )),
                )
                .with_backup(Arc::new(
                    crate::backup::jobs::OneDriveBackupJobHandler::new(
                        self.state.db.clone(),
                        self.state.onedrive_backup.clone(),
                    ),
                )),
            ),
        );
        self.spawn_onedrive_backup_scheduler();

        let config = &self.state.config;
        let addr = SocketAddr::new(config.host, config.port);
        let listener = TcpListener::bind(addr)
            .await
            .with_context(|| format!("failed to bind {addr}"))?;
        tracing::info!(%addr, "listening");

        let app = http::router(self.state.clone());
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(shutdown::signal())
        .await
        .context("server error")
    }

    /// Stops background tasks, waits for in-flight work, then closes the pool.
    pub async fn shutdown(self) {
        self.shutdown.cancel();
        self.tasks.close();
        if tokio::time::timeout(SHUTDOWN_GRACE, self.tasks.wait())
            .await
            .is_err()
        {
            tracing::warn!(
                pending = self.tasks.len(),
                "background tasks did not finish in time"
            );
        }
        self.db.close().await;
        tracing::info!("shut down cleanly");
    }
}
