//! Versions for the programs whose registry entry has no DisplayVersion
//! (`services/programVersions.js`, `versionText.js`, `findMainExecutable.js`).
//! 15 of 132 entries here have none, and they are not a random 15: they are
//! overwhelmingly games and clients a launcher installed.

use std::collections::HashMap;

use super::launchers::{
    LauncherApp, SteamApp, match_launcher_app, parse_steam_app_id, read_gog_apps, read_steam_apps, steam_root_from,
};
use super::model::Program;
use super::paths::icon_source_for;

/// Longer than any real version, short enough to exclude prose.
const MAX_LENGTH: usize = 32;
const PLACEHOLDERS: [&str; 5] = ["1.0.0.0", "0.0.0.0", "1.0.0", "0.0.0", "0"];

/// What JavaScript's `trim()` and `\s` count as white space: not Rust's set
/// (U+0085 is out, U+FEFF is in).
fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\u{9}'..='\u{d}'
            | ' '
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    )
}

fn js_trim(text: &str) -> &str {
    text.trim_matches(is_js_space)
}

/// Cleans up an executable's reported version, or `None` when it is not
/// reporting one. Only called for programs with no DisplayVersion, so
/// everything here is a fallback and the bar is high: a blank says "not
/// recorded", which is true; `1.0.0.0` on a game nowhere near 1.0 is a
/// false claim.
pub fn normalize_file_version(raw: &str) -> Option<String> {
    let mut value = js_trim(raw).to_owned();
    // "0, 734, 0, 7340917": the numbers are right and only the punctuation is wrong.
    let parts: Vec<&str> = value.split(',').map(js_trim).collect();
    if parts.len() > 1 && parts.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())) {
        value = parts.join(".");
    }
    if value.len() > 1 && value.as_bytes()[0].eq_ignore_ascii_case(&b'v') && value.as_bytes()[1].is_ascii_digit() {
        value.remove(0);
    }
    // ASCII only (JS's /i would not fold the Kelvin sign into "k" for this word
    // either), and byte-wise so a multi-byte character can never be sliced.
    if value.len() > 7 && value.as_bytes()[..7].eq_ignore_ascii_case(b"version") && value[7..].starts_with(is_js_space)
    {
        value = value[7..].to_owned();
    }
    let value = js_trim(&value);
    // JavaScript counts UTF-16 units.
    if value.is_empty() || value.encode_utf16().count() > MAX_LENGTH {
        return None;
    }
    // A field holding nothing but hex is a commit hash.
    let is_hash = value.len() >= 12 && value.bytes().all(|b| b.is_ascii_hexdigit());
    if is_hash || PLACEHOLDERS.contains(&value) || !value.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    Some(value.to_owned())
}

/// Executables that are in nearly every install directory and never carry
/// the application's own icon or version.
const NOT_THE_APP: [&str; 16] = [
    "unins",
    "uninstall",
    "setup",
    "install",
    "update",
    "upgrade",
    "crashpad",
    "crashreporter",
    "vcredist",
    "dxsetup",
    "dotnet",
    "vc_redist",
    "helper",
    "node",
    "python",
    "7z",
];

fn normalize_name(value: &str) -> String {
    let lower = value.to_lowercase();
    lower.strip_suffix(".exe").unwrap_or(&lower).chars().filter(char::is_ascii_alphanumeric).collect()
}

/// How far down an install directory to look, and how many directories to
/// open in total. Both bounds are load-bearing: `C:\Program Files\Epic Games`
/// is an InstallLocation and also holds every game installed through it.
const MAX_DEPTH: usize = 4;
const MAX_DIRECTORIES: usize = 120;

/// `path.normalize` as Node does it on Windows for the folder this search
/// starts from: `/` becomes `\`, doubled separators collapse and `.` and `..`
/// resolve, so the paths handed back are the ones `path.join` would build.
fn node_normalize(path: &str) -> String {
    let text = path.replace('/', "\\");
    let (prefix, rest) = if let Some(unc) = text.strip_prefix(r"\\") {
        (r"\\", unc)
    } else if text.len() >= 2 && text.as_bytes()[0].is_ascii_alphabetic() && text.as_bytes()[1] == b':' {
        (&text[..2], &text[2..])
    } else {
        ("", text.as_str())
    };
    let absolute = prefix != r"\\" && rest.starts_with('\\');
    let mut parts: Vec<&str> = Vec::new();
    for part in rest.split('\\') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|p| *p != "..") => {
                parts.pop();
            }
            ".." if absolute || prefix == r"\\" => {}
            other => parts.push(other),
        }
    }
    format!("{prefix}{}{}", if absolute { "\\" } else { "" }, parts.join("\\"))
}

