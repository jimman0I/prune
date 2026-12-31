//! Saved scans on disk (3.x `services/savedScans.js`): `<id>.scan.gz` with the
//! folders, `<id>.meta.json` with what a list needs to show. The last two of each
//! drive are kept by themselves when the setting says so; the others are the
//! person's own.
use std::cmp::Reverse;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::archive::{self, Archive};
use super::compare::{self, Comparison};

pub const MAX_SAVED: usize = 50;
pub const AUTO_KEEP: usize = 2;
/// A folder file without its card may be one being written this moment.
const ORPHAN_GRACE: Duration = Duration::from_secs(10 * 60);
/// More than any scan of three million folders: past this it is not one.
const MAX_UNPACKED: u64 = 1 << 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    #[default]
    Fast,
    Crawl,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Meta {
    pub id: String,
    pub label: String,
    pub saved_at: u64,
    pub root: String,
    pub source: Source,
    pub truncated: bool,
    pub total_bytes: u64,
    pub allocated_bytes: Option<u64>,
    pub folders: u64,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub auto: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drive: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capacity_bytes: Option<u64>,
}

/// What to save besides the folders.
#[derive(Debug, Clone, Default)]
pub struct Details {
    pub label: String,
    pub source: Source,
    pub truncated: bool,
}

#[derive(Debug, Clone)]
pub struct Library {
    dir: PathBuf,
}

/// One save at a time: two would both see room for one more.
static SAVING: Mutex<u64> = Mutex::new(0);

