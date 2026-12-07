//! What the game launchers know about their own installs: Steam's app
//! manifests, Epic's `.item` files and GOG's registry keys
//! (`steamApps.js`, `epicApps.js`, `gogApps.js`, `launcherMatch.js`). Used
//! for sizes and versions of the programs whose registry entry has none.
//! These launchers add no rows of their own to the list in 3.x either.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::model::Program;
use super::paths::{norm_path, parse_uninstaller_path};

/* ------------------------------------------------------------------ Steam */

/// The Steam app id in a game's uninstall command. Every Steam game
/// registers the identical `steam://uninstall/<id>` command, so the id is
/// the only thing telling one entry from another.
pub fn parse_steam_app_id(uninstall_string: &str) -> Option<String> {
    let lower = uninstall_string.to_ascii_lowercase();
    let at = lower.find("steam://uninstall/")? + "steam://uninstall/".len();
    let digits: String = lower[at..].chars().take_while(char::is_ascii_digit).collect();
    (!digits.is_empty()).then_some(digits)
}

/// `"key" "value"` out of Valve's KeyValues text. Not a full VDF parser:
/// these files are flat enough that matching the key directly is harder to
/// break than a parser on an unexpected nesting.
fn read_key(text: &str, key: &str) -> Option<String> {
    // ASCII-only lowering keeps byte offsets identical to `text`.
    let lower = text.to_ascii_lowercase();
    let needle = format!("\"{}\"", key.to_ascii_lowercase());
    let mut from = 0;
    while let Some(at) = lower[from..].find(&needle) {
        let after = from + at + needle.len();
        let rest = text[after..].trim_start();
        if let Some(rest) = rest.strip_prefix('"') {
            return rest.split('"').next().map(str::to_owned);
        }
        from = after;
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamManifest {
    pub appid: String,
    pub name: Option<String>,
    pub installdir: Option<String>,
    /// Steam's own accounting; a game queued or downloading reports 0, which
    /// is not a size worth putting in place of a blank.
    pub size_bytes: Option<u64>,
}

pub fn parse_app_manifest(text: &str) -> Option<SteamManifest> {
    if !text.contains("\"AppState\"") {
        return None;
    }
    let appid = read_key(text, "appid").filter(|a| !a.is_empty())?;
    let size = read_key(text, "SizeOnDisk").and_then(|s| s.parse::<u64>().ok()).filter(|s| *s > 0);
    Some(SteamManifest {
        appid,
        name: read_key(text, "name"),
        installdir: read_key(text, "installdir"),
        size_bytes: size,
    })
}

/// Every library path in `libraryfolders.vdf` (libraries are routinely on
/// other drives). The format escapes backslashes.
pub fn parse_library_paths(text: &str) -> Vec<String> {
    let mut paths = Vec::new();
    let lower = text.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find("\"path\"") {
        let after = from + at + "\"path\"".len();
        if let Some(rest) = text[after..].trim_start().strip_prefix('"')
            && let Some(value) = rest.split('"').next().filter(|v| !v.is_empty())
        {
            paths.push(value.replace("\\\\", "\\"));
        }
        from = after;
    }
    paths
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamApp {
    pub size_bytes: Option<u64>,
    pub name: Option<String>,
    /// Where the game lives, so Steam's own entry can leave it out instead
    /// of counting every game as part of Steam.
    pub path: Option<String>,
}

/// Every installed Steam app, by app id. Located from Steam's own uninstall
/// entry rather than a hardcoded Program Files path: people move it.
pub fn read_steam_apps(steam_root: Option<&str>) -> HashMap<String, SteamApp> {
    let mut apps = HashMap::new();
    let Some(root) = steam_root else { return apps };
    let mut libraries = vec![root.to_owned()];
    if let Ok(vdf) = std::fs::read_to_string(Path::new(root).join("steamapps").join("libraryfolders.vdf")) {
        let parsed = parse_library_paths(&vdf);
        if !parsed.is_empty() {
            libraries = parsed;
        }
    }
    for library in libraries {
        let steamapps = Path::new(&library).join("steamapps");
        let Ok(entries) = std::fs::read_dir(&steamapps) else { continue };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            let is_manifest = name
                .strip_prefix("appmanifest_")
                .and_then(|rest| rest.strip_suffix(".acf"))
                .is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()));
            if !is_manifest {
                continue;
            }
            let Some(manifest) = std::fs::read_to_string(entry.path()).ok().and_then(|t| parse_app_manifest(&t)) else {
                continue;
            };
            // An empty installdir is no folder (3.x: null), not `common` itself.
            let path = manifest
                .installdir
                .as_ref()
                .filter(|d| !d.is_empty())
                .map(|d| steamapps.join("common").join(d).to_string_lossy().into_owned());
            apps.insert(manifest.appid, SteamApp { size_bytes: manifest.size_bytes, name: manifest.name, path });
        }
    }
    apps
}

/// Steam's install folder, taken from its own uninstall entry.
pub fn steam_root_from(programs: &[Program]) -> Option<String> {
    let steam = programs.iter().find(|p| p.name.eq_ignore_ascii_case("steam"))?;
    if let Some(location) = steam.install_location.as_deref().filter(|l| !l.is_empty()) {
        return Some(location.trim_end_matches(['\\', '/']).to_owned());
    }
    let exe = parse_uninstaller_path(steam.uninstall_string.as_deref()?).executable?;
    PathBuf::from(exe).parent().map(|p| p.to_string_lossy().into_owned())
}

/* ------------------------------------------------------------- Epic, GOG */

