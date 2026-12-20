//! Install traces as a portable file: export one or all, import them back
//! (3.x `installTraceFile.js`).
//!
//! A trace is only worth anything while its program is installed, and it is
//! only on this PC. Reinstall Windows, move to a new PC, or reset Prune's data
//! and every monitored install is gone, with its programs still there. So the
//! traces can be written to one `.prunetraces` file and read back: here, or on
//! another PC that has the same programs.
//!
//! The file is JSON: a header that says what it is (`format`), which shape of
//! the file it is (`version`), when it was written and by which Prune, then
//! the traces themselves, each exactly as the store writes it minus its id.
//!
//! An imported file is somebody else's text, whoever wrote it, so nothing in
//! it is trusted: the header must be this format and a version this Prune can
//! read; the file has a size cap, checked before it is parsed, and a cap on
//! how many traces it can hold; each trace is rebuilt field by field from what
//! the monitor writes (a field of the wrong type rejects that trace, a field
//! nobody writes is left behind, every string has a length cap, and a path
//! must be a local absolute path that does not climb: it is a path to check
//! for later, never one to open, run or delete now); and the id in the file is
//! never used, since ids become file names. A trace that is the same program
//! with the same content as one already here is skipped, so importing a backup
//! twice changes nothing.
use serde_json::{Map, Value};

use super::traces::{Store, Trace, TraceFile, TraceProgram, TraceRegistry, TraceService, TraceTask, new_trace_id};
use crate::programs::model::Program;

pub const FORMAT: &str = "prune-install-traces";
pub const VERSION: u32 = 1;
pub const EXTENSION: &str = ".prunetraces";
/// The biggest file an import reads. One trace holds at most 5000 new files
/// and folders, a few hundred KB of JSON; this is room for dozens of the
/// biggest, and still parses in well under a second.
pub const MAX_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_TRACES_PER_FILE: usize = 1000;

const MAX_FILES: usize = 5000;
const MAX_REGISTRY: usize = 5000;
const MAX_SERVICES: usize = 1000;
const MAX_TASKS: usize = 1000;
const MAX_ALSO_INSTALLED: usize = 200;
const MAX_PATH_CHARS: usize = 4096;
const MAX_TEXT_CHARS: usize = 1024;
const MAX_COMMAND_CHARS: usize = 8192;
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// What is wrong with a file as a whole: `code` is for the screen's wording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileError {
    pub code: &'static str,
    pub message: String,
}

fn file_error(code: &'static str, message: impl Into<String>) -> FileError {
    FileError { code, message: message.into() }
}

// ------------------------------------------------------------- validation

fn length(s: &str) -> usize {
    s.encode_utf16().count()
}

/// A string of at most `max` UTF-16 units, no NUL; empty only if allowed.
fn text(v: Option<&Value>, max: usize, allow_empty: bool) -> Option<String> {
    let s = v?.as_str()?;
    (length(s) <= max && !s.contains('\0') && (allow_empty || !s.is_empty())).then(|| s.to_owned())
}

/// `null` or missing is `None` (and fine); a wrong type or too long is `Err`.
fn nullable_text(v: Option<&Value>, max: usize) -> Result<Option<String>, ()> {
    match v {
        None | Some(Value::Null) => Ok(None),
        other => text(other, max, false).map(Some).ok_or(()),
    }
}

fn count(v: Option<&Value>) -> Option<u64> {
    let n = v?.as_f64()?;
    (n.is_finite() && (0.0..=MAX_SAFE_INTEGER).contains(&n)).then_some(n as u64)
}

fn list(v: Option<&Value>, max: usize) -> Option<&Vec<Value>> {
    v?.as_array().filter(|a| a.len() <= max)
}

fn has_control(s: &str) -> bool {
    s.chars().any(|c| (c as u32) < 0x20 || c as u32 == 0x7f)
}