pub fn is_id(id: &str) -> bool {
    (6..=40).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

impl Library {
    pub fn system() -> Library {
        Library { dir: crate::data_dirs::scans_dir() }
    }

    pub fn at(dir: impl Into<PathBuf>) -> Library {
        Library { dir: dir.into() }
    }

    fn archive_file(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.scan.gz"))
    }

    fn meta_file(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.meta.json"))
    }

    /// Every saved scan, newest first. One damaged card does not hide the rest.
    pub fn list(&self) -> Vec<Meta> {
        let Ok(entries) = std::fs::read_dir(&self.dir) else { return Vec::new() };
        let mut metas: Vec<Meta> = entries
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".meta.json"))
            .filter_map(|e| serde_json::from_slice(&std::fs::read(e.path()).ok()?).ok())
            .filter(|m: &Meta| is_id(&m.id))
            .collect();
        metas.sort_by_key(|m| Reverse(m.saved_at));
        metas
    }

    /// The person's own save.
    pub fn save(&self, archive: Archive, details: &Details) -> Result<Meta, String> {
        let mut last = SAVING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let (archive, folders) = archive::check(archive)?;
        if self.list().iter().filter(|m| !m.auto).count() >= MAX_SAVED {
            return Err(format!("Prune keeps {MAX_SAVED} saved scans. Delete one to save another."));
        }
        self.write(&archive, meta(&archive, folders, details), &mut last)
    }

    /// Remembers a finished scan of a drive and lets go of the oldest one.
    pub fn save_auto(
        &self,
        drive: char,
        capacity: Option<u64>,
        archive: Archive,
        details: &Details,
    ) -> Result<Meta, String> {
        if !drive.is_ascii_alphabetic() {
            return Err("An automatic scan needs a drive letter.".into());
        }
        let mut last = SAVING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let (archive, folders) = archive::check(archive)?;
        let letter = drive.to_ascii_uppercase();
        if archive.root.name.trim_end_matches(['\\', '/']).to_ascii_uppercase() != format!("{letter}:") {
            return Err("That scan is not of the drive it was saved for.".into());
        }
        let meta = Meta {
            auto: true,
            drive: Some(letter.to_string()),
            capacity_bytes: capacity.filter(|c| *c > 0),
            ..meta(&archive, folders, details)
        };
        let saved = self.write(&archive, meta, &mut last)?;
        self.prune_auto(letter);
        self.sweep_orphans();
        Ok(saved)
    }

    fn write(&self, archive: &Archive, meta: Meta, last: &mut u64) -> Result<Meta, String> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        *last = now.max(*last + 1);
        let id = format!("{}{}", base36(*last), random_hex());
        let meta = Meta { id: id.clone(), saved_at: *last, ..meta };
        let files = || -> std::io::Result<()> {
            std::fs::create_dir_all(&self.dir)?;
            let file = std::io::BufWriter::new(std::fs::File::create(self.archive_file(&id))?);
            let gz = flate2::write::GzEncoder::new(file, flate2::Compression::default());
            // The JSON comes a few bytes at a time, and each would be a call of its own to pack.
            let mut json = std::io::BufWriter::with_capacity(1 << 16, gz);
            serde_json::to_writer(&mut json, archive)?;
            json.into_inner()?.finish()?.flush()?;
            // The card last: without one there is nothing to list.
            std::fs::write(self.meta_file(&id), serde_json::to_vec(&meta)?)
        };
        files().map_err(|e| {
            self.delete(&id);
            e.to_string()
        })?;
        Ok(meta)
    }

    fn prune_auto(&self, letter: char) {
        let mut intact = 0;
        for m in self.list().iter().filter(|m| m.is_auto_of(letter)) {
            if self.archive_file(&m.id).exists() {
                intact += 1;
                if intact <= AUTO_KEEP {
                    continue;
                }
            }
            self.delete(&m.id);
        }
    }

    fn sweep_orphans(&self) {
        let Ok(entries) = std::fs::read_dir(&self.dir) else { return };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some(id) = name.strip_suffix(".scan.gz") else { continue };
            let old = entry
                .metadata()
                .and_then(|m| m.modified())
                .is_ok_and(|t| t.elapsed().is_ok_and(|age| age > ORPHAN_GRACE));
            if old && !self.meta_file(id).exists() {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }

    /// Automatic scans whose files are both there, of one drive or all, and the
    /// space they take.
    pub fn list_auto(&self, drive: Option<char>) -> (Vec<Meta>, u64) {
        let mut bytes = 0;
        let mut metas = self.list();
        metas.retain(|m| {
            if !m.auto || drive.is_some_and(|d| !m.is_auto_of(d)) {
                return false;
            }
            let size = |p: &Path| std::fs::metadata(p).map(|f| f.len()).ok();
            let Some((a, b)) = size(&self.archive_file(&m.id)).zip(size(&self.meta_file(&m.id))) else {
                return false;
            };
            bytes += a + b;
            true
        });
        (metas, bytes)
    }

    pub fn delete_auto(&self) -> usize {
        self.list().iter().filter(|m| m.auto && self.delete(&m.id)).count()
    }

    pub fn load(&self, id: &str) -> Option<(Meta, Archive)> {
        if !is_id(id) {
            return None;
        }
        let meta: Meta = serde_json::from_slice(&std::fs::read(self.meta_file(id)).ok()?).ok()?;
        let file = std::io::BufReader::new(std::fs::File::open(self.archive_file(id)).ok()?);
        let mut json = Vec::new();
        flate2::read::GzDecoder::new(file).take(MAX_UNPACKED).read_to_end(&mut json).ok()?;
        Some((meta, archive::parse(&json).ok()?.0))
    }

    pub fn delete(&self, id: &str) -> bool {
        // Both, whatever the first says.
        is_id(id)
            && [self.meta_file(id), self.archive_file(id)]
                .iter()
                .fold(false, |gone, p| std::fs::remove_file(p).is_ok() | gone)
    }

    /// Two saved scans side by side, the older one first whichever way they came.
    pub fn compare(&self, a: &str, b: &str) -> Option<(Meta, Meta, Comparison)> {
        let (a, b) = (self.load(a)?, self.load(b)?);
        let (older, newer) = if a.0.saved_at <= b.0.saved_at { (a, b) } else { (b, a) };
        let mut comparison = compare::compare(&older.1, &newer.1, compare::LIMIT);
        compare::date_growth(&mut comparison, &newer.1, newer.0.saved_at);
        Some((older.0, newer.0, comparison))
    }
}

impl Meta {
    pub fn is_auto_of(&self, letter: char) -> bool {
        self.auto && self.drive.as_deref().is_some_and(|d| d.eq_ignore_ascii_case(letter.encode_utf8(&mut [0; 4])))
    }
}

fn meta(archive: &Archive, folders: u64, details: &Details) -> Meta {
    let label: String = details.label.replace(|c: char| u32::from(c) < 0x20, " ").trim().chars().take(120).collect();
    Meta {
        label: if label.is_empty() { archive.root.name.to_string() } else { label },
        root: archive.root.name.to_string(),
        source: details.source,
        truncated: details.truncated,
        total_bytes: archive.root.size,
        allocated_bytes: archive.root.allocated,
        folders,
        ..Meta::default()
    }
}

fn base36(mut n: u64) -> String {
    let mut out = Vec::new();
    while n > 0 {
        out.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(n % 36) as usize]);
        n /= 36;
    }
    out.iter().rev().map(|b| char::from(*b)).collect()
}

fn random_hex() -> String {
    use std::hash::{BuildHasher, Hasher};
    // The standard library's own random seed, new for every one of these.
    let n = std::collections::hash_map::RandomState::new().build_hasher().finish();
    format!("{:08x}", n as u32)
}
