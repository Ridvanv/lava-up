//! Moving a page: the new parent (not its own subtree, within the depth
//! limit) and the place among the new siblings. The subtree's depths follow.

use uuid::Uuid;

use super::{
    DocService,
    page_state::{check_parent, lock_live_page, reload},
    pages::PageMove,
};
use crate::{
    docs::{
        model::Page,
        repository::{self},
        values::DEPTH_LIMIT,
    },
    error::{AppError, AppResult},
    workspaces::model::Viewer,
};

impl DocService {
    /// Moves a live page under another parent (or the top level) and places it
    /// among that parent's children. `422` for a move into its own subtree, a
    /// position that is not among the new siblings, or a depth past the limit.
    pub async fn move_page(&self, viewer: Viewer, id: Uuid, request: PageMove) -> AppResult<Page> {
        let mut transaction = self.db.begin().await?;
        let (doc, page) = lock_live_page(self, &mut transaction, viewer, id).await?;
        let depth = match request.parent_page_id {
            None => 0,
            Some(parent_id) => {
                if repository::tree::is_in_subtree(&mut *transaction, id, parent_id).await? {
                    return Err(AppError::field(
                        "parent_page_id",
                        "must not be the page itself or one of its children",
                    ));
                }
                check_parent(&mut transaction, &doc, parent_id).await?.depth + 1
            }
        };
        let height = repository::tree::height_below(&mut *transaction, id).await?;
        if depth + height > DEPTH_LIMIT {
            return Err(AppError::field(
                "parent_page_id",
                "would nest pages deeper than five levels",
            ));
        }
        let mut order: Vec<Uuid> =
            repository::pages::siblings(&mut *transaction, doc.id, request.parent_page_id)
                .await?
                .into_iter()
                .map(|(sibling, _)| sibling)
                .filter(|sibling| *sibling != id)
                .collect();
        let index = match request.after_page_id {
            None => 0,
            Some(after) => {
                let at = order
                    .iter()
                    .position(|sibling| *sibling == after)
                    .ok_or_else(|| {
                        AppError::field("after_page_id", "must be a sibling under the new parent")
                    })?;
                at + 1
            }
        };
        order.insert(index, id);
        let positions: Vec<i32> = (1..=order.len())
            .map(|position| i32::try_from(position).unwrap_or(i32::MAX))
            .collect();
        repository::tree::move_page(&mut transaction, id, request.parent_page_id, depth).await?;
        repository::tree::set_positions(&mut transaction, &order, &positions).await?;
        let moved = reload(&mut transaction, page.id).await?;
        transaction.commit().await?;
        Ok(moved)
    }
}