/// A local absolute path such as `C:\Program Files\Acme`: a drive letter, then
/// segments with none of the characters Windows refuses in a name, none of
/// them `.` or `..`, none empty. Not a drive root, not UNC, not a device path,
/// not a relative one.
pub fn is_local_path(value: &str) -> bool {
    let b = value.as_bytes();
    if length(value) > MAX_PATH_CHARS || b.len() < 4 || !b[0].is_ascii_alphabetic() || b[1] != b':' || b[2] != b'\\' {
        return false;
    }
    let rest = value[3..].strip_suffix('\\').unwrap_or(&value[3..]);
    if rest.is_empty() || has_control(rest) || rest.contains(['<', '>', ':', '"', '|', '?', '*', '/']) {
        return false;
    }
    rest.split('\\').all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

/// `HKEY_LOCAL_MACHINE\...` or `HKEY_CURRENT_USER\...`, the two hives an
/// installer writes to.
fn is_registry_path(v: &str) -> bool {
    let lower = v.to_lowercase();
    length(v) <= MAX_PATH_CHARS
        && !has_control(v)
        && ["hkey_local_machine\\", "hkey_current_user\\"]
            .iter()
            .any(|p| lower.strip_prefix(p).is_some_and(|rest| !rest.starts_with('\\') && !rest.is_empty()))
}

/// The `HKLM:\...` spelling the program list uses for its registry key.
fn is_ps_registry_path(v: &str) -> bool {
    let lower = v.to_lowercase();
    length(v) <= MAX_PATH_CHARS
        && !has_control(v)
        && ["hklm:\\", "hkcu:\\"]
            .iter()
            .any(|p| lower.strip_prefix(p).is_some_and(|rest| !rest.starts_with('\\') && !rest.is_empty()))
}

fn sanitize_program(raw: &Value) -> Option<Option<TraceProgram>> {
    if raw.is_null() {
        return Some(None);
    }
    let o = raw.as_object()?;
    let key = o.get("key")?.as_str().filter(|k| is_registry_path(k))?.to_owned();
    let registry_key = match o.get("registryKey") {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.as_str().filter(|k| is_ps_registry_path(k))?.to_owned()),
    };
    Some(Some(TraceProgram {
        name: text(o.get("name"), MAX_TEXT_CHARS, false)?,
        publisher: nullable_text(o.get("publisher"), MAX_TEXT_CHARS).ok()?,
        version: nullable_text(o.get("version"), MAX_TEXT_CHARS).ok()?,
        install_location: nullable_text(o.get("installLocation"), MAX_PATH_CHARS).ok()?,
        uninstall_string: nullable_text(o.get("uninstallString"), MAX_COMMAND_CHARS).ok()?,
        key,
        registry_key,
    }))
}

fn sanitize_file(raw: &Value) -> Option<TraceFile> {
    let o = raw.as_object()?;
    let path = o.get("path")?.as_str().filter(|p| is_local_path(p))?.to_owned();
    let is_directory = o.get("isDirectory")?.as_bool()?;
    let size_bytes = match o.get("sizeBytes")? {
        Value::Null => None,
        v => Some(count(Some(v))?),
    };
    Some(TraceFile { path, is_directory, size_bytes })
}

fn sanitize_registry(raw: &Value) -> Option<TraceRegistry> {
    let o = raw.as_object()?;
    let path = o.get("path")?.as_str().filter(|p| is_registry_path(p))?.to_owned();
    match o.get("valueName") {
        None => Some(TraceRegistry { path, value_name: None }),
        v => Some(TraceRegistry { path, value_name: Some(text(v, MAX_TEXT_CHARS, true)?) }),
    }
}

fn sanitize_service(raw: &Value) -> Option<TraceService> {
    let o = raw.as_object()?;
    Some(TraceService {
        name: text(o.get("name"), MAX_TEXT_CHARS, false)?,
        path_name: nullable_text(o.get("pathName"), MAX_COMMAND_CHARS).ok()?.unwrap_or_default(),
    })
}

fn sanitize_task(raw: &Value) -> Option<TraceTask> {
    let o = raw.as_object()?;
    let path = text(o.get("path"), MAX_PATH_CHARS, false)?;
    path.starts_with('\\').then_some(())?;
    Some(TraceTask { name: text(o.get("name"), MAX_TEXT_CHARS, false)?, path })
}

