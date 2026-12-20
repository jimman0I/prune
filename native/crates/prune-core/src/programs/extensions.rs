//! Browser extensions, which no uninstall list mentions anywhere
//! (`services/browserExtensions.js`, `firefoxExtensions.js`): 33 of them on
//! the machine this was written on. Pure filesystem work.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::model::{Program, Source};

/// The Chromium-family browsers. All store extensions identically:
/// `<User Data>\<Profile>\Extensions\<id>\<version>\manifest.json`.
const CHROMIUM: [(&str, &str, &str, &str); 5] = [
    ("brave", "Brave", "LOCALAPPDATA", r"BraveSoftware\Brave-Browser\User Data"),
    ("chrome", "Chrome", "LOCALAPPDATA", r"Google\Chrome\User Data"),
    ("edge", "Edge", "LOCALAPPDATA", r"Microsoft\Edge\User Data"),
    ("vivaldi", "Vivaldi", "LOCALAPPDATA", r"Vivaldi\User Data"),
    ("opera", "Opera", "APPDATA", r"Opera Software\Opera Stable"),
];

/// The Gecko browsers keep one JSON index per profile instead of a folder per
/// extension. 3.x's reader for these was never run against a real profile
/// (none existed on its machine), so it fails closed: anything that does not
/// match what is expected is dropped, never guessed at.
const GECKO: [(&str, &str, &str, &str); 5] = [
    ("firefox", "Firefox", "APPDATA", r"Mozilla\Firefox"),
    ("librewolf", "LibreWolf", "APPDATA", "LibreWolf"),
    ("waterfox", "Waterfox", "APPDATA", "Waterfox"),
    ("zen", "Zen", "APPDATA", "zen"),
    ("seamonkey", "SeaMonkey", "APPDATA", r"Mozilla\SeaMonkey"),
];

/// Shipped by the browser itself: nobody chose them and they cannot be removed.
const BUILT_IN: [&str; 2] = ["nmmhkkegccagdldgiimedpiccmgmieda", "pkedcjkdefgpdelpbcmbmeomcjbeemfm"];

/// Resolves a manifest name that points at a localised string
/// (`__MSG_extName__`). Like 3.x it tries the key as written, then lowercased.
pub fn resolve_extension_name(raw_name: &str, messages: Option<&Value>) -> Option<String> {
    let name = raw_name.trim();
    let Some(key) = name.strip_prefix("__MSG_").and_then(|n| n.strip_suffix("__")).filter(|k| !k.is_empty()) else {
        return Some(name.to_owned()).filter(|n| !n.is_empty());
    };
    let messages = messages?.as_object()?;
    // 3.x: the key as written, else the key lowercased (`messages[key] ?? messages[key.toLowerCase()]`).
    let found = messages.get(key).filter(|v| !v.is_null()).or_else(|| messages.get(&key.to_lowercase()));
    found?["message"].as_str().map(str::trim).filter(|m| !m.is_empty()).map(str::to_owned)
}

/// `Number.parseInt(s, 10) || 0`: optional sign and the leading digits, else 0.
fn js_parse_int(s: &str) -> i64 {
    let s = s.trim_start();
    let (negative, digits) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let end = digits.bytes().take_while(u8::is_ascii_digit).count();
    let value = digits[..end].parse::<i64>().unwrap_or(if end == 0 { 0 } else { i64::MAX });
    if negative { -value } else { value }
}

/// Compared numerically per segment, or "1.0.10" sorts below "1.0.9".
fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let seg = |s: &str| s.split(['.', '_']).map(js_parse_int).collect::<Vec<_>>();
    let (x, y) = (seg(a), seg(b));
    (0..x.len().max(y.len()))
        .map(|i| x.get(i).unwrap_or(&0).cmp(y.get(i).unwrap_or(&0)))
        .find(|o| o.is_ne())
        .unwrap_or(std::cmp::Ordering::Equal)
}

/// The newest version folder: an extension keeps old versions beside the
/// current one after an update. Of equal versions the first listed wins
/// (3.x sorts stably and takes the head).
pub fn newest_version_dir(names: &[String]) -> Option<String> {
    let mut best: Option<&String> = None;
    for name in names.iter().filter(|n| !n.is_empty()) {
        if best.is_none_or(|b| compare_versions(name, b).is_gt()) {
            best = Some(name);
        }
    }
    best.cloned()
}
fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_str(&String::from_utf8_lossy(&std::fs::read(path).ok()?)).ok()
}

