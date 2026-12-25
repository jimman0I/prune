//! What must never be offered for removal (`services/leftoverProtection.js`,
//! the folder rules of `leftoverRemoval.js` and `pathGuard.js`).
//!
//! The list uses these to decide which Program Files folders are genuinely
//! "Not registered" programs; 2b's leftover scan and removal use the same
//! functions between the matching and the disk. Pure functions over paths,
//! apart from `canonical`, which asks Windows for a path's long form.
//!
//! The one exception to the Windows rules is 3.x's: a Prefetch trace, an
//! error report or a crash dump named for a program, in exactly its own
//! folder (`leftovers::crash`).

use super::model::Program;
use crate::leftovers::crash::crash_artifact_exe;

/// The one spelling a removal decision is made on.
///
/// Windows accepts many spellings of one folder: 8.3 short names
/// (`C:\PROGRA~1`), forward slashes, `.` segments, trailing dots and spaces.
/// The rules below compare strings, so each is turned into the full long
/// form first (`GetFullPathNameW`, then `GetLongPathNameW` when the path
/// exists), with no trailing separator. Two kinds are returned as given: a
/// relative path, which would resolve against the working folder, and one
/// that climbs (`..`), which the rules refuse as written.
pub fn canonical(path: &str) -> String {
    let trimmed = path.trim();
    if !(has_drive(trimmed) || is_unc(trimmed)) || components(trimmed).contains(&"..") {
        return path.to_owned();
    }
    let full = full_long_path(trimmed).unwrap_or_else(|| trimmed.replace('/', "\\"));
    let bytes = full.as_bytes();
    if bytes.len() == 3 && bytes[1] == b':' {
        return full;
    }
    full.trim_end_matches(['\\', '/']).to_owned()
}

#[cfg(windows)]
fn full_long_path(path: &str) -> Option<String> {
    use windows::Win32::Storage::FileSystem::{GetFullPathNameW, GetLongPathNameW};
    use windows::core::PCWSTR;
    let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
    let mut buf = vec![0u16; 32_768];
    // SAFETY: both buffers are valid for their stated lengths and the input is NUL-terminated.
    let n = unsafe { GetFullPathNameW(PCWSTR(wide.as_ptr()), Some(&mut buf), None) } as usize;
    if n == 0 || n >= buf.len() {
        return None;
    }
    let full: Vec<u16> = buf[..n].iter().copied().chain([0]).collect();
    let mut long = vec![0u16; 32_768];
    // SAFETY: as above. A path that does not exist fails here and the full form stands.
    let m = unsafe { GetLongPathNameW(PCWSTR(full.as_ptr()), Some(&mut long)) } as usize;
    if m > 0 && m < long.len() {
        Some(String::from_utf16_lossy(&long[..m]))
    } else {
        Some(String::from_utf16_lossy(&buf[..n]))
    }
}

#[cfg(not(windows))]
fn full_long_path(_: &str) -> Option<String> {
    None
}

/// 3.x's `canonicalKey`: `hklm`/`hkcu` for the long and provider spellings.
fn canonical_key(key: &str) -> String {
    let lower = key.to_lowercase();
    let lower = lower
        .strip_prefix("hkey_local_machine")
        .map(|r| format!("hklm{r}"))
        .or_else(|| lower.strip_prefix("hkey_current_user").map(|r| format!("hkcu{r}")))
        .unwrap_or(lower);
    let lower = ["hklm:", "hkcu:"]
        .into_iter()
        .find_map(|p| lower.strip_prefix(p).map(|r| format!("{}{r}", &p[..4])))
        .unwrap_or(lower);
    let mut out = String::with_capacity(lower.len());
    for c in lower.chars() {
        let c = if c == '/' { '\\' } else { c };
        if !(c == '\\' && out.ends_with('\\')) {
            out.push(c);
        }
    }
    out
}

/// Every installed program except the one being removed (`otherPrograms`),
/// left out by id or by its own registry key: a broken entry being forced
/// out is still in the list, and its folder is exactly what that scan is for.
pub fn other_programs(programs: &[Program], self_id: Option<&str>, self_registry_key: Option<&str>) -> Vec<Program> {
    let self_key = self_registry_key.filter(|k| !k.is_empty()).map(canonical_key);
    programs
        .iter()
        .filter(|p| self_id.is_none_or(|id| id.is_empty() || p.id != id))
        .filter(|p| match (&self_key, &p.registry_key) {
            (Some(own), Some(key)) => canonical_key(key) != *own,
            _ => true,
        })
        .cloned()
        .collect()
}