/// One trace from a file, rebuilt from the fields the monitor writes, without
/// its id; `None` if anything in it is not what Prune would have written.
pub fn sanitize_trace(raw: &Value) -> Option<Trace> {
    let o = raw.as_object()?;
    if o.get("version").and_then(Value::as_u64) != Some(1) {
        return None;
    }
    let partial = o.get("partial")?.as_bool()?;
    let all = |v: Option<&Value>, max: usize| -> Option<Vec<Value>> { list(v, max).cloned() };
    Some(Trace {
        id: String::new(),
        version: 1,
        created_at: count(o.get("createdAt"))?,
        duration_ms: count(o.get("durationMs"))?,
        installer: text(o.get("installer"), MAX_PATH_CHARS, false)?,
        program: sanitize_program(o.get("program")?)?,
        also_installed: all(o.get("alsoInstalled"), MAX_ALSO_INSTALLED)?
            .iter()
            .map(|n| text(Some(n), MAX_TEXT_CHARS, false))
            .collect::<Option<_>>()?,
        files: all(o.get("files"), MAX_FILES)?.iter().map(sanitize_file).collect::<Option<_>>()?,
        modified_file_count: count(o.get("modifiedFileCount"))? as usize,
        registry: all(o.get("registry"), MAX_REGISTRY)?.iter().map(sanitize_registry).collect::<Option<_>>()?,
        services: all(o.get("services"), MAX_SERVICES)?.iter().map(sanitize_service).collect::<Option<_>>()?,
        tasks: all(o.get("tasks"), MAX_TASKS)?.iter().map(sanitize_task).collect::<Option<_>>()?,
        partial,
        imported_at: None,
    })
}

/// The traces of a file's text. `Err` says what is wrong with the file as a
/// whole; what is wrong with one trace is [`sanitize_trace`]'s business.
pub fn parse_trace_file(content: &str) -> Result<Vec<Value>, FileError> {
    if content.trim().is_empty() {
        return Err(file_error("notTraceFile", "The file is empty."));
    }
    if content.len() > MAX_BYTES {
        return Err(file_error("tooLarge", "The file is too large to be an install trace file."));
    }
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let parsed: Value = serde_json::from_str(content)
        .map_err(|_| file_error("notJson", "The file is not an install trace file (it is not JSON)."))?;
    let not_one = || file_error("notTraceFile", "The file is not an install trace file.");
    let o =
        parsed.as_object().filter(|o| o.get("format").and_then(Value::as_str) == Some(FORMAT)).ok_or_else(not_one)?;
    let version = o.get("version").and_then(Value::as_u64).filter(|v| *v >= 1).ok_or_else(not_one)?;
    if version > u64::from(VERSION) {
        return Err(file_error("newerVersion", "The file was written by a newer Prune. Update Prune to import it."));
    }
    let traces = o.get("traces").and_then(Value::as_array).ok_or_else(not_one)?;
    if traces.len() > MAX_TRACES_PER_FILE {
        return Err(file_error("tooMany", format!("The file holds more than {MAX_TRACES_PER_FILE} install traces.")));
    }
    Ok(traces.clone())
}

// ---------------------------------------------------------------- linking

/// A registry key compared however it is spelled: `HKEY_LOCAL_MACHINE` or
/// `HKLM:`, any case, any run of slashes, no trailing one.
pub fn canonical_key(key: &str) -> String {
    let mut s = key.to_lowercase();
    if let Some(rest) = s.strip_prefix("hkey_local_machine") {
        s = format!("hklm{rest}");
    } else if let Some(rest) = s.strip_prefix("hkey_current_user") {
        s = format!("hkcu{rest}");
    }
    for hive in ["hklm", "hkcu"] {
        if let Some(rest) = s.strip_prefix(&format!("{hive}:")) {
            s = format!("{hive}{rest}");
            break;
        }
    }
    let mut out = String::new();
    let mut after_sep = false;
    for c in s.chars() {
        if c == '\\' || c == '/' {
            if !after_sep {
                out.push('\\');
            }
            after_sep = true;
        } else {
            out.push(c);
            after_sep = false;
        }
    }
    out.trim_end_matches('\\').to_owned()
}

