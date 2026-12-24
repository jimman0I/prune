//! The list as a file (`startupListTools.startupExport`).
use super::model::Item;
use crate::disk::export::field;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Csv,
    Html,
    Txt,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Format::Csv => "csv",
            Format::Html => "html",
            Format::Txt => "txt",
        }
    }
}

pub struct Words {
    pub title: String,
    /// Name, command, publisher, place, status.
    pub columns: [String; 5],
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn write(items: &[&Item], format: Format, words: &Words, status: impl Fn(&Item) -> String) -> String {
    let rows: Vec<[String; 5]> = items
        .iter()
        .map(|i| {
            [i.name.clone(), i.command.clone(), i.publisher.clone().unwrap_or_default(), i.location.clone(), status(i)]
        })
        .collect();
    let line = |cells: &[String; 5]| cells.iter().map(|c| field(c)).collect::<Vec<_>>().join(",");
    match format {
        Format::Csv => {
            let lines: Vec<String> = std::iter::once(&words.columns).chain(&rows).map(line).collect();
            format!("\u{feff}{}\r\n", lines.join("\r\n"))
        }
        Format::Html => {
            let cells = |tag: &str, row: &[String; 5]| {
                let inner: String = row.iter().map(|c| format!("<{tag}>{}</{tag}>", escape(c))).collect();
                format!("<tr>{inner}</tr>")
            };
            let (title, head) = (escape(&words.title), cells("th", &words.columns));
            let body = rows.iter().map(|r| cells("td", r)).collect::<Vec<_>>().join("\n");
            format!(
                "<!doctype html>\n<html><head><meta charset=\"utf-8\"><title>{title}</title>\n<style>body{{font:13px system-ui,sans-serif;margin:24px}}table{{border-collapse:collapse;width:100%}}th,td{{border:1px solid #ccc;padding:4px 8px;text-align:left;vertical-align:top}}th{{background:#f3f3f3}}td:nth-child(2){{font-family:Consolas,monospace;word-break:break-all}}</style>\n</head><body><h1>{title}</h1>\n<table>\n{head}\n{body}\n</table></body></html>\n"
            )
        }
        Format::Txt => {
            let block = |row: &[String; 5]| {
                let rest = (1..5).map(|i| format!("  {}: {}", words.columns[i], row[i]));
                std::iter::once(row[0].clone()).chain(rest).collect::<Vec<_>>().join("\r\n")
            };
            format!("{}\r\n", rows.iter().map(block).collect::<Vec<_>>().join("\r\n\r\n"))
        }
    }
}
