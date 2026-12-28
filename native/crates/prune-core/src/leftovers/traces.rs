//! What an install trace recorded that is still on the machine
//! (`installTraces.loadTraceFindings`).
//!
//! The install monitor (2c) writes `install-traces\<id>.json`; a 3.x user
//! may already have some. The installer's own record is the strongest
//! evidence there is, so the scan rates these certain, unless the trace was
//! imported from a file (`importedAt`), which is not this PC's installer
//! speaking.
use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use super::model::{FileItem, RegistryItem, ServiceItem, TaskItem};
use super::registry::key_exists;
use super::tasks::list_tasks;
use crate::programs::walk::measure_directory;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TraceFindings {
    pub files: Vec<FileItem>,
    pub registry: Vec<RegistryItem>,
    pub tasks: Vec<TaskItem>,
    pub services: Vec<ServiceItem>,
    /// From a trace file, not a monitored install on this PC.
    pub imported: bool,
}

/// `[a-f0-9]{16}`: the only ids a trace file may have (`isTraceId`).
pub fn is_trace_id(id: &str) -> bool {
    id.len() == 16 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn str_of<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str)
}

/// Whether a path is in Prune's own data: 4.0.1 and older could record what
/// Prune wrote while it watched an install.
fn is_prunes_own(path: &str) -> bool {
    let path = format!("{}\\", path.replace('/', "\\").to_lowercase());
    [r"\appdata\roaming\prune\", r"\appdata\local\prune\"].iter().any(|own| path.contains(own))
}

/// The files that still exist (a folder measured again, a file at its
/// recorded size), the keys and values still there, the tasks still
/// registered, and the services as recorded. `None` when the file cannot be
/// read as a trace.
pub fn load_trace_findings(trace_file: &Path) -> Option<TraceFindings> {
    let trace: Value = serde_json::from_str(&std::fs::read_to_string(trace_file).ok()?).ok()?;
    let mut out =
        TraceFindings { imported: trace.get("importedAt").is_some_and(Value::is_number), ..TraceFindings::default() };

    for entry in trace.get("files").and_then(Value::as_array).into_iter().flatten() {
        let Some(path) = str_of(entry, "path") else { continue };
        if is_prunes_own(path) || !Path::new(path).exists() {
            continue;
        }
        let size_bytes = if entry.get("isDirectory").and_then(Value::as_bool) == Some(true) {
            measure_directory(path, 200_000, Duration::from_millis(8000))
        } else {
            entry.get("sizeBytes").and_then(Value::as_u64).unwrap_or(0)
        };
        out.files.push(FileItem { path: path.to_owned(), size_bytes, ..FileItem::default() });
    }

    for entry in trace.get("registry").and_then(Value::as_array).into_iter().flatten() {
        let Some(path) = str_of(entry, "path") else { continue };
        let value = str_of(entry, "valueName").filter(|v| !v.is_empty());
        if key_exists(path, value) {
            out.registry.push(RegistryItem {
                path: path.to_owned(),
                value_name: value.map(str::to_owned),
                ..RegistryItem::default()
            });
        }
    }

    let wanted: Vec<(&str, &str)> = trace
        .get("tasks")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|t| Some((str_of(t, "name")?, str_of(t, "path")?)))
        .collect();
    if !wanted.is_empty()
        && let Some(all) = list_tasks()
    {
        for (name, path) in wanted {
            if all.iter().any(|t| t.name.eq_ignore_ascii_case(name) && t.path.eq_ignore_ascii_case(path)) {
                out.tasks.push(TaskItem { name: name.to_owned(), path: path.to_owned(), ..TaskItem::default() });
            }
        }
    }

    for s in trace.get("services").and_then(Value::as_array).into_iter().flatten() {
        let name = str_of(s, "name").unwrap_or_default().to_owned();
        let display_name =
            str_of(s, "displayName").filter(|d| !d.is_empty()).map(str::to_owned).unwrap_or_else(|| name.clone());
        out.services.push(ServiceItem {
            name,
            display_name,
            path_name: str_of(s, "pathName").unwrap_or_default().to_owned(),
            ..ServiceItem::default()
        });
    }
    Some(out)
}
