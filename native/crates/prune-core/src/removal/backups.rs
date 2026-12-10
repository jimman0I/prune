//! What Prune saved before changing something with no Recycle Bin
//! (`preUninstall.createRegistryBackup`, `backups.js`): full registry
//! exports made before an uninstall, and the definitions of scheduled tasks
//! it removed. Each is a folder `<ms>-<program>` under `registry-backups\`
//! or `task-backups\`, addressed as `registry:<folder>` or `task:<folder>`.
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::quarantine::{DeleteResult, safe_segment};
use crate::uninstall::elevate::{ElevatedRequest, Elevation};

/// Between them they hold every uninstall entry and every program's own
/// settings, which is what an uninstaller changes.
pub const REGISTRY_BACKUP_KEYS: [&str; 2] = [r"HKLM\SOFTWARE", r"HKCU\Software"];

/// About 140 MB each, so a handful, not a history.
pub const KEEP_BACKUPS: usize = 3;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupResult {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub size_bytes: Option<u64>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub pruned: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub error: Option<String>,
}

fn leading_number(name: &str) -> Option<u64> {
    let (digits, _) = name.split_once('-')?;
    (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())).then(|| digits.parse().ok())?
}

/// All but the newest `KEEP_BACKUPS`; only folders this code names, and
/// never the one just made.
fn prune_old_backups(root: &Path, just_made: &str) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root) else { return Vec::new() };
    let mut backups: Vec<(u64, String)> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            leading_number(&name).map(|n| (n, name))
        })
        .collect();
    backups.sort_by_key(|b| std::cmp::Reverse(b.0));
    let doomed: Vec<String> =
        backups.into_iter().skip(KEEP_BACKUPS).map(|(_, n)| n).filter(|n| n != just_made).collect();
    for name in &doomed {
        let _ = std::fs::remove_dir_all(root.join(name));
    }
    doomed
}

/// Both hives into a new folder, then `backup.json`, written last so a
/// backup that failed halfway (which is removed) never has one.
pub fn create_registry_backup_in(
    root: &Path,
    program_name: &str,
    export: &dyn Fn(&str, &Path) -> io::Result<()>,
    now_ms: u64,
) -> BackupResult {
    let name = format!("{now_ms}-{}", safe_segment(program_name));
    let dir = root.join(&name);
    let attempt = || -> io::Result<(u64, Vec<String>)> {
        std::fs::create_dir_all(&dir)?;
        let (mut size, mut files) = (0u64, Vec::new());
        for (i, key) in REGISTRY_BACKUP_KEYS.iter().enumerate() {
            let file = format!("{}-{}.reg", i + 1, key.replace('\\', "_"));
            export(key, &dir.join(&file))?;
            size += std::fs::metadata(dir.join(&file))?.len();
            files.push(file);
        }
        let manifest = json!({ "kind": "registry", "programName": program_name, "createdAt": now_ms, "files": files });
        std::fs::write(dir.join("backup.json"), serde_json::to_string_pretty(&manifest)?)?;
        Ok((size, files))
    };
    match attempt() {
        Ok((size, _)) => BackupResult {
            ok: true,
            dir: Some(dir.display().to_string()),
            size_bytes: Some(size),
            pruned: prune_old_backups(root, &name),
            error: None,
        },
        Err(e) => {
            let _ = std::fs::remove_dir_all(&dir);
            BackupResult { ok: false, error: Some(e.to_string()), ..BackupResult::default() }
        }
    }
}

/// Into the app's own folder, through `reg export`.
pub fn create_registry_backup(program_name: &str) -> BackupResult {
    let now =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    create_registry_backup_in(&crate::data_dirs::registry_backup_root(), program_name, &super::regexe::export_key, now)
}

/// A backup id, parsed strictly: it arrives from the screen and becomes a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedId {
    pub prefix: &'static str,
    pub kind: &'static str,
    pub name: String,
}

