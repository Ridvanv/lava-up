mod items;
mod lists;

use sqlx::PgPool;

#[derive(Clone)]
pub struct TodoListService {
    db: PgPool,
}

impl TodoListService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}
