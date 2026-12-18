mod instantiate;
mod manage;

use sqlx::PgPool;

#[derive(Clone)]
pub struct TemplateService {
    db: PgPool,
}

impl TemplateService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}