/// Lower case, one separator style, every run of separators collapsed to one,
/// no trailing separator. 3.x's `norm` collapses runs and `paths::norm_path`
/// does not: `C:\\Windows\System32` must still read as inside Windows, or a
/// doubled separator would walk past every rule in this file.
pub fn norm(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    let mut after_separator = false;
    for c in path.chars() {
        if c == '\\' || c == '/' {
            if !after_separator {
                out.push('\\');
            }
            after_separator = true;
        } else {
            out.extend(c.to_lowercase());
            after_separator = false;
        }
    }
    out.trim_end_matches('\\').to_owned()
}

/// `\\server...` or `//server...`: two separators, then one that is not
/// (3.x's `/^[\\/]{2}[^\\/]/`; three in a row is not a share).
fn is_unc(path: &str) -> bool {
    let b = path.as_bytes();
    b.len() >= 3 && matches!(b[0], b'\\' | b'/') && matches!(b[1], b'\\' | b'/') && !matches!(b[2], b'\\' | b'/')
}

fn components(path: &str) -> Vec<&str> {
    path.split(['\\', '/']).filter(|s| !s.is_empty()).collect()
}

/// The folders the rules are written against, from the environment.
#[derive(Debug, Clone, Default)]
pub struct Env {
    pub system_root: Option<String>,
    pub system_drive: Option<String>,
    pub program_files: Option<String>,
    pub program_files_x86: Option<String>,
    pub program_data: Option<String>,
    pub local_app_data: Option<String>,
    pub app_data: Option<String>,
    pub quarantine_root: Option<String>,
    /// The leftover scan's Advanced roots read these three too.
    pub user_profile: Option<String>,
    pub temp: Option<String>,
    pub public: Option<String>,
}

impl Env {
    pub fn from_env() -> Env {
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        let app_data = var("APPDATA");
        Env {
            system_root: var("SystemRoot").or_else(|| var("windir")),
            system_drive: var("SystemDrive"),
            program_files: var("ProgramFiles"),
            program_files_x86: var("ProgramFiles(x86)"),
            program_data: var("ProgramData"),
            local_app_data: var("LOCALAPPDATA"),
            quarantine_root: app_data.as_ref().map(|a| format!(r"{a}\Prune\quarantine")),
            app_data,
            user_profile: var("USERPROFILE"),
            temp: var("TEMP"),
            public: var("PUBLIC"),
        }
    }
    fn drive(&self) -> String {
        self.system_drive.clone().unwrap_or_else(|| "C:".to_owned())
    }
    /// Windows' own folder; `<drive>\Windows` when the environment says nothing.
    pub fn windows_dir(&self) -> String {
        self.system_root.clone().unwrap_or_else(|| format!(r"{}\Windows", self.drive()))
    }
}

pub fn is_at_or_under(path: &str, parent: &str) -> bool {
    let (target, root) = (norm(path), norm(parent));
    target == root || target.starts_with(&format!("{root}\\"))
}

