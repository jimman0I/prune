//! Chocolatey packages, read straight from Chocolatey's own folder
//! (`services/chocolateyApps.js`).
//!
//! A package that ran a real installer leaves a normal Add/Remove entry the
//! list already shows, and Chocolatey records which one in
//! `.chocolatey\<id>.<version>\.registry`: those entries are only tagged as
//! Chocolatey's. Every other package (metapackages, extensions, shims,
//! portable tools) has no entry at all and becomes a row of its own. Plain
//! file reads, no `choco` process: listing must work without starting it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::model::{Program, Source};

pub fn chocolatey_root() -> PathBuf {
    if let Some(root) = std::env::var_os("ChocolateyInstall").filter(|r| !r.is_empty()) {
        return PathBuf::from(root);
    }
    let data =
        std::env::var("ProgramData").ok().filter(|d| !d.is_empty()).unwrap_or_else(|| r"C:\ProgramData".to_owned());
    Path::new(&data).join("chocolatey")
}

/// CDATA sections unwrapped in one pass (their content is not scanned again),
/// then the five entities with `&amp;` last, then trimmed.
fn decode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("<![CDATA[") {
        let after = &rest[start + 9..];
        let Some(len) = after.find("]]>") else { break };
        out.push_str(&rest[..start]);
        out.push_str(&after[..len]);
        rest = &after[len + 3..];
    }
    out.push_str(rest);
    out.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
        .trim()
        .to_owned()
}

