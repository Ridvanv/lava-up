//! User administration use cases.

mod invitations;

use std::{sync::Arc, time::Duration};

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{TokenPurpose, User},
    repository::{self, UserFilter},
};
use crate::{
    db,
    error::AppResult,
    infra::{mailer::Mailer, token},
    pagination::PageRequest,
};

pub use invitations::{Invitation, InviteUser};

pub const ACTIVATION_TOKEN_TTL: Duration = Duration::from_secs(72 * 3600);
pub const PASSWORD_RESET_TOKEN_TTL: Duration = Duration::from_secs(30 * 60);

#[derive(Clone)]
pub struct UserService {
    db: PgPool,
    mailer: Arc<dyn Mailer>,
    public_url: Arc<str>,
}

impl UserService {
    pub fn new(db: PgPool, mailer: Arc<dyn Mailer>, public_url: &str) -> Self {
        Self {
            db,
            mailer,
            public_url: public_url.into(),
        }
    }

    pub async fn find(&self, id: Uuid) -> AppResult<Option<User>> {
        Ok(repository::find_by_id(&self.db, id).await?)
    }

    /// Up to `page.fetch_limit()` users; see [`crate::pagination::Paginated::from_rows`].
    pub async fn list(&self, filter: &UserFilter, page: PageRequest) -> AppResult<Vec<User>> {
        Ok(repository::list(&self.db, filter, page).await?)
    }

    /// Link to a page of the web app that receives a token in the URL fragment.
    /// Fragments are never sent to servers, so the token stays out of access logs.
    pub fn link(&self, page: &str, token: &str) -> String {
        format!("{}/{page}#token={token}", self.public_url)
    }
}

/// Creates a single-use token for `user_id` (replacing older unused ones) and
/// returns the plaintext token to put in a link.
pub async fn issue_token(
    connection: &mut PgConnection,
    user_id: Uuid,
    purpose: TokenPurpose,
    valid_for: Duration,
) -> AppResult<String> {
    let generated = token::generate()?;
    repository::insert_token(
        connection,
        user_id,
        purpose,
        &generated.hash,
        db::interval(valid_for),
    )
    .await?;
    Ok(generated.token)
}