fn has_drive(path: &str) -> bool {
    let b = path.trim().as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

/// `C:\` at the start: the shape a command line carries.
fn starts_with_drive_bs(path: &str) -> bool {
    let b = path.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\'
}

/// `C:\` and at least one more character: a folder, not a drive root.
fn has_drive_bs(path: &str) -> bool {
    path.len() > 3 && starts_with_drive_bs(path)
}

fn segments_after_drive(path: &str) -> Vec<String> {
    let n = norm(path);
    let rest = if n.as_bytes().get(1) == Some(&b':') { &n[2..] } else { &n[..] };
    rest.split('\\').filter(|s| !s.is_empty()).map(str::to_owned).collect()
}

/// Folders that belong to the operating system or to the runtime every
/// program shares, wherever they turn up in the tree.
const SHARED_FOLDERS: [&str; 9] = [
    "microsoft shared",
    "reference assemblies",
    "dotnet",
    "microsoft.net",
    "internet explorer",
    "systemapps",
    "system32",
    "syswow64",
    "winsxs",
];

/// Folders that, directly under a `Microsoft` folder, hold the operating
/// system's own data rather than a Microsoft product's.
const MICROSOFT_OS_CHILDREN: [&str; 13] = [
    "crypto",
    "protect",
    "vault",
    "credentials",
    "systemcertificates",
    "network",
    "event viewer",
    "internet explorer",
    "clr_v4.0",
    "clr_v4.0_32",
    "spelling",
    "device metadata",
    "dpapi",
];

fn is_windows_name(part: &str) -> bool {
    (part == "windows" || part.starts_with("windows ")) && part != "windows kits"
}

/// Why this path belongs to Windows or to a Microsoft component, or `None`.
/// A Microsoft PRODUCT is deliberately not refused ("Microsoft Office" is
/// exactly what an uninstall of that product leaves behind); the operating
/// system, the shared runtimes and the bare `Microsoft` container are.
pub fn os_component_refusal(path: &str, env: &Env) -> Option<&'static str> {
    if !has_drive(path) {
        return Some("Only a full path can be a leftover.");
    }
    if crash_artifact_exe(path, env).is_some() {
        return None;
    }
    if is_at_or_under(path, &env.windows_dir()) {
        return Some("That is Windows itself.");
    }
    let parts = segments_after_drive(path);
    for (i, part) in parts.iter().enumerate() {
        if is_windows_name(part) || part == "windowsapps" || part == "windowspowershell" {
            return Some("That belongs to Windows.");
        }
        if SHARED_FOLDERS.contains(&part.as_str()) {
            return Some("That is shared by many programs and by Windows.");
        }
        if part == "microsoft" {
            match parts.get(i + 1) {
                None => return Some("That folder holds data for every Microsoft program on this machine."),
                Some(next) if is_windows_name(next) || MICROSOFT_OS_CHILDREN.contains(&next.as_str()) => {
                    return Some("That belongs to Windows.");
                }
                Some(_) => {}
            }
        }
    }
    None
}

fn programs_roots(env: &Env) -> Vec<String> {
    let drive = env.drive();
    let mut roots = vec![
        env.program_files.clone().unwrap_or_else(|| format!(r"{drive}\Program Files")),
        env.program_files_x86.clone().unwrap_or_else(|| format!(r"{drive}\Program Files (x86)")),
    ];
    if let Some(local) = &env.local_app_data {
        roots.push(format!(r"{local}\Programs"));
        roots.push(local.clone());
    }
    if let Some(app) = &env.app_data {
        roots.push(app.clone());
    }
    roots.push(env.program_data.clone().unwrap_or_else(|| format!(r"{drive}\ProgramData")));
    // Longest first, so LOCALAPPDATA\Programs is tried before LOCALAPPDATA.
    roots.sort_by_key(|r| std::cmp::Reverse(r.len()));
    roots
}

/// First folders under a programs root that are containers, not a program.
const CONTAINER_FOLDERS: [&str; 13] = [
    "microsoft",
    "temp",
    "package cache",
    "packages",
    "programs",
    "common files",
    "windowsapps",
    "installer",
    "downloaded installations",
    "crashdumps",
    "d3dscache",
    "history",
    "inetcache",
];

/// The `file` part of a command line that starts with a path: quoted, or
/// unquoted up to the first known extension followed by space, comma, quote
/// or the end.
fn file_in_command(text: &str) -> Option<String> {
    if let Some(rest) = text.strip_prefix('"') {
        return rest.find('"').filter(|e| *e > 0).map(|e| rest[..e].to_owned());
    }
    if !starts_with_drive_bs(text) {
        return None;
    }
    let lower = text.to_ascii_lowercase();
    for (at, _) in lower.match_indices('.') {
        let after = &lower[at..];
        // ".sys" is not in 3.x's list: a driver's ImagePath is a .sys file and 3.x relies on WMI
        // for it. Deliberately stricter here, so a folder holding a registered driver is in use.
        for ext in [".exe", ".ico", ".dll", ".msi", ".bat", ".cmd", ".com", ".lnk", ".sys"] {
            if after.starts_with(ext) {
                let end = at + ext.len();
                if lower[end..].chars().next().is_none_or(|c| c.is_whitespace() || c == ',' || c == '"') {
                    return Some(text[..end].to_owned());
                }
            }
        }
    }
    None
}

