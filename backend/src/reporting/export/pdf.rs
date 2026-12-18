//! Minimal PDF 1.4 writer, no external PDF dependency. It renders a plain text
//! report; the JSON/XLSX exports remain the richer machine-readable forms.

use crate::reporting::model::Overview;

pub fn document(overview: &Overview) -> Result<Vec<u8>, String> {
    let mut lines = Vec::new();
    lines.push("Lava Up Overview Report".to_string());
    lines.push(String::new());
    let p = &overview.progress;
    lines.push(format!(
        "Tasks: {} completed, {} active, {} not started, {} cancelled",
        p.tasks.completed, p.tasks.active, p.tasks.not_started, p.tasks.cancelled
    ));
    lines.push(format!(
        "Points: {} completed, {} active, {} not started, {} cancelled",
        p.points.completed, p.points.active, p.points.not_started, p.points.cancelled
    ));
    lines.push(format!(
        "Total tasks: {} | Unassigned: {}",
        overview.total_tasks, overview.unassigned_tasks
    ));
    lines.push(format!(
        "Estimate minutes: {} | Spent seconds: {}",
        overview.time.estimate_minutes, overview.time.spent_seconds
    ));
    lines.push(String::new());
    lines.push("Time by user".to_string());
    for u in &overview.time.by_user {
        lines.push(format!("  {}: {}s", u.user_name, u.seconds));
    }
    lines.push(String::new());
    lines.push("Number fields".to_string());
    for f in &overview.fields.numbers {
        lines.push(format!(
            "  {}: sum={} avg={} count={}",
            f.name, f.sum, f.average, f.value_count
        ));
    }
    lines.push(String::new());
    lines.push("Dropdown options".to_string());
    for o in &overview.fields.dropdowns {
        lines.push(format!(
            "  {} / {}: {}",
            o.field_name, o.option_name, o.count
        ));
    }
    lines.push(String::new());
    lines.push("Sprint history".to_string());
    for s in &overview.sprint_history {
        lines.push(format!(
            "  {} ({}): completed {}",
            s.name, s.end_date, s.completion.completed_tasks
        ));
    }
    Ok(render_text_pdf(&lines))
}

fn escape_pdf_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            '\n' | '\r' | '\t' => out.push(' '),
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            _ => out.push('?'),
        }
    }
    out
}

fn render_text_pdf(lines: &[String]) -> Vec<u8> {
    let mut content = String::from("BT\n/F1 11 Tf\n50 800 Td\n14 TL\n");
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            content.push_str("T*\n");
        }
        content.push('(');
        content.push_str(&escape_pdf_text(line));
        content.push_str(") Tj\n");
    }
    content.push_str("ET\n");

    let objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_vec(),
        format!("<< /Length {} >>\nstream\n{}endstream", content.len(), content).into_bytes(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec(),
    ];

    let mut pdf = Vec::new();
    pdf.extend_from_slice(b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n");
    let mut offsets = Vec::with_capacity(objects.len() + 1);
    offsets.push(0usize);
    for (idx, obj) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n", idx + 1).as_bytes());
        pdf.extend_from_slice(obj);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref_offset = pdf.len();
    pdf.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for off in offsets.iter().skip(1) {
        pdf.extend_from_slice(format!("{:010} 00000 n \n", off).as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            objects.len() + 1,
            xref_offset
        )
        .as_bytes(),
    );
    pdf
}