/// One launcher-recorded game: Epic gives a size outright, GOG a folder
/// (and the only version any launcher records).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LauncherApp {
    pub name: Option<String>,
    pub display_name: Option<String>,
    pub install_location: String,
    pub size_bytes: Option<u64>,
    pub version: Option<String>,
}

fn clean_location(path: &str) -> String {
    path.replace('/', "\\").trim_end_matches('\\').to_owned()
}

/// JavaScript's truthiness of a JSON value (3.x tests `bIsIncompleteInstall` with `if`).
fn js_truthy(v: &serde_json::Value) -> bool {
    match v {
        serde_json::Value::Null => false,
        serde_json::Value::Bool(b) => *b,
        serde_json::Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        serde_json::Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// `Number(value)` for a JSON number or a numeric string.
fn js_number(v: &serde_json::Value) -> Option<f64> {
    match v {
        serde_json::Value::Number(n) => n.as_f64(),
        serde_json::Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// One Epic `.item` manifest. Epic writes InstallLocation with forward
/// slashes, normalized here so it matches the one Windows records. An
/// interrupted install reports the size it was aiming for, so it is skipped.
pub fn parse_epic_manifest(text: &str) -> Option<LauncherApp> {
    let raw: serde_json::Value = serde_json::from_str(text).ok()?;
    if js_truthy(&raw["bIsIncompleteInstall"]) {
        return None;
    }
    let location = raw["InstallLocation"].as_str().filter(|l| !l.is_empty())?;
    let size = js_number(&raw["InstallSize"]).filter(|s| s.is_finite() && *s > 0.0).map(|s| s as u64);
    let app_name = raw["AppName"].as_str().filter(|s| !s.is_empty()).map(str::to_owned);
    let display = raw["DisplayName"].as_str().filter(|s| !s.is_empty()).map(str::to_owned).or_else(|| app_name.clone());
    Some(LauncherApp {
        name: app_name,
        display_name: display,
        install_location: clean_location(location),
        size_bytes: size,
        version: None,
    })
}

pub fn epic_manifest_dir() -> PathBuf {
    let program_data = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".to_owned());
    Path::new(&program_data).join("Epic").join("EpicGamesLauncher").join("Data").join("Manifests")
}

/// Every game the Epic launcher has installed; empty when it is not there.
pub fn read_epic_apps() -> Vec<LauncherApp> {
    let Ok(entries) = std::fs::read_dir(epic_manifest_dir()) else { return Vec::new() };
    entries
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().to_lowercase().ends_with(".item"))
        .filter_map(|e| std::fs::read_to_string(e.path()).ok().and_then(|t| parse_epic_manifest(&t)))
        .collect()
}

/// A GOG registry row: `path` or `workingDir` is the game's folder.
#[derive(Debug, Clone, Default)]
pub struct GogRaw {
    pub game_name: String,
    pub path: String,
    pub working_dir: String,
    pub ver: String,
}

pub fn normalize_gog_game(raw: &GogRaw) -> Option<LauncherApp> {
    let folder = if raw.path.is_empty() { raw.working_dir.trim() } else { raw.path.trim() };
    if folder.is_empty() {
        return None;
    }
    Some(LauncherApp {
        name: (!raw.game_name.is_empty()).then(|| raw.game_name.clone()),
        display_name: None,
        install_location: clean_location(folder),
        size_bytes: None,
        version: Some(raw.ver.trim().to_owned()).filter(|v| !v.is_empty()),
    })
}

/// Every GOG game on this machine, from the registry: the keys exist for
/// Galaxy and for GOG's offline installers, which Galaxy's database does not
/// cover. Both hives, because 32-bit builds land in WOW6432Node.
#[cfg(windows)]
pub fn read_gog_apps() -> Vec<LauncherApp> {
    use crate::winreg::{Key, Root, Value};
    let as_text = |v: Option<Value>| match v {
        Some(Value::Str(s)) => s,
        Some(Value::Dword(d)) => d.to_string(),
        _ => String::new(),
    };
    let mut apps = Vec::new();
    for path in [r"SOFTWARE\WOW6432Node\GOG.com\Games", r"SOFTWARE\GOG.com\Games"] {
        let Some(parent) = Key::open(Root::LocalMachine, path) else { continue };
        for id in parent.subkey_names() {
            let Some(key) = parent.open_sub(&id) else { continue };
            let raw = GogRaw {
                game_name: as_text(key.value("gameName")),
                path: as_text(key.value("path")),
                working_dir: as_text(key.value("workingDir")),
                ver: as_text(key.value("ver")),
            };
            if raw.game_name.is_empty() && raw.path.is_empty() {
                continue;
            }
            apps.extend(normalize_gog_game(&raw));
        }
    }
    apps
}

#[cfg(not(windows))]
pub fn read_gog_apps() -> Vec<LauncherApp> {
    Vec::new()
}

fn normalize_name(value: &str) -> String {
    value.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect()
}

/// The launcher's record for an installed program: by location first (two
/// records naming one folder are one installation), then by an EXACT
/// normalized name. A wrong match puts one game's size on another's row, so
/// "Fortnite" must not match "Fortnite Festival Companion".
pub fn match_launcher_app<'a>(program: &Program, apps: &'a [LauncherApp]) -> Option<&'a LauncherApp> {
    if let Some(location) = program.install_location.as_deref().map(norm_path).filter(|l| !l.is_empty())
        && let Some(found) = apps.iter().find(|a| norm_path(&a.install_location) == location)
    {
        return Some(found);
    }
    let name = normalize_name(&program.name);
    if name.is_empty() {
        return None;
    }
    apps.iter().find(|a| {
        let app_name = normalize_name(a.display_name.as_deref().or(a.name.as_deref()).unwrap_or(""));
        !app_name.is_empty() && app_name == name
    })
}
