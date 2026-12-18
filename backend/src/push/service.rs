use std::sync::{Arc, RwLock};

use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    config::PushConfig,
    error::{AppError, AppResult},
    integrations::fcm::FcmProvider,
    live::model::Notification,
};

use super::{PushDevice, PushPlatform, PushPreference, delivery, repository};

/// Longest provider token accepted (FCM tokens are well below this).
const MAX_TOKEN_CHARS: usize = 4096;
/// Longest `app_id` / `device_name`.
const MAX_LABEL_CHARS: usize = 255;
/// Active devices one account may register; bounds rows a single user can create.
pub const MAX_ACTIVE_DEVICES: i64 = 20;

#[derive(Clone)]
pub struct PushService {
    db: PgPool,
    /// Shared by every clone, so saving FCM in settings takes effect without a restart.
    runtime: Arc<RwLock<Runtime>>,
}

#[derive(Clone, Default)]
struct Runtime {
    provider: Option<Arc<FcmProvider>>,
    enabled: bool,
}

impl PushService {
    pub fn new(db: PgPool, config: &PushConfig) -> Self {
        let provider = match (
            config.is_configured(),
            config.service_account_file.as_ref(),
            config.project_id.clone(),
        ) {
            (true, Some(path), Some(project_id)) => {
                match FcmProvider::from_file(path, project_id) {
                    Ok(provider) => Some(Arc::new(provider)),
                    Err(error) => {
                        tracing::error!(error = %error, "push provider init failed; push disabled");
                        None
                    }
                }
            }
            _ => None,
        };
        Self::with_provider(db, provider, config.enabled)
    }

    /// A service with an explicit provider; tests point it at a mock FCM server.
    pub fn with_provider(db: PgPool, provider: Option<Arc<FcmProvider>>, enabled: bool) -> Self {
        Self {
            db,
            runtime: Arc::new(RwLock::new(Runtime { provider, enabled })),
        }
    }

    /// Replaces the provider for every clone of this service (settings saved or cleared).
    pub fn apply(&self, provider: Option<Arc<FcmProvider>>, enabled: bool) {
        let mut runtime = self
            .runtime
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *runtime = Runtime { provider, enabled };
    }

    fn runtime(&self) -> Runtime {
        self.runtime
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// The provider when push is switched on.
    fn active(&self) -> Option<Arc<FcmProvider>> {
        let runtime = self.runtime();
        runtime.provider.filter(|_| runtime.enabled)
    }

    pub fn is_enabled(&self) -> bool {
        self.active().is_some()
    }

    pub async fn list_devices(&self, user_id: Uuid) -> AppResult<Vec<PushDevice>> {
        Ok(repository::list_devices(&self.db, user_id).await?)
    }

    pub async fn register_device(
        &self,
        user_id: Uuid,
        platform: PushPlatform,
        token: String,
        app_id: Option<String>,
        device_name: Option<String>,
    ) -> AppResult<PushDevice> {
        let token = token.trim();
        if token.is_empty() || token.chars().count() > MAX_TOKEN_CHARS {
            return Err(AppError::field("token", "token must be 1..=4096 chars"));
        }
        check_label("app_id", app_id.as_deref())?;
        check_label("device_name", device_name.as_deref())?;
        let others = repository::count_other_active_devices(&self.db, user_id, token).await?;
        if others >= MAX_ACTIVE_DEVICES {
            return Err(AppError::conflict(
                "An account can have at most 20 active push devices.",
            ));
        }
        Ok(repository::upsert_device(
            &self.db,
            user_id,
            platform,
            token,
            app_id.as_deref(),
            device_name.as_deref(),
        )
        .await?)
    }

    pub async fn unregister_device(&self, user_id: Uuid, id: Uuid) -> AppResult<bool> {
        Ok(repository::unregister_device(&self.db, user_id, id).await?)
    }

    pub async fn get_preference(&self, user_id: Uuid) -> AppResult<PushPreference> {
        Ok(repository::get_preference(&self.db, user_id).await?)
    }

    pub async fn set_preference(
        &self,
        user_id: Uuid,
        push_enabled: bool,
    ) -> AppResult<PushPreference> {
        Ok(repository::set_preference(&self.db, user_id, push_enabled).await?)
    }

    pub async fn invalidate_all_for_user(&self, user_id: Uuid) -> AppResult<u64> {
        Ok(repository::invalidate_all_for_user(&self.db, user_id).await?)
    }

    /// Best-effort and detached: never fails or delays the caller, which has
    /// already committed the notification. Only high-value kinds are pushed.
    pub fn spawn_delivery(&self, notification: Notification) {
        if !delivery::is_high_value(notification.kind) {
            return;
        }
        let Some(provider) = self.active() else {
            return;
        };
        let db = self.db.clone();
        tokio::spawn(async move {
            if let Err(error) = delivery::deliver(&db, &provider, &notification).await {
                tracing::warn!(error = %error, "push delivery task failed");
            }
        });
    }

    /// Delivers in the caller's task; used by tests to await the outcome.
    pub async fn deliver_now(&self, notification: &Notification) -> anyhow::Result<()> {
        match self.active() {
            Some(provider) if delivery::is_high_value(notification.kind) => {
                delivery::deliver(&self.db, &provider, notification).await
            }
            _ => Ok(()),
        }
    }
}

fn check_label(field: &'static str, value: Option<&str>) -> AppResult<()> {
    match value {
        Some(text) if text.chars().count() > MAX_LABEL_CHARS => {
            Err(AppError::field(field, "too long"))
        }
        _ => Ok(()),
    }
}