/// `HKLM:\X` to `HKEY_LOCAL_MACHINE\X`, the spelling a trace's own key uses.
fn to_hive_spelling(ps_key: &str) -> String {
    let lower = ps_key.to_lowercase();
    if lower.starts_with("hklm:\\") {
        format!("HKEY_LOCAL_MACHINE\\{}", &ps_key[6..])
    } else if lower.starts_with("hkcu:\\") {
        format!("HKEY_CURRENT_USER\\{}", &ps_key[6..])
    } else {
        ps_key.to_owned()
    }
}

fn same_text(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// Links a trace to one of this PC's programs. `installed` is `None` for a
/// trace that names no program (a portable install), `Some(true)` when a
/// program here is the one it recorded, `Some(false)` when none is. A trace
/// matched by name gets that program's key, in its own entry and wherever its
/// registry list named the old one; nothing else in it changes.
pub fn relink_trace(mut trace: Trace, programs: &[Program]) -> (Trace, Option<bool>) {
    let Some(program) = trace.program.clone() else { return (trace, None) };
    let wanted = canonical_key(program.registry_key.as_deref().unwrap_or(&program.key));
    let keyed: Vec<&Program> = programs.iter().filter(|p| p.registry_key.is_some()).collect();
    if keyed.iter().any(|p| canonical_key(p.registry_key.as_deref().unwrap_or("")) == wanted) {
        return (trace, Some(true));
    }
    let mut matches: Vec<&Program> = keyed.iter().copied().filter(|p| same_text(&p.name, &program.name)).collect();
    if matches.len() > 1
        && let Some(publisher) = program.publisher.as_deref()
    {
        matches.retain(|p| same_text(&p.publisher, publisher));
    }
    let [one] = matches.as_slice() else { return (trace, Some(false)) };
    let registry_key = one.registry_key.clone().unwrap_or_default();
    if !is_ps_registry_path(&registry_key) {
        return (trace, Some(false));
    }
    let key = to_hive_spelling(&registry_key);
    let old = canonical_key(&program.key);
    if let Some(p) = trace.program.as_mut() {
        p.registry_key = Some(registry_key);
        p.key = key.clone();
    }
    for entry in &mut trace.registry {
        if entry.value_name.is_none() && canonical_key(&entry.path) == old {
            entry.path = key.clone();
        }
    }
    (trace, Some(true))
}

// ------------------------------------------------------------- duplicates

/// What makes two traces the same install: the program (name, publisher,
/// version) and what it recorded, in any order and any case. Not the id, not
/// when it was recorded, and not the program's own key: linking rewrites that,
/// and a backup imported on a second PC must still match itself.
pub fn trace_fingerprint(trace: &Trace) -> String {
    let lower = |s: &str| s.to_lowercase();
    let program_key = trace.program.as_ref().map(|p| canonical_key(&p.key)).unwrap_or_default();
    let sorted = |mut v: Vec<String>| {
        v.sort();
        v
    };
    let mut content = Map::new();
    content.insert(
        "program".into(),
        match &trace.program {
            Some(p) => Value::from(vec![
                lower(p.name.trim()),
                lower(p.publisher.as_deref().unwrap_or("").trim()),
                lower(p.version.as_deref().unwrap_or("").trim()),
            ]),
            None => Value::Null,
        },
    );
    content.insert(
        "files".into(),
        sorted(
            trace
                .files
                .iter()
                .map(|f| format!("{}|{}", lower(&f.path), if f.is_directory { 'd' } else { 'f' }))
                .collect(),
        )
        .into(),
    );
    content.insert(
        "registry".into(),
        sorted(
            trace
                .registry
                .iter()
                .filter(|r| {
                    !(r.value_name.is_none() && !program_key.is_empty() && canonical_key(&r.path) == program_key)
                })
                .map(|r| {
                    format!("{}|{}", canonical_key(&r.path), r.value_name.as_deref().map(lower).unwrap_or_default())
                })
                .collect(),
        )
        .into(),
    );
    content.insert("services".into(), sorted(trace.services.iter().map(|s| lower(&s.name)).collect()).into());
    content.insert(
        "tasks".into(),
        sorted(trace.tasks.iter().map(|t| format!("{}{}", lower(&t.path), lower(&t.name))).collect()).into(),
    );
    crate::uninstall::elevate::request_hash(Value::Object(content).to_string().as_bytes())
}

// ------------------------------------------------------- export and import

/// Milliseconds since 1970 as `2026-12-20T13:07:00.000Z` (JavaScript's
/// `toISOString`).
pub fn iso8601(ms: u64) -> String {
    let secs = (ms / 1000) as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Howard Hinnant's civil-from-days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z", rem / 3600, rem % 3600 / 60, rem % 60, ms % 1000)
}

/// The file for one trace (`id`) or for all of them. Each goes through the
/// same [`sanitize_trace`] an import does, so what is written is exactly what
/// can be read back; one that would not pass is left out rather than exported
/// broken. `None` for an id that names no trace.
pub fn build_trace_file(store: &Store, id: Option<&str>, now_ms: u64, prune_version: &str) -> Option<Value> {
    let mut traces: Vec<Trace> = match id {
        Some(id) => vec![store.get(id)?],
        None => store.list().iter().filter_map(|s| store.get(&s.id)).collect(),
    };
    traces.sort_by_key(|t| std::cmp::Reverse(t.created_at));
    let clean: Vec<Value> = traces
        .iter()
        .filter_map(|t| {
            // Through JSON and back: exactly what an importer will see.
            let mut v = serde_json::to_value(t).ok()?;
            v.as_object_mut()?.remove("id");
            v.as_object_mut()?.remove("importedAt");
            sanitize_trace(&v).map(|c| {
                let mut out = serde_json::to_value(&c).unwrap_or(Value::Null);
                if let Some(o) = out.as_object_mut() {
                    o.remove("id");
                    o.remove("importedAt");
                }
                out
            })
        })
        .collect();
    let mut header = Map::new();
    header.insert("format".into(), FORMAT.into());
    header.insert("version".into(), VERSION.into());
    header.insert("exportedAt".into(), iso8601(now_ms).into());
    header.insert("pruneVersion".into(), prune_version.into());
    header.insert("traces".into(), clean.into());
    Some(Value::Object(header))
}

/// What an import did. `not_installed` is how many of the imported ones name
/// a program this PC does not have (`None` when the program list could not be
/// read).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imported {
    pub imported: usize,
    pub skipped: usize,
    pub rejected: usize,
    pub not_installed: Option<usize>,
}