/// The executable an install directory is built around, so its icon, version
/// or signature can stand for the program. An exact name match is the answer;
/// otherwise the largest plausible executable (never an uninstaller, setup or
/// updater stub).
#[cfg(windows)]
pub fn find_main_executable(install_location: &str, program_name: &str) -> Option<String> {
    use super::walk::read_dir;
    use std::collections::VecDeque;
    use std::path::Path;
    if js_trim(install_location).is_empty() {
        return None;
    }
    let target = normalize_name(program_name);
    let root = node_normalize(install_location.trim_end_matches(['\\', '/']));
    let mut queue = VecDeque::from([(root, 0usize)]);
    let mut visited = 0;
    let mut best: Option<(String, u64)> = None;
    while let Some((dir, depth)) = queue.pop_front() {
        if visited >= MAX_DIRECTORIES {
            break;
        }
        visited += 1;
        let Some(entries) = read_dir(Path::new(&dir)) else { continue };
        for entry in entries {
            let full = if dir.is_empty() {
                entry.name.clone()
            } else {
                format!(r"{}\{}", dir.trim_end_matches('\\'), entry.name)
            };
            if entry.is_dir {
                if depth < MAX_DEPTH {
                    queue.push_back((full, depth + 1));
                }
                continue;
            }
            let lower = entry.name.to_lowercase();
            if entry.is_link || !lower.ends_with(".exe") {
                continue;
            }
            if !target.is_empty() && normalize_name(&entry.name) == target {
                return Some(full);
            }
            if NOT_THE_APP.iter().any(|p| lower.starts_with(p)) {
                continue;
            }
            if best.as_ref().is_none_or(|(_, size)| entry.size > *size) {
                best = Some((full, entry.size));
            }
        }
    }
    best.map(|(path, _)| path)
}

#[cfg(not(windows))]
pub fn find_main_executable(_: &str, _: &str) -> Option<String> {
    None
}

/// An installer or uninstaller carries its own version, not the
/// application's: reading one handed Ubisoft's anti-cheat its uninstaller's
/// 5.0.2.0 and a Windows shim database Windows' own build number. `inst`
/// rather than `install` so oalinst.exe and sdbinst.exe are caught too.
fn is_application_binary(path: &str) -> bool {
    let lower = path.to_lowercase();
    (lower.ends_with(".exe") || lower.ends_with(".dll"))
        && !["inst", "setup", "deldrv"].iter().any(|bad| lower.contains(bad))
}

/// The file to read a version out of: the vendor's DisplayIcon when it names
/// the application, then the real binary in the install folder. Never the
/// uninstaller.
pub fn version_source_for(program: &Program, folder: Option<&str>) -> Option<String> {
    if let Some(declared) = icon_source_for(program).filter(|d| is_application_binary(&d.path)) {
        return Some(declared.path);
    }
    let executable = find_main_executable(folder.filter(|f| !f.is_empty())?, &program.name)?;
    is_application_binary(&executable).then_some(executable)
}

/// .NET's `FileVersionInfo` (what 3.x's PowerShell read) takes a language table
/// only when it has a non-empty FileVersion; a table holding just a
/// ProductVersion reads back as nothing at all, in both fields. Checked
/// against PowerShell on 4,000 binaries under System32 and Program Files.
pub fn accept_table(file: Option<String>, product: Option<String>) -> Option<(String, String)> {
    file.filter(|f| !f.is_empty()).map(|f| (f, product.unwrap_or_default()))
}

/// `(FileVersion, ProductVersion)` from a file's version resource, the same
/// place Windows' Properties dialog reads. Both are returned and the caller
/// decides: where they differ one is often empty.
pub fn read_version_strings(path: &str) -> Option<(String, String)> {
    read_version_fields(path, ["FileVersion", "ProductVersion"]).map(|[file, product]| (file, product))
}

