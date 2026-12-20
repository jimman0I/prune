//! What the install monitor recorded: one JSON file per install under
//! `install-traces\<id>.json` (3.x `installTraces.js`), beside the quarantine
//! so an upgrade never touches it. A trace is linked to the program whose
//! Add/Remove entry the installer created; when that program is uninstalled
//! later, what the trace lists that is still on the machine comes back as
//! certain leftovers.
//!
//! The id is random hex and nothing else is accepted: it becomes a file name.
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::files::FileDiff;
use super::snapshot::{StateDiff, choose_program};
use crate::leftovers::traces::is_trace_id;

/// The program an install created an Add/Remove entry for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TraceProgram {
    pub name: String,
    pub publisher: Option<String>,
    pub version: Option<String>,
    pub install_location: Option<String>,
    pub uninstall_string: Option<String>,
    pub key: String,
    pub registry_key: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TraceFile {
    pub path: String,
    pub is_directory: bool,
    pub size_bytes: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TraceRegistry {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_name: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TraceService {
    pub name: String,
    pub path_name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TraceTask {
    pub name: String,
    pub path: String,
}

/// One trace, in the shape 3.x's `buildTrace` writes (its field order too).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Trace {
    pub id: String,
    pub version: u32,
    pub created_at: u64,
    pub duration_ms: u64,
    pub installer: String,
    pub program: Option<TraceProgram>,
    pub also_installed: Vec<String>,
    pub files: Vec<TraceFile>,
    pub modified_file_count: usize,
    pub registry: Vec<TraceRegistry>,
    pub services: Vec<TraceService>,
    pub tasks: Vec<TraceTask>,
    pub partial: bool,
    /// Set when it came from a trace file rather than an install here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imported_at: Option<u64>,
}

/// The trace an install produced, from what changed (3.x `buildTrace`).
pub fn build_trace(
    id: String,
    installer: &str,
    created_at: u64,
    duration_ms: u64,
    state: &StateDiff,
    files: &FileDiff,
) -> Trace {
    let chosen = choose_program(&state.uninstall, installer);
    let program = chosen.as_ref().map(|c| {
        let opt = |s: &str| (!s.is_empty()).then(|| s.to_owned());
        TraceProgram {
            name: c.program.name.clone(),
            publisher: opt(&c.program.publisher),
            version: opt(&c.program.version),
            install_location: opt(&c.program.install_location),
            uninstall_string: opt(&c.program.uninstall_string),
            key: c.program.key.clone(),
            registry_key: opt(&c.program.ps_key),
        }
    });
    let mut registry = Vec::new();
    if let Some(c) = &chosen {
        registry.push(TraceRegistry { path: c.program.key.clone(), value_name: None });
    }
    for entry in &state.run {
        registry.push(TraceRegistry { path: entry.key.clone(), value_name: Some(entry.value_name.clone()) });
    }
    Trace {
        id,
        version: 1,
        created_at,
        duration_ms,
        installer: installer.to_owned(),
        program,
        also_installed: chosen.map(|c| c.others.into_iter().map(|o| o.name).collect()).unwrap_or_default(),
        files: files
            .added
            .iter()
            .map(|a| TraceFile { path: a.path.clone(), is_directory: a.is_directory, size_bytes: a.size_bytes })
            .collect(),
        modified_file_count: files.modified,
        registry,
        services: state
            .services
            .iter()
            .map(|s| TraceService { name: s.name.clone(), path_name: s.path_name.clone() })
            .collect(),
        // Windows schedules and rewrites its own tasks all the time; none is
        // an installer's.
        tasks: state
            .tasks
            .iter()
            .filter(|t| {
                let p = t.path.to_lowercase();
                !(p == r"\microsoft\windows" || p.starts_with(r"\microsoft\windows\"))
            })
            .map(|t| TraceTask { name: t.name.clone(), path: t.path.clone() })
            .collect(),
        partial: files.truncated || files.added_truncated,
        imported_at: None,
    }
}

/// A fresh 16-hex-digit id.
pub fn new_trace_id() -> String {
    let mut bytes = [0u8; 8];
    #[cfg(windows)]
    {
        use windows::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};
        // SAFETY: a plain buffer fill.
        let _ = unsafe { BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    }
    if bytes == [0; 8] {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(1);
        bytes.copy_from_slice(&t.to_le_bytes()[..8]);
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A trace store: one folder of `<id>.json`.
#[derive(Debug, Clone)]
pub struct Store {
    pub root: PathBuf,
}

/// One line per trace, without the file lists (3.x `listTraces`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub id: String,
    pub created_at: u64,
    pub installer: String,
    pub program_name: Option<String>,
    pub publisher: Option<String>,
    pub version: Option<String>,
    pub registry_key: Option<String>,
    pub also_installed: Vec<String>,
    pub file_count: usize,
    pub registry_count: usize,
    pub task_count: usize,
    pub service_count: usize,
    pub partial: bool,
    pub imported_at: Option<u64>,
}

impl Summary {
    pub fn of(t: &Trace) -> Summary {
        Summary {
            id: t.id.clone(),
            created_at: t.created_at,
            installer: t.installer.clone(),
            program_name: t.program.as_ref().map(|p| p.name.clone()),
            publisher: t.program.as_ref().and_then(|p| p.publisher.clone()),
            version: t.program.as_ref().and_then(|p| p.version.clone()),
            registry_key: t.program.as_ref().and_then(|p| p.registry_key.clone()),
            also_installed: t.also_installed.clone(),
            file_count: t.files.len(),
            registry_count: t.registry.len(),
            task_count: t.tasks.len(),
            service_count: t.services.len(),
            partial: t.partial,
            imported_at: t.imported_at,
        }
    }
}

impl Store {
    pub fn system() -> Store {
        Store { root: crate::data_dirs::install_trace_root() }
    }

    fn file(&self, id: &str) -> PathBuf {
        self.root.join(format!("{id}.json"))
    }

    /// Written beside the real file and renamed over it, so a crash never
    /// leaves a half-written trace that parses as nothing.
    pub fn save(&self, trace: &Trace) -> io::Result<()> {
        if !is_trace_id(&trace.id) {
            return Err(io::Error::other("A trace needs a valid id."));
        }
        std::fs::create_dir_all(&self.root)?;
        let target = self.file(&trace.id);
        let temp = self.root.join(format!("{}.{}.tmp", trace.id, std::process::id()));
        std::fs::write(&temp, serde_json::to_string(trace).map_err(io::Error::other)?)?;
        std::fs::rename(&temp, &target)
    }

    pub fn get(&self, id: &str) -> Option<Trace> {
        if !is_trace_id(id) {
            return None;
        }
        serde_json::from_str(&std::fs::read_to_string(self.file(id)).ok()?).ok()
    }

    /// The trace file for an id (what the leftover scan reads), if there is one.
    pub fn path_of(&self, id: &str) -> Option<PathBuf> {
        is_trace_id(id).then(|| self.file(id)).filter(|p| p.exists())
    }

    /// Newest first.
    pub fn list(&self) -> Vec<Summary> {
        let Ok(entries) = std::fs::read_dir(&self.root) else { return vec![] };
        let mut out: Vec<Summary> = entries
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                let id = name.strip_suffix(".json")?;
                self.get(id).map(|t| Summary::of(&t))
            })
            .collect();
        out.sort_by_key(|s| std::cmp::Reverse(s.created_at));
        out
    }

    pub fn delete(&self, id: &str) -> bool {
        is_trace_id(id) && self.file(id).exists() && std::fs::remove_file(self.file(id)).is_ok()
    }
}

/// Whether `path` is somewhere a trace may list: absolute, local, no `..`.
pub fn is_local_absolute(path: &str) -> bool {
    let b = path.as_bytes();
    b.len() >= 3
        && b[0].is_ascii_alphabetic()
        && b[1] == b':'
        && matches!(b[2], b'\\' | b'/')
        && !Path::new(path).components().any(|c| matches!(c, std::path::Component::ParentDir))
}