/// `^\d+-[A-Za-z0-9._-]*$`
fn is_backup_folder(name: &str) -> bool {
    leading_number(name).is_some()
        && name
            .split_once('-')
            .is_some_and(|(_, rest)| rest.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')))
}

pub fn parse_backup_id(id: &str) -> Option<ParsedId> {
    let (prefix, name) = id.split_once(':')?;
    let (prefix, kind) = match prefix {
        "registry" => ("registry", "registry"),
        "task" => ("task", "scheduled-task"),
        _ => return None,
    };
    is_backup_folder(name).then(|| ParsedId { prefix, kind, name: name.to_owned() })
}

/// One backup as the Backup Manager lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    pub id: String,
    pub kind: String,
    pub size_bytes: u64,
    pub program_name: String,
    pub created_at: u64,
    pub item_count: usize,
    pub items: Vec<String>,
}

/// Something that did not come back, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreFailure {
    /// The file, or the task (`\Folder\Name`).
    pub what: String,
    pub reason: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cancelled: bool,
}

/// What the scheduled-task restorer reports.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskRestoreSummary {
    pub restored: usize,
    pub failed: Vec<RestoreFailure>,
    pub elevated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreResult {
    pub kind: String,
    pub restored: usize,
    pub failed: Vec<RestoreFailure>,
    pub elevated: bool,
}

fn with_extension(dir: &Path, exts: &[&str]) -> Vec<String> {
    let mut files: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| exts.iter().any(|x| n.to_lowercase().ends_with(x)))
        .collect();
    files.sort();
    files
}

/// What was saved, not the small manifest beside it.
fn folder_size(dir: &Path) -> u64 {
    with_extension(dir, &[".reg", ".xml"])
        .iter()
        .filter_map(|f| std::fs::metadata(dir.join(f)).ok())
        .map(|m| m.len())
        .sum()
}

/// The two backup folders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backups {
    pub registry_root: PathBuf,
    pub task_root: PathBuf,
}

impl Backups {
    pub fn system() -> Self {
        Backups {
            registry_root: crate::data_dirs::registry_backup_root(),
            task_root: crate::data_dirs::task_backup_root(),
        }
    }

    fn root(&self, prefix: &str) -> &Path {
        if prefix == "registry" { &self.registry_root } else { &self.task_root }
    }

    pub fn dir_of(&self, id: &ParsedId) -> PathBuf {
        self.root(id.prefix).join(&id.name)
    }

    fn describe(&self, prefix: &'static str, name: &str) -> Option<Backup> {
        let dir = self.root(prefix).join(name);
        let manifest: Option<Value> =
            std::fs::read_to_string(dir.join("backup.json")).ok().and_then(|t| serde_json::from_str(&t).ok());
        let stamp = leading_number(name).unwrap_or(0);
        let fallback_name = name.split_once('-').map(|(_, r)| r).unwrap_or(name).to_owned();
        let manifest_name =
            manifest.as_ref().and_then(|m| m["programName"].as_str()).filter(|s| !s.is_empty()).map(str::to_owned);
        let created = manifest.as_ref().and_then(|m| m["createdAt"].as_u64()).filter(|c| *c > 0).unwrap_or(stamp);
        let size_bytes = folder_size(&dir);
        if prefix == "task" {
            let m = manifest.filter(|m| m["kind"] == "scheduled-task")?;
            let items: Vec<String> = m["tasks"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|t| format!("{}{}", t["path"].as_str().unwrap_or(""), t["name"].as_str().unwrap_or("")))
                .collect();
            return Some(Backup {
                id: format!("task:{name}"),
                kind: "scheduled-task".into(),
                size_bytes,
                program_name: manifest_name.unwrap_or(fallback_name),
                created_at: created,
                item_count: items.len(),
                items,
            });
        }
        // A registry backup; older ones have no manifest.
        let files = with_extension(&dir, &[".reg"]);
        if files.is_empty() {
            return None;
        }
        Some(Backup {
            id: format!("registry:{name}"),
            kind: "registry".into(),
            size_bytes,
            program_name: manifest_name.unwrap_or(fallback_name),
            created_at: created,
            item_count: files.len(),
            items: files,
        })
    }

