mod enforce;
mod manage;
mod read;

use sqlx::PgPool;

use crate::infra::cache::Cache;

#[derive(Clone)]
pub struct AccessService {
    db: PgPool,
    cache: Cache,
}

impl AccessService {
    pub fn new(db: PgPool, cache: Cache) -> Self {
        Self { db, cache }
    }
}