/// The folder that holds a program, as far as a command line it registered
/// can say: an `UninstallString` or a `DisplayIcon`. Below a programs root
/// the answer is the first folder under that root; anywhere else it is the
/// file's folder. `None` for Windows, a drive root, Temp or the shared
/// installer cache: anchoring on those would offer the system, or every
/// program's installer, as one program's folder.
pub fn anchor_root_from_command(command: &str, env: &Env) -> Option<String> {
    anchor_folders_from_command(command, env).map(|(root, _)| root)
}

/// That folder, and the one the file itself is in (the same one, or below it).
pub fn anchor_folders_from_command(command: &str, env: &Env) -> Option<(String, String)> {
    let text = command.trim();
    let mut file = file_in_command(text)?;
    // A trailing icon index: ",0" or ",-101".
    if let Some(comma) = file.rfind(',') {
        let after = &file[comma + 1..];
        let tail = after.strip_prefix('-').unwrap_or(after);
        // One optional minus, as 3.x's `,-?\d+$`.
        if !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) {
            file.truncate(comma);
        }
    }
    let file = file.trim().to_owned();
    if !starts_with_drive_bs(&file) {
        return None;
    }
    let dir = file.rsplit_once(['\\', '/']).map(|(d, _)| d.to_owned())?;
    // A file in a drive root has no folder of its own.
    if !has_drive_bs(&dir) {
        return None;
    }
    if is_at_or_under(&dir, &env.windows_dir()) {
        return None;
    }
    for root in programs_roots(env) {
        if !is_at_or_under(&dir, &root) || norm(&dir) == norm(&root) {
            continue;
        }
        // The first folder under the root, by whole components: 3.x slices by
        // string length, which a doubled separator shifts by one.
        let dir_parts = components(&dir);
        let first = dir_parts.get(components(&root).len()).copied().unwrap_or("");
        let lower = first.to_lowercase();
        // `Windows Kits` is NOT excused here as it is in `is_windows_name`:
        // 3.x's anchor tests `^windows(?: |$)` on its own.
        let windows_like = lower == "windows" || lower.starts_with("windows ");
        if first.is_empty() || CONTAINER_FOLDERS.contains(&lower.as_str()) || windows_like {
            return None;
        }
        return Some((format!(r"{}\{first}", root.trim_end_matches(['\\', '/'])), dir));
    }
    // Not under a root a program installs into: the folder of the file
    // itself, unless that is a Windows component by its own name.
    os_component_refusal(&dir, env).is_none().then(|| (dir.clone(), dir))
}

fn clean_folder(value: &str) -> Option<String> {
    let trimmed = value.trim().trim_matches('"').trim_end_matches(['\\', '/']).to_owned();
    has_drive(&trimmed).then_some(trimmed)
}

/// Every folder one installed program says is its own: the InstallLocation it
/// registered and the folders its icon and uninstaller live in, both the
/// first one under Program Files and the file's own: two products of one
/// maker can share an uninstaller below the maker's folder.
pub fn footprints_of(program: &Program, env: &Env) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut add = |dir: Option<String>| {
        if let Some(dir) = dir.filter(|d| !found.iter().any(|k| norm(k) == norm(d))) {
            found.push(dir);
        }
    };
    add(program.install_location.as_deref().and_then(clean_folder));
    for command in [&program.display_icon, &program.uninstall_string].into_iter().flatten() {
        let (root, own) = anchor_folders_from_command(command, env).unzip();
        add(root);
        add(own);
    }
    found
}

/// `(folder, program name)` for every installed program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Footprint {
    pub dir: String,
    pub program: String,
}

pub fn build_footprints(programs: &[Program], env: &Env) -> Vec<Footprint> {
    programs
        .iter()
        .flat_map(|p| {
            let name = [&p.name, &p.id]
                .into_iter()
                .find(|n| !n.is_empty())
                .cloned()
                .unwrap_or_else(|| "another program".to_owned());
            footprints_of(p, env).into_iter().map(move |dir| Footprint { dir, program: name.clone() })
        })
        .collect()
}

