//! The storage report: one summary of the disk, and the page or text a person
//! can share. It only reads, and the page fetches nothing.
use crate::clean::cancel::Cancel;
use crate::clean::scheduler::Found;
use crate::disk::exclude::Exclusions;
use crate::disk::{biggest, walk};
use crate::storage_watch::{DriveSize, History, compare};

/// How many of the biggest folders are listed.
const BIGGEST: usize = 15;
const GREW: usize = 10;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    pub day: i64,
    pub drives: Vec<(String, DriveSize)>,
    /// The drive or folder the biggest folders are under.
    pub root: String,
    pub biggest: Vec<(String, u64)>,
    /// The day growth is counted from; `None` when nothing has been noted twice.
    pub since: Option<i64>,
    /// Folder, size then, size now.
    pub grew: Vec<(String, u64, u64)>,
    /// What a clean would tick by itself holds, and in how many places.
    pub safe_bytes: u64,
    pub safe_places: usize,
}

/// Reads the folders under `root` and puts the report together. The error is
/// for the person. The day and the drives are the caller's to fill in.
pub fn gather(
    root: &str,
    exclusions: &Exclusions,
    cancel: &Cancel,
    history: &History,
    found: &[Found],
) -> Result<Report, String> {
    let walked = walk::scan_folder(root, exclusions, cancel, &mut |_| {})?;
    let biggest = biggest::folders(&walked.tree, root, BIGGEST).into_iter().map(|f| (f.path, f.size)).collect();
    let mut report = Report { root: root.to_owned(), biggest, ..Report::default() };
    if let Some((latest, before)) = history.samples.split_last()
        && let Some(from) = before.iter().find(|s| s.day >= latest.day - 7).or(before.last())
    {
        report.since = Some(from.day);
        let grew = compare(history, from.day, latest.day).into_iter().filter(|c| c.after > c.before);
        report.grew = grew.take(GREW).map(|c| (c.folder, c.before, c.after)).collect();
    }
    let safe = found.iter().filter(|f| f.recommended && !f.confirm_every_time && f.present);
    for size in safe.filter_map(|f| f.size_bytes).filter(|s| *s > 0) {
        report.safe_bytes += size;
        report.safe_places += 1;
    }
    Ok(report)
}

/// `path` without the person's name: the home folder becomes `%USERPROFILE%`,
/// and a folder named after them elsewhere becomes `***`.
pub fn hide_name(path: &str, home: Option<&str>) -> String {
    let Some(home) = home.map(|h| h.trim_end_matches('\\')).filter(|h| !h.is_empty()) else {
        return path.to_owned();
    };
    let name = home.rsplit('\\').next().unwrap_or_default().to_lowercase();
    let lower = path.to_lowercase();
    let under = lower.strip_prefix(&home.to_lowercase()).is_some_and(|rest| rest.is_empty() || rest.starts_with('\\'));
    let (start, rest) = if under { ("%USERPROFILE%", path.get(home.len()..).unwrap_or_default()) } else { ("", path) };
    let parts: Vec<&str> = rest.split('\\').map(|p| if p.to_lowercase() == name { "***" } else { p }).collect();
    format!("{start}{}", parts.join("\\"))
}

/// What is shared: a title and titled lists of lines, already worded.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Page {
    pub title: String,
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Section {
    pub title: String,
    pub rows: Vec<String>,
}

fn escape(words: &str) -> String {
    words.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

const STYLE: &str = "body{font:15px/1.5 system-ui,sans-serif;max-width:46rem;margin:2rem auto;padding:0 1rem;\
color:#1a1a1a;background:#fff}h1{font-size:1.6rem}h2{font-size:1rem;margin-top:2rem}ul{padding:0}\
li{list-style:none;padding:.35rem 0;border-bottom:1px solid #e4e4e4;overflow-wrap:anywhere}\
@media(prefers-color-scheme:dark){body{color:#eee;background:#141414}li{border-color:#333}}";

/// One file: no script, nothing fetched.
pub fn html(page: &Page) -> String {
    let mut out = format!(
        "<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{0}</title>\
<style>{STYLE}</style></head><body>\n<h1>{0}</h1>\n",
        escape(&page.title)
    );
    for section in &page.sections {
        out.push_str(&format!("<h2>{}</h2>\n<ul>\n", escape(&section.title)));
        for row in &section.rows {
            out.push_str(&format!("<li dir=\"auto\">{}</li>\n", escape(row)));
        }
        out.push_str("</ul>\n");
    }
    out.push_str("</body></html>\n");
    out
}

/// The same lines, to paste.
pub fn text(page: &Page) -> String {
    let mut out = format!("{}\r\n", page.title);
    for section in &page.sections {
        out.push_str(&format!("\r\n{}\r\n", section.title));
        for row in &section.rows {
            out.push_str(&format!("  {row}\r\n"));
        }
    }
    out
}
