//! GFM tables.

use super::*;

pub(super) fn serialize_table<T: ReadTxn>(txn: &T, el: &XmlElementRef, out: &mut String) {
    let rows: Vec<_> = el
        .children(txn)
        .filter_map(|c| match c {
            XmlOut::Element(e) => Some(e),
            _ => None,
        })
        .collect();
    if rows.is_empty() {
        return;
    }
    let col_count = rows
        .iter()
        .map(|r| r.children(txn).count())
        .max()
        .unwrap_or(0);
    for (ri, row) in rows.iter().enumerate() {
        out.push('|');
        let cells: Vec<_> = row.children(txn).collect();
        for ci in 0..col_count {
            out.push(' ');
            if let Some(XmlOut::Element(cell)) = cells.get(ci) {
                let mut cell_out = String::new();
                serialize_inline_children(txn, cell, &mut cell_out);
                out.push_str(&cell_out.replace('|', "\\|").replace('\n', " "));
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
