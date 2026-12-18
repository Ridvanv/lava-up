use sqlx::PgConnection;
use uuid::Uuid;

use super::{Block, MAX_BLOCKS, MAX_DEPTH, parse_markdown, render_markdown};
use crate::error::{AppError, AppResult};

pub async fn load_or_build(
    conn: &mut PgConnection,
    page_id: Uuid,
    version: i32,
    body: &str,
) -> AppResult<Vec<Block>> {
    let row = sqlx::query_file!("queries/docs/blocks/snapshot/load_or_build.sql", page_id)
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(stored) = row
        && stored.version == version
    {
        let blocks: Vec<Block> = serde_json::from_value(stored.blocks)
            .map_err(|_| AppError::BadRequest("stored block snapshot is invalid".into()))?;
        return Ok(blocks);
    }
    let blocks = parse_markdown(body);
    store(conn, page_id, version, &blocks).await?;
    Ok(blocks)
}

pub async fn store(
    conn: &mut PgConnection,
    page_id: Uuid,
    version: i32,
    blocks: &[Block],
) -> AppResult<()> {
    let json = serde_json::to_value(blocks)
        .map_err(|_| AppError::BadRequest("blocks could not be encoded".into()))?;
    sqlx::query_file!(
        "queries/docs/blocks/snapshot/store.sql",
        page_id,
        version,
        json
    )
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Drops the cached block tree of a page (its Markdown changed).
pub async fn delete(conn: &mut PgConnection, page_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query_file!("queries/docs/blocks/snapshot/delete.sql", page_id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

pub fn validate_and_render(blocks: &[Block]) -> AppResult<String> {
    validate_blocks(blocks, 0)?;
    Ok(render_markdown(blocks))
}

fn validate_blocks(blocks: &[Block], depth: usize) -> AppResult<()> {
    if depth > MAX_DEPTH {
        return Err(AppError::field("blocks", "block nesting is too deep"));
    }
    let mut total = 0usize;
    count_blocks(blocks, &mut total)?;
    if total > MAX_BLOCKS {
        return Err(AppError::field("blocks", "too many blocks"));
    }
    for block in blocks {
        validate_block(block, depth)?;
    }
    Ok(())
}

fn count_blocks(blocks: &[Block], total: &mut usize) -> AppResult<()> {
    for b in blocks {
        *total += 1;
        count_blocks(&b.children, total)?;
    }
    Ok(())
}

fn validate_block(block: &Block, depth: usize) -> AppResult<()> {
    use super::BlockType::*;
    match block.block_type {
        Heading => {
            let level = block.attrs.level.unwrap_or(0);
            if !(1..=4).contains(&level) {
                return Err(AppError::field("blocks", "heading level must be 1-4"));
            }
        }
        CodeBlock | Divider | Image | Paragraph | Blockquote | BulletList | OrderedList
        | TaskList | ListItem | TaskItem | Table | TableRow | TableCell => {}
    }
    for child in &block.children {
        validate_block(child, depth + 1)?;
    }
    if depth + 1 > MAX_DEPTH && !block.children.is_empty() {
        return Err(AppError::field("blocks", "block nesting is too deep"));
    }
    Ok(())
}
