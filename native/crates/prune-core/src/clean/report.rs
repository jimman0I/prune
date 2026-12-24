//! What an unattended clean leaves behind for the app to read (3.x
//! `services/scheduledCleanReport.js`): a short list of runs beside the
//! settings, written by the command line, and a counter the app keeps so what
//! each run freed is added to the lifetime total exactly once.
use std::io;
use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;
use serde_json::{Value, json};

use super::guards::Removal;
use crate::data_dirs;

pub const MAX_RUNS: usize = 30;
const MAX_ERRORS: usize = 10;
const MAX_ERROR_LENGTH: usize = 300;
/// Thirty short runs are far smaller than this.
const MAX_FILE_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RunError {
    pub id: String,
    pub error: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    /// When it finished, in milliseconds since 1970; also when it happened.
    pub id: u64,
    pub at: u64,
    pub started_at: u64,
    /// `quarantine` or `delete`.
    pub mode: String,
    pub ok: bool,
    pub rules_run: u64,
    pub rules_cleaned: u64,
    pub rules_failed: u64,
    pub freed_bytes: u64,
    pub moved_bytes: u64,
    pub skipped_count: u64,
    pub errors: Vec<RunError>,
}

/// What one rule did, as the run is summed from.
#[derive(Debug, Clone, Default)]
pub struct Row {
    pub id: String,
    pub freed_bytes: u64,
    pub moved_bytes: u64,
    pub skipped_count: u64,
    pub error: Option<String>,
}

fn cut(text: &str, most: usize) -> String {
    text.chars().take(most).collect()
}

fn mode(removal: Removal) -> String {
    match removal {
        Removal::Delete => "delete",
        Removal::Quarantine => "quarantine",
    }
    .into()
}

pub fn build_run(started_at: u64, finished_at: u64, removal: Removal, rows: &[Row]) -> Run {
    let failed = rows.iter().filter(|r| r.error.is_some()).count() as u64;
    Run {
        id: finished_at,
        at: finished_at,
        started_at,
        mode: mode(removal),
        ok: failed == 0,
        rules_run: rows.len() as u64,
        rules_cleaned: rows.iter().filter(|r| r.error.is_none() && (r.freed_bytes > 0 || r.moved_bytes > 0)).count()
            as u64,
        rules_failed: failed,
        freed_bytes: rows.iter().map(|r| r.freed_bytes).sum(),
        moved_bytes: rows.iter().map(|r| r.moved_bytes).sum(),
        skipped_count: rows.iter().map(|r| r.skipped_count).sum(),
        errors: rows
            .iter()
            .filter_map(|r| {
                let error = cut(r.error.as_deref()?, MAX_ERROR_LENGTH);
                Some(RunError { id: r.id.clone(), error })
            })
            .take(MAX_ERRORS)
            .collect(),
    }
}

fn whole(value: &Value) -> u64 {
    value.as_f64().filter(|n| n.is_finite() && *n > 0.0).map_or(0, |n| n as u64)
}

/// A stored entry, or `None` for anything that is not a run.
fn read_run(raw: &Value) -> Option<Run> {
    let id = whole(&raw["id"]);
    if id == 0 {
        return None;
    }
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let errors: Vec<RunError> = raw["errors"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e.is_object())
        .take(MAX_ERRORS)
        .map(|e| RunError { id: cut(&text(&e["id"]), 80), error: cut(&text(&e["error"]), MAX_ERROR_LENGTH) })
        .collect();
    let or_id = |v: &Value| Some(whole(v)).filter(|n| *n > 0).unwrap_or(id);
    Some(Run {
        id,
        at: or_id(&raw["at"]),
        started_at: or_id(&raw["startedAt"]),
        mode: mode(if raw["mode"] == "delete" { Removal::Delete } else { Removal::Quarantine }),
        ok: raw["ok"] != false && errors.is_empty() && whole(&raw["rulesFailed"]) == 0,
        rules_run: whole(&raw["rulesRun"]),
        rules_cleaned: whole(&raw["rulesCleaned"]),
        rules_failed: whole(&raw["rulesFailed"]),
        freed_bytes: whole(&raw["freedBytes"]),
        moved_bytes: whole(&raw["movedBytes"]),
        skipped_count: whole(&raw["skippedCount"]),
        errors,
    })
}

fn read_json(path: &Path) -> Value {
    if std::fs::metadata(path).map_or(true, |m| m.len() > MAX_FILE_BYTES) {
        return Value::Null;
    }
    std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)
}

fn write_json(path: &Path, value: &Value) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(format!(".{}.tmp", std::process::id()));
    let tmp = std::path::PathBuf::from(tmp);
    let done = std::fs::write(&tmp, value.to_string()).and_then(|()| std::fs::rename(&tmp, path));
    if done.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    done
}

/// The stored runs, oldest first. A missing or damaged file is no runs.
pub fn read_runs_in(path: &Path) -> Vec<Run> {
    let mut runs: Vec<Run> = read_json(path)["runs"].as_array().into_iter().flatten().filter_map(read_run).collect();
    runs.sort_by_key(|r| r.id);
    runs
}

pub fn latest_run_in(path: &Path) -> Option<Run> {
    read_runs_in(path).pop()
}

pub fn append_run_in(path: &Path, run: &Run) -> io::Result<()> {
    let mut runs = read_runs_in(path);
    if run.id > 0 {
        runs.push(run.clone());
    }
    let from = runs.len().saturating_sub(MAX_RUNS);
    write_json(path, &json!({ "version": 1, "runs": &runs[from..] }))
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ingested {
    pub counted_bytes: u64,
    pub runs: usize,
}

/// Two checks at once must not both count a run.
static INGEST: Mutex<()> = Mutex::new(());

/// Adds what each run not yet counted freed (never what it only moved) to the
/// total, through `record`. The counter is written first, so a crash between the
/// two loses a figure rather than doubling it.
pub fn ingest_in(report: &Path, counted: &Path, record: &mut dyn FnMut(u64)) -> Ingested {
    let _one = INGEST.lock().unwrap_or_else(|e| e.into_inner());
    let through = whole(&read_json(counted)["through"]);
    let fresh: Vec<Run> = read_runs_in(report).into_iter().filter(|r| r.id > through).collect();
    let Some(last) = fresh.last() else { return Ingested::default() };
    let bytes: u64 = fresh.iter().map(|r| r.freed_bytes).sum();
    if write_json(counted, &json!({ "version": 1, "through": last.id })).is_err() {
        return Ingested::default();
    }
    if bytes > 0 {
        record(bytes);
    }
    Ingested { counted_bytes: bytes, runs: fresh.len() }
}

pub fn write_run(run: &Run) -> io::Result<()> {
    append_run_in(&data_dirs::scheduled_clean_report_file(), run)
}

pub fn latest_run() -> Option<Run> {
    latest_run_in(&data_dirs::scheduled_clean_report_file())
}

/// [`ingest_in`] with this machine's files and lifetime total.
pub fn ingest(now_ms: u64) -> Ingested {
    ingest_in(&data_dirs::scheduled_clean_report_file(), &data_dirs::scheduled_clean_counted_file(), &mut |bytes| {
        crate::stats::record_freed_in(&data_dirs::stats_file(), bytes, now_ms);
    })
}