/// The text of the first `<name>...</name>`, tag names matched without case.
/// ASCII lowercasing only: it keeps every byte offset, which Unicode
/// lowercasing does not.
fn tag(xml: &str, name: &str) -> String {
    let lower = xml.to_ascii_lowercase();
    let (open, close) = (format!("<{name}>"), format!("</{name}>"));
    let Some(start) = lower.find(&open) else { return String::new() };
    let start = start + open.len();
    lower[start..].find(&close).map(|len| decode(&xml[start..start + len])).unwrap_or_default()
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Nuspec {
    pub id: String,
    pub version: String,
    pub title: String,
    pub authors: String,
    pub summary: String,
}

/// The fields of a `.nuspec` the list uses, or `None` when it is not one.
pub fn parse_nuspec(xml: &str) -> Option<Nuspec> {
    if !xml.to_ascii_lowercase().contains("<metadata>") {
        return None;
    }
    let id = tag(xml, "id");
    (!id.is_empty()).then(|| Nuspec {
        id,
        version: tag(xml, "version"),
        title: tag(xml, "title"),
        authors: tag(xml, "authors"),
        summary: tag(xml, "summary"),
    })
}

/// The uninstall-key paths in a `.registry` snapshot.
pub fn parse_registry_snapshot(xml: &str) -> Vec<String> {
    let lower = xml.to_ascii_lowercase();
    let mut keys = Vec::new();
    let mut from = 0;
    while let Some(at) = lower[from..].find("<keypath>") {
        let start = from + at + "<keypath>".len();
        let Some(len) = lower[start..].find("</keypath>") else { break };
        let key = decode(&xml[start..start + len]);
        if !key.is_empty() {
            keys.push(key);
        }
        from = start + len;
    }
    keys
}

/// A registry key path in one comparable spelling: `HKLM`/`HKEY_LOCAL_MACHINE`,
/// with or without a colon, any slash, any case (`canonicalKeyPath`).
pub fn canonical_key_path(path: &str) -> String {
    let collapsed: String = {
        let mut out = String::new();
        let mut last_sep = false;
        for c in path.trim().chars() {
            let sep = c == '\\' || c == '/';
            if sep && last_sep {
                continue;
            }
            out.push(if sep { '\\' } else { c });
            last_sep = sep;
        }
        out.trim_end_matches('\\').to_owned()
    };
    let upper = collapsed.to_uppercase();
    for (long, short) in [
        ("HKEY_LOCAL_MACHINE", "HKLM"),
        ("HKEY_CURRENT_USER", "HKCU"),
        ("HKEY_CLASSES_ROOT", "HKCR"),
        ("HKEY_USERS", "HKU"),
        ("HKEY_CURRENT_CONFIG", "HKCC"),
    ] {
        if let Some(rest) = upper.strip_prefix(long) {
            return format!("{short}{}", rest.strip_prefix(':').unwrap_or(rest));
        }
    }
    for short in ["HKLM", "HKCU", "HKCR", "HKU", "HKCC"] {
        if let Some(rest) = upper.strip_prefix(short) {
            return format!("{short}{}", rest.strip_prefix(':').unwrap_or(rest));
        }
    }
    upper
}

#[derive(Debug, Clone, Default)]
pub struct Package {
    pub meta: Nuspec,
    pub folder: String,
    pub size_bytes: u64,
    pub registry_keys: Vec<String>,
}

/// A file as text the way Node reads "utf8": bad bytes become U+FFFD, not an error.
fn read_text(path: &Path) -> Option<String> {
    std::fs::read(path).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// Every installed package. Empty when Chocolatey is not there.
pub fn read_packages(root: &Path) -> Vec<Package> {
    let Ok(dirs) = std::fs::read_dir(root.join("lib")) else { return Vec::new() };
    let mut packages = Vec::new();
    for dir in dirs.flatten().filter(|d| d.file_type().is_ok_and(|t| t.is_dir())) {
        let folder = dir.path();
        let nuspec = std::fs::read_dir(&folder).ok().and_then(|entries| {
            entries.flatten().find(|e| e.file_name().to_string_lossy().to_lowercase().ends_with(".nuspec"))
        });
        let Some(meta) = nuspec.and_then(|f| read_text(&f.path())).and_then(|t| parse_nuspec(&t)) else { continue };
        let registry_keys =
            read_text(&root.join(".chocolatey").join(format!("{}.{}", meta.id, meta.version)).join(".registry"))
                .map(|t| parse_registry_snapshot(&t))
                .unwrap_or_default();
        let folder_text = folder.to_string_lossy().into_owned();
        #[cfg(windows)]
        let size_bytes = super::walk::measure_directory(&folder_text, 200_000, std::time::Duration::from_secs(8));
        #[cfg(not(windows))]
        let size_bytes = 0;
        packages.push(Package { meta, folder: folder_text, size_bytes, registry_keys });
    }
    packages
}

/// The packages with no Add/Remove entry of their own, as rows.
pub fn chocolatey_rows(packages: &[Package]) -> Vec<Program> {
    packages
        .iter()
        .filter(|p| p.registry_keys.is_empty())
        .map(|p| Program {
            // Prefixed like the Store rows, so an id never collides with a registry key name.
            id: format!("chocolatey:{}", p.meta.id),
            name: if p.meta.title.is_empty() { p.meta.id.clone() } else { p.meta.title.clone() },
            publisher: p.meta.authors.clone(),
            version: p.meta.version.clone(),
            install_location: Some(p.folder.clone()),
            size_bytes: Some(p.size_bytes),
            chocolatey_id: Some(p.meta.id.clone()),
            source: Source::Chocolatey,
            ..Program::default()
        })
        .collect()
}

/// `{ programId: packageId }` for every listed program a package installed,
/// matched on the Add/Remove key Chocolatey recorded for it.
pub fn managed_programs(packages: &[Package], programs: &[Program]) -> HashMap<String, String> {
    let by_key: HashMap<String, &str> = packages
        .iter()
        .flat_map(|p| p.registry_keys.iter().map(move |k| (canonical_key_path(k), p.meta.id.as_str())))
        .collect();
    programs
        .iter()
        .filter_map(|p| {
            Some((p.id.clone(), (*by_key.get(&canonical_key_path(p.registry_key.as_deref()?))?).to_owned()))
        })
        .collect()
}