    /// Every backup, newest first.
    pub fn list(&self) -> Vec<Backup> {
        let mut found = Vec::new();
        for prefix in ["registry", "task"] {
            let Ok(entries) = std::fs::read_dir(self.root(prefix)) else { continue };
            for e in entries.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())) {
                let name = e.file_name().to_string_lossy().into_owned();
                if is_backup_folder(&name)
                    && let Some(b) = self.describe(prefix, &name)
                {
                    found.push(b);
                }
            }
        }
        found.sort_by_key(|b| std::cmp::Reverse(b.created_at));
        found
    }

    /// Puts a backup back. A registry import merges: what the backup holds
    /// comes back and nothing added since is removed. Files the registry
    /// refused (machine-wide keys) are retried once, together, elevated.
    pub fn restore(
        &self,
        id: &str,
        run_reg: &dyn Fn(&Path) -> io::Result<()>,
        elevate: &dyn Fn(&ElevatedRequest) -> Result<Value, Elevation>,
        restore_tasks: &dyn Fn(&Path) -> TaskRestoreSummary,
    ) -> Result<RestoreResult, String> {
        let parsed = parse_backup_id(id).filter(|p| self.dir_of(p).is_dir()).ok_or("There is no such backup.")?;
        let dir = self.dir_of(&parsed);
        if parsed.prefix == "task" {
            let t = restore_tasks(&dir);
            return Ok(RestoreResult {
                kind: parsed.kind.into(),
                restored: t.restored,
                failed: t.failed,
                elevated: t.elevated,
            });
        }
        let files = with_extension(&dir, &[".reg"]);
        let mut restored = 0;
        let mut denied = Vec::new();
        for f in files {
            if run_reg(&dir.join(&f)).is_ok() {
                restored += 1;
            } else {
                denied.push(f);
            }
        }
        if denied.is_empty() {
            return Ok(RestoreResult { kind: parsed.kind.into(), restored, failed: Vec::new(), elevated: false });
        }
        let request = ElevatedRequest::RestoreRegistry {
            files: denied.iter().map(|f| dir.join(f).display().to_string()).collect(),
        };
        let mut failed = Vec::new();
        match elevate(&request) {
            Ok(answers) => {
                for f in &denied {
                    let ok = answers.as_array().into_iter().flatten().any(|a| {
                        a["ok"] == true
                            && a["file"]
                                .as_str()
                                .is_some_and(|p| Path::new(p).file_name().is_some_and(|n| n == f.as_str()))
                    });
                    if ok {
                        restored += 1;
                    } else {
                        failed.push(RestoreFailure {
                            what: f.clone(),
                            reason: "The registry would not take it, even with administrator rights.".into(),
                            cancelled: false,
                        });
                    }
                }
            }
            Err(e) => {
                let (reason, cancelled) = match e {
                    Elevation::Cancelled => {
                        ("Restoring it needs administrator approval, which was declined.".to_owned(), true)
                    }
                    Elevation::Failed(m) => (format!("Restoring it needs administrator approval: {m}"), false),
                };
                failed.extend(denied.iter().map(|f| RestoreFailure {
                    what: f.clone(),
                    reason: reason.clone(),
                    cancelled,
                }));
            }
        }
        Ok(RestoreResult { kind: parsed.kind.into(), restored, failed, elevated: true })
    }

    /// One backup folder, for good.
    pub fn delete(&self, id: &str) -> DeleteResult {
        let Some(parsed) = parse_backup_id(id).filter(|p| self.dir_of(p).is_dir()) else {
            return DeleteResult { deleted: false, freed_bytes: 0 };
        };
        let dir = self.dir_of(&parsed);
        let freed_bytes = folder_size(&dir);
        match std::fs::remove_dir_all(&dir) {
            Ok(()) => DeleteResult { deleted: true, freed_bytes },
            Err(_) => DeleteResult { deleted: false, freed_bytes: 0 },
        }
    }
}