/// Reads a file's text and saves every trace in it that passes and is not
/// already here. `Err` for a file that is not one at all.
pub fn import_trace_file(
    content: &str,
    store: &Store,
    programs: Option<&[Program]>,
    now_ms: u64,
) -> Result<Imported, FileError> {
    let traces = parse_trace_file(content)?;
    let mut seen: std::collections::HashSet<String> = store
        .list()
        .iter()
        .filter_map(|s| store.get(&s.id))
        .filter_map(|t| {
            let mut v = serde_json::to_value(&t).ok()?;
            v.as_object_mut()?.remove("id");
            sanitize_trace(&v)
        })
        .map(|t| trace_fingerprint(&t))
        .collect();
    let mut out = Imported { imported: 0, skipped: 0, rejected: 0, not_installed: programs.map(|_| 0) };
    for raw in &traces {
        let Some(clean) = sanitize_trace(raw) else {
            out.rejected += 1;
            continue;
        };
        let fingerprint = trace_fingerprint(&clean);
        if !seen.insert(fingerprint) {
            out.skipped += 1;
            continue;
        }
        let (mut trace, installed) = match programs {
            Some(p) => relink_trace(clean, p),
            None => (clean, None),
        };
        // A fresh id, never the file's: ids become file names.
        let mut id = new_trace_id();
        while store.path_of(&id).is_some() {
            id = new_trace_id();
        }
        trace.id = id;
        trace.imported_at = Some(now_ms);
        if store.save(&trace).is_err() {
            out.rejected += 1;
            continue;
        }
        out.imported += 1;
        if installed == Some(false)
            && let Some(n) = out.not_installed.as_mut()
        {
            *n += 1;
        }
    }
    Ok(out)
}
