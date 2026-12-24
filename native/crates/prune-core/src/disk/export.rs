//! A folder's list as a spreadsheet file (3.x `lib/exportCsv.js`).
use super::paths::join;
use super::view::Row;
use crate::monitor::tracefile::iso8601;

const COLUMNS: &str = "path,size,allocated,files,folders,modified";

/// Quoted where it has to be. A name that starts like a formula gets an
/// apostrophe: a file called `=cmd()` must not run in someone's spreadsheet.
pub fn field(text: &str) -> String {
    let formula = text.starts_with(['=', '+', '-', '@', '\t', '\r']);
    let text = if formula { format!("'{text}") } else { text.to_owned() };
    if text.contains([',', '"', '\r', '\n']) { format!("\"{}\"", text.replace('"', "\"\"")) } else { text }
}

/// `name` words the rows that have no name of their own.
pub fn csv(folder: &str, rows: &[Row], name: impl Fn(&Row) -> String) -> String {
    let number = |n: Option<u64>| n.map(|n| n.to_string()).unwrap_or_default();
    // The mark spreadsheets need to read it as UTF-8.
    let mut out = format!("\u{feff}{COLUMNS}\r\n");
    for row in rows {
        let label = if row.is_entry() { join(folder, &row.name) } else { name(row) };
        let modified = row.modified.and_then(|m| u64::try_from(m).ok()).map(iso8601).unwrap_or_default();
        out.push_str(&format!(
            "{},{},{},{},{},{modified}\r\n",
            field(&label),
            row.size,
            number(row.allocated),
            number(row.counts.map(|c| c.files)),
            number(row.counts.map(|c| c.folders)),
        ));
    }
    out
}

/// `prune-Games-2026-12-24.csv`.
pub fn file_name(path: &str, extension: &str, now_ms: u64) -> String {
    let last = path.split(['\\', '/']).rfind(|p| !p.is_empty()).unwrap_or("");
    let last = last.strip_suffix(':').unwrap_or(last);
    let label = if last.is_empty() { "diskmap" } else { last };
    let label = label.replace(|c: char| u32::from(c) < 0x20 || r#"<>:"/\|?*"#.contains(c), "_");
    format!("prune-{label}-{}.{extension}", &iso8601(now_ms)[..10])
}