fn directories(path: &Path) -> Vec<String> {
    std::fs::read_dir(path)
        .map(|e| {
            e.flatten()
                .filter(|d| d.file_type().is_ok_and(|t| t.is_dir()))
                .map(|d| d.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default()
}

fn folder_size(path: &Path) -> u64 {
    #[cfg(windows)]
    return super::walk::measure_folder(&path.to_string_lossy(), &[]);
    #[cfg(not(windows))]
    {
        let _ = path;
        0
    }
}

/// The two folders browsers keep their data under (`LOCALAPPDATA`, `APPDATA`).
/// A parameter so a test can point them at a temp folder.
#[derive(Debug, Clone, Default)]
pub struct Roots {
    pub local: Option<PathBuf>,
    pub roaming: Option<PathBuf>,
}

impl Roots {
    pub fn from_env() -> Self {
        let dir = |var: &str| std::env::var_os(var).filter(|v| !v.is_empty()).map(PathBuf::from);
        Self { local: dir("LOCALAPPDATA"), roaming: dir("APPDATA") }
    }

    fn get(&self, var: &str) -> Option<PathBuf> {
        if var == "LOCALAPPDATA" { self.local.clone() } else { self.roaming.clone() }
    }
}

/// A Chromium extension id: 32 letters from a to p, nothing else.
pub fn is_chromium_id(value: &str) -> bool {
    value.len() == 32 && value.bytes().all(|b| (b'a'..=b'p').contains(&b))
}

/// The address of an extension's own page, for "Copy page address"
/// (`services/extensionPage.js`). Prune never starts a browser: a program that
/// launches one with a profile argument looks like a credential stealer to
/// antivirus, so the person pastes this into the browser's address bar.
/// Chromium browsers get a per-extension address, Gecko browsers the add-ons
/// page. `None` for a browser it does not know or an id that is not an id.
pub fn extension_page_address(browser: &str, extension_id: &str) -> Option<String> {
    let scheme = match browser {
        "Chrome" => "chrome",
        "Edge" => "edge",
        "Brave" => "brave",
        "Vivaldi" => "vivaldi",
        "Opera" => "opera",
        "Firefox" | "LibreWolf" | "Waterfox" | "Zen" | "SeaMonkey" => return Some("about:addons".to_owned()),
        _ => return None,
    };
    is_chromium_id(extension_id).then(|| format!("{scheme}://extensions/?id={extension_id}"))
}

fn read_chromium_extension(
    browser: (&str, &str),
    profile: &str,
    extension_id: &str,
    extensions_dir: &Path,
) -> Option<Program> {
    let folder = extensions_dir.join(extension_id);
    let version_dir = newest_version_dir(&directories(&folder))?;
    let root = folder.join(&version_dir);
    let manifest = read_json(&root.join("manifest.json"))?;
    let raw_name = manifest["name"].as_str()?;
    let name = if raw_name.starts_with("__MSG_") {
        let locale = manifest["default_locale"].as_str().filter(|l| !l.is_empty()).unwrap_or("en");
        resolve_extension_name(raw_name, read_json(&root.join("_locales").join(locale).join("messages.json")).as_ref())
    } else {
        resolve_extension_name(raw_name, None)
    }?;
    Some(Program {
        id: format!("extension:{}:{profile}:{extension_id}", browser.0),
        name,
        version: manifest["version"].as_str().unwrap_or("").to_owned(),
        browser: Some(browser.1.to_owned()),
        extension_id: Some(extension_id.to_owned()),
        // Every version folder, not just the newest: the old ones are still on disk.
        size_bytes: Some(folder_size(&folder)),
        install_location: Some(folder.to_string_lossy().into_owned()),
        source: Source::Extension,
        ..Program::default()
    })
}

/// Node's `path.win32.isAbsolute`: a leading separator, or a drive letter and a separator.
fn is_absolute(path: &str) -> bool {
    let b = path.as_bytes();
    matches!(b.first(), Some(b'/' | b'\\'))
        || (b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'/' | b'\\'))
}

/// Profile directories named in a `profiles.ini`: `[ProfileN]` sections with
/// `Path=` and `IsRelative=`. Gecko writes forward slashes even on Windows.
pub fn parse_profiles_ini(text: &str, base: &Path) -> Vec<PathBuf> {
    let (mut profiles, mut path, mut relative): (Vec<PathBuf>, Option<String>, bool) = (Vec::new(), None, true);
    let flush = |path: &mut Option<String>, relative: &mut bool, profiles: &mut Vec<PathBuf>| {
        if let Some(p) = path.take().filter(|p| !p.is_empty()) {
            profiles.push(if *relative && !is_absolute(&p) { base.join(p) } else { PathBuf::from(p) });
        }
        *relative = true;
    };
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            flush(&mut path, &mut relative, &mut profiles);
        } else if let Some((key, value)) = line.split_once('=') {
            match key.trim().to_lowercase().as_str() {
                "path" => path = Some(value.trim().replace('/', "\\")),
                "isrelative" => relative = value.trim() != "0",
                _ => {}
            }
        }
    }
    flush(&mut path, &mut relative, &mut profiles);
    profiles
}