/// Any fields of a file's version resource, each empty where it has none.
#[cfg(windows)]
pub fn read_version_fields<const N: usize>(path: &str, fields: [&str; N]) -> Option<[String; N]> {
    use std::ffi::c_void;
    use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
    use windows::core::HSTRING;

    let wide = HSTRING::from(path);
    // SAFETY: every pointer handed to the calls below lives for the call, and
    // `block` is sized by GetFileVersionInfoSizeW before it is filled.
    unsafe {
        let size = GetFileVersionInfoSizeW(&wide, None);
        if size == 0 {
            return None;
        }
        let mut block = vec![0u8; size as usize];
        GetFileVersionInfoW(&wide, None, size, block.as_mut_ptr().cast()).ok()?;
        let query = |sub: &str| -> Option<String> {
            let mut ptr: *mut c_void = std::ptr::null_mut();
            let mut len = 0u32;
            let ok = VerQueryValueW(block.as_ptr().cast(), &HSTRING::from(sub), &mut ptr, &mut len);
            if !ok.as_bool() || ptr.is_null() || len == 0 {
                return None;
            }
            let units = std::slice::from_raw_parts(ptr as *const u16, len as usize);
            let end = units.iter().position(|c| *c == 0).unwrap_or(units.len());
            Some(String::from_utf16_lossy(&units[..end]))
        };
        // The file's FIRST translation, then the ones .NET's FileVersionInfo falls back to.
        let mut languages: Vec<String> = Vec::new();
        let mut ptr: *mut c_void = std::ptr::null_mut();
        let mut len = 0u32;
        if VerQueryValueW(block.as_ptr().cast(), &HSTRING::from(r"\VarFileInfo\Translation"), &mut ptr, &mut len)
            .as_bool()
            && !ptr.is_null()
        {
            let pairs = std::slice::from_raw_parts(ptr as *const u16, len as usize / 2);
            languages.extend(pairs.as_chunks::<2>().0.iter().take(1).map(|p| format!("{:04x}{:04x}", p[0], p[1])));
        }
        languages.extend(["040904b0", "040904e4", "04090000"].map(String::from));
        for lang in languages {
            let file = query(&format!(r"\StringFileInfo\{lang}\FileVersion"));
            if accept_table(file, None).is_some() {
                return Some(fields.map(|f| query(&format!(r"\StringFileInfo\{lang}\{f}")).unwrap_or_default()));
            }
        }
        None
    }
}

#[cfg(not(windows))]
pub fn read_version_fields<const N: usize>(_: &str, _: [&str; N]) -> Option<[String; N]> {
    None
}

/// Versions for the programs with none, as `{ id: version }`. A launcher's
/// own record (GOG writes one) beats reading a binary: it is what the
/// launcher shows and what the person will compare against.
pub fn resolve_versions(programs: &[Program]) -> HashMap<String, String> {
    let wanted: Vec<&Program> = programs.iter().filter(|p| p.version.is_empty()).collect();
    if wanted.is_empty() {
        return HashMap::new();
    }
    let steam: HashMap<String, SteamApp> = read_steam_apps(steam_root_from(programs).as_deref());
    let gog: Vec<LauncherApp> = read_gog_apps();
    let mut versions = HashMap::new();
    let mut sources: Vec<(String, String)> = Vec::new();
    for program in wanted {
        if let Some(declared) =
            match_launcher_app(program, &gog).and_then(|l| l.version.as_deref()).and_then(normalize_file_version)
        {
            versions.insert(program.id.clone(), declared);
            continue;
        }
        // Steam titles record no InstallLocation: the folder comes from Steam's manifest.
        let steam_path = program
            .uninstall_string
            .as_deref()
            .and_then(parse_steam_app_id)
            .and_then(|id| steam.get(&id))
            .and_then(|a| a.path.clone());
        // JS `installLocation || steamPath`: an empty location counts as none.
        let folder = program.install_location.clone().filter(|l| !l.is_empty()).or(steam_path);
        if let Some(path) = version_source_for(program, folder.as_deref()) {
            sources.push((program.id.clone(), path));
        }
    }
    let mut by_path: HashMap<String, Option<String>> = HashMap::new();
    for (id, path) in sources {
        let version = by_path
            .entry(path.clone())
            .or_insert_with(|| {
                read_version_strings(&path).and_then(|(file, product)| {
                    normalize_file_version(&file).or_else(|| normalize_file_version(&product))
                })
            })
            .clone();
        if let Some(version) = version {
            versions.insert(id, version);
        }
    }
    versions
}