/// Why this path would damage another installed program, or `None`. Refused:
/// the program's own folder, and any folder that CONTAINS it (a publisher
/// match finds `C:\Program Files\Vendor` and removing it removes every Vendor
/// product); a folder strictly INSIDE another program's too, unless the caller
/// has the program's own word for it (`certain`).
pub fn footprint_refusal(path: &str, footprints: &[Footprint], certain: bool) -> Option<String> {
    for Footprint { dir, program } in footprints {
        if norm(path) == norm(dir) || is_at_or_under(dir, path) {
            return Some(format!("That is where {program} is installed."));
        }
        if !certain && is_at_or_under(path, dir) {
            return Some(format!("That is inside the folder {program} is installed in."));
        }
    }
    None
}

/// Folders inside a user profile that belong to the user, not to any one
/// program, relative to the profile.
const PROFILE_FOLDERS: [&str; 22] = [
    "appdata",
    "appdata\\local",
    "appdata\\roaming",
    "appdata\\locallow",
    "appdata\\local\\microsoft",
    "appdata\\roaming\\microsoft",
    "appdata\\local\\programs",
    "appdata\\local\\temp",
    "appdata\\roaming\\microsoft\\windows\\start menu",
    "appdata\\roaming\\microsoft\\windows\\start menu\\programs",
    "documents",
    "desktop",
    "downloads",
    "pictures",
    "music",
    "videos",
    "favorites",
    "onedrive",
    "saved games",
    "contacts",
    "links",
    "searches",
];

/// Why a path must not be deleted outright, or `None` (`permanentDeletionRefusal`):
/// the Disk Map's guard (Windows, whole drives, profiles, the quarantine,
/// anything relative or climbing) minus its rule refusing everything under
/// Program Files, since the folder an uninstaller leaves there is the most
/// common leftover of all; the folders that hold everyone's are refused by name.
pub fn permanent_deletion_refusal(path: &str, env: &Env) -> Option<&'static str> {
    // A program's Prefetch trace sits under Windows; this exact shape is the
    // one thing there a leftover removal may take.
    if crash_artifact_exe(path, env).is_some() {
        return None;
    }
    let raw = path.trim();
    if raw.is_empty() {
        return Some("That is not a path.");
    }
    if raw.contains("..") {
        return Some("Paths that climb out of themselves are refused.");
    }
    if !(has_drive(raw) || is_unc(raw)) {
        return Some("Only a full path can be removed.");
    }
    let n = norm(raw);
    if n.len() == 2 && n.as_bytes()[1] == b':' && n.as_bytes()[0].is_ascii_alphabetic() {
        return Some("That is a whole drive.");
    }
    if is_at_or_under(raw, &env.windows_dir()) {
        return Some("That is Windows itself.");
    }
    let drive = env.drive();
    let users_root = format!(r"{drive}\Users");
    if n == norm(&users_root) {
        return Some("That is every user account on this machine.");
    }
    if n.strip_prefix(&format!("{}\\", norm(&users_root))).is_some_and(|rest| !rest.contains('\\')) {
        return Some("That is a whole user profile.");
    }
    // The packaged app keeps it under %APPDATA%; 3.x run from source and its
    // CLI default to %LOCALAPPDATA%. Both are protected.
    let local_quarantine = env.local_app_data.as_ref().map(|l| format!(r"{l}\Prune\quarantine"));
    for q in env.quarantine_root.iter().chain(local_quarantine.iter()) {
        if is_at_or_under(raw, q) || is_at_or_under(q, raw) {
            return Some("That holds Prune's own quarantine.");
        }
    }
    for root in [
        env.program_files.clone().unwrap_or_else(|| format!(r"{drive}\Program Files")),
        env.program_files_x86.clone().unwrap_or_else(|| format!(r"{drive}\Program Files (x86)")),
    ] {
        if n == norm(&root) {
            return Some("That is where every installed program lives.");
        }
        if n == norm(&format!(r"{root}\Common Files")) {
            return Some("Common Files is shared by many programs.");
        }
    }
    let program_data = env.program_data.clone().unwrap_or_else(|| format!(r"{drive}\ProgramData"));
    if n == norm(&program_data) || n == norm(&format!(r"{program_data}\Microsoft")) {
        return Some("That folder holds data for every program on this machine.");
    }
    if let Some(rest) = n.strip_prefix(&format!("{}\\", norm(&users_root))) {
        let in_profile = rest.split('\\').skip(1).collect::<Vec<_>>().join("\\");
        if PROFILE_FOLDERS.contains(&in_profile.as_str()) {
            return Some("That is one of your profile's own folders, not a program's.");
        }
    }
    None
}