/// One add-on from `extensions.json`, or `None`: it needs an id, a user
/// install location and a name, and themes, dictionaries and language packs
/// are not extensions.
pub fn normalize_firefox_addon(raw: &Value) -> Option<(String, String, String, Option<String>, bool)> {
    if raw["location"].as_str()? != "app-profile" {
        return None;
    }
    // JS truthiness: any set `type` other than "extension" (a theme, dictionary, language pack) is out.
    let typed = match &raw["type"] {
        Value::Null | Value::Bool(false) => false,
        Value::String(t) => !t.is_empty(),
        Value::Number(n) => n.as_f64() != Some(0.0),
        _ => true,
    };
    if typed && raw["type"].as_str() != Some("extension") {
        return None;
    }
    let id = raw["id"].as_str()?.trim().to_owned();
    let name = raw["defaultLocale"]["name"].as_str()?.trim().to_owned();
    if id.is_empty() || name.is_empty() {
        return None;
    }
    let version = raw["version"].as_str().unwrap_or("").to_owned();
    let path = raw["path"].as_str().filter(|p| !p.is_empty()).map(str::to_owned);
    // A disabled add-on is still installed and still on disk.
    let enabled = raw["active"].as_bool() != Some(false) && raw["userDisabled"].as_bool() != Some(true);
    Some((id, name, version, path, enabled))
}

fn read_firefox_extensions(roots: &Roots) -> Vec<Program> {
    let mut found = Vec::new();
    for (id, name, var, rel) in GECKO {
        let Some(base) = roots.get(var).map(|b| b.join(rel)) else { continue };
        let mut profiles = std::fs::read_to_string(base.join("profiles.ini"))
            .map(|t| parse_profiles_ini(&t, &base))
            .unwrap_or_default();
        if profiles.is_empty() {
            profiles = directories(&base.join("Profiles")).into_iter().map(|d| base.join("Profiles").join(d)).collect();
        }
        for profile in profiles {
            let index = read_json(&profile.join("extensions.json"));
            for raw in index.as_ref().and_then(|i| i["addons"].as_array()).into_iter().flatten() {
                let Some((addon_id, addon_name, version, path, enabled)) = normalize_firefox_addon(raw) else {
                    continue;
                };
                let location =
                    path.map_or_else(|| profile.join("extensions").join(format!("{addon_id}.xpi")), PathBuf::from);
                let size = if location.is_file() {
                    std::fs::metadata(&location).map_or(0, |m| m.len())
                } else {
                    folder_size(&location)
                };
                found.push(Program {
                    id: format!("extension:{id}:{}:{addon_id}", profile.to_string_lossy()),
                    name: addon_name,
                    version,
                    browser: Some(name.to_owned()),
                    extension_id: Some(addon_id),
                    enabled: Some(enabled),
                    size_bytes: Some(size),
                    install_location: Some(location.to_string_lossy().into_owned()),
                    source: Source::Extension,
                    ..Program::default()
                });
            }
        }
    }
    found
}

/// Every extension in every browser found, largest first. Empty when none
/// are installed, which is not an error.
pub fn list_browser_extensions() -> Vec<Program> {
    list_browser_extensions_in(&Roots::from_env())
}

/// `list_browser_extensions` over the given data folders.
pub fn list_browser_extensions_in(roots: &Roots) -> Vec<Program> {
    let mut found = Vec::new();
    for (id, name, var, rel) in CHROMIUM {
        let Some(user_data) = roots.get(var).map(|b| b.join(rel)) else { continue };
        // "Default" plus "Profile 1", "Profile 2"; everything else is browser state.
        for profile in directories(&user_data).into_iter().filter(|n| {
            n == "Default"
                || n.strip_prefix("Profile ").is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        }) {
            let extensions_dir = user_data.join(&profile).join("Extensions");
            for extension_id in directories(&extensions_dir).into_iter().filter(|e| !BUILT_IN.contains(&e.as_str())) {
                found.extend(read_chromium_extension((id, name), &profile, &extension_id, &extensions_dir));
            }
        }
    }
    found.extend(read_firefox_extensions(roots));
    found.sort_by_key(|e| std::cmp::Reverse(e.size_bytes));
    found
}
