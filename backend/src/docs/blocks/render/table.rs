//! GFM tables.

use super::*;

pub(super) fn render_table(block: &Block, out: &mut String) {
    let rows = &block.children;
    if rows.is_empty() {
        return;
    }
    let col_count = rows.iter().map(|r| r.children.len()).max().unwrap_or(0);
    for (ri, row) in rows.iter().enumerate() {
        out.push('|');
        for ci in 0..col_count {
            out.push(' ');
            if let Some(cell) = row.children.get(ci) {
                out.push_str(&render_rich_text(&cell.rich_text));
            }
            out.push_str(" |");
        }
        if ri == 0 {
            out.push('\n');
            out.push('|');
            for _ in 0..col_count {
                out.push_str(" --- |");
            }
        }
        if ri + 1 < rows.len() {
            out.push('\n');
        }
    }
}
