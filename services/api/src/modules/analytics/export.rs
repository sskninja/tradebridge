/// Neutralizes spreadsheet formula injection (=, +, -, @, tab, CR) and quotes CSV cells.
pub fn sanitize_csv_cell(raw: &str) -> String {
    let trimmed = raw.replace('\r', " ").replace('\n', " ");
    let first = trimmed.chars().next();
    let safe = match first {
        Some('=' | '+' | '-' | '@' | '\t') => format!("'{trimmed}"),
        _ => trimmed,
    };
    if safe.contains(',') || safe.contains('"') {
        format!("\"{}\"", safe.replace('"', "\"\""))
    } else {
        safe
    }
}

pub fn render_csv(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    let header_line: Vec<String> = headers.iter().map(|h| sanitize_csv_cell(h)).collect();
    out.push_str(&header_line.join(","));
    out.push('\n');

    for row in rows {
        let cells: Vec<String> = row.iter().map(|c| sanitize_csv_cell(c)).collect();
        out.push_str(&cells.join(","));
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_neutralizes_formula_injection() {
        assert_eq!(sanitize_csv_cell("=CMD()"), "'=CMD()");
        assert_eq!(sanitize_csv_cell("+1+1"), "'+1+1");
        assert_eq!(sanitize_csv_cell("-2+3"), "'-2+3");
        assert_eq!(sanitize_csv_cell("@SUM(A1)"), "'@SUM(A1)");
        assert_eq!(sanitize_csv_cell("Cotton, 100%"), "\"Cotton, 100%\"");
    }

    #[test]
    fn render_csv_preserves_headers_and_rows() {
        let csv = render_csv(
            &["Reference", "Currency", "Amount"],
            &[vec!["PO-01".into(), "EUR".into(), "1200.00".into()]],
        );
        assert_eq!(csv, "Reference,Currency,Amount\nPO-01,EUR,1200.00\n");
    }
}
