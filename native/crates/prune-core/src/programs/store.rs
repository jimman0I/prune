//! Microsoft Store apps, which the uninstall registry does not list at all
//! (`services/storeApps.js`): 85 of them on the machine this was written on,
//! 6 GB, invisible to every registry-only uninstaller.
//!
//! The list comes from WinRT's `PackageManager` instead of a `Get-AppxPackage`
//! PowerShell process. One thing has no API: whether Windows lets a package
//! be removed (`NonRemovable`) is not on `Windows.ApplicationModel.Package` or
//! `PackageManager`, so that single flag is read with one PowerShell call that
//! lists nothing else and is merged in when it arrives.

use std::collections::HashMap;

use super::model::{Arch, Program, Source};

/// A readable name for a Store package. The manifest's DisplayName is right
/// when it is a real name; it is often a resource reference
/// (`ms-resource:AppName`) that would need the package's resource map, so the
/// package identity is used instead ("XboxGameOverlay" becomes "Xbox Game
/// Overlay"; a capital only starts a word after a lowercase letter or digit).
pub fn friendly_store_name(display_name: &str, package_name: &str) -> Option<String> {
    let declared = display_name.trim();
    if !declared.is_empty() && !declared.to_lowercase().starts_with("ms-resource:") {
        return Some(declared.to_owned());
    }
    let last = package_name.trim().rsplit('.').next().filter(|l| !l.is_empty())?;
    let mut out = String::with_capacity(last.len() + 4);
    let mut prev: Option<char> = None;
    for ch in last.chars() {
        if ch.is_ascii_uppercase() && prev.is_some_and(|p| p.is_ascii_lowercase() || p.is_ascii_digit()) {
            out.push(' ');
        }
        out.push(ch);
        prev = Some(ch);
    }
    let out = out.trim().to_owned();
    (!out.is_empty()).then_some(out)
}

/// The company out of a certificate subject: only the CN is a name a person
/// would recognise ("CN=Realtek Semiconductor Corp, O=Realtek, L=Hsinchu").
///
/// Follows 3.x's two patterns in order: `CN="..."` anywhere in the subject
/// first (an empty quoted name is no name, with no fallback), then `CN=` up
/// to the next comma.
pub fn publisher_from_dn(publisher: &str) -> Option<String> {
    let value = publisher.trim();
    if value.is_empty() {
        return None;
    }
    // ASCII-only lowering keeps every byte offset the same as in `value`.
    let lower = value.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find("cn=\"") {
        let start = from + at + 4;
        if let Some(len) = value[start..].find('"') {
            return Some(value[start..start + len].trim().to_owned()).filter(|n| !n.is_empty());
        }
        from = start;
    }
    if let Some(at) = lower.find("cn=") {
        let name = value[at + 3..].split(',').next().unwrap_or("");
        return Some(name.trim().to_owned()).filter(|n| !n.is_empty());
    }
    Some(value.to_owned())
}

/// The text of an XML element body the way a parser hands it over: CDATA kept
/// as written, the five named entities and numeric references decoded, and
/// line breaks (CRLF, a lone CR) read as the single line feed XML defines.
fn xml_text(raw: &str) -> String {
    let raw = raw.replace("\r\n", "\n").replace('\r', "\n");
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw.as_str();
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("<![CDATA[") {
            let end = after.find("]]>").unwrap_or(after.len());
            out.push_str(&after[..end]);
            rest = after.get(end + 3..).unwrap_or("");
        } else if rest.starts_with('&') {
            let decoded = rest.find(';').filter(|e| *e <= 10).and_then(|end| {
                let name = &rest[1..end];
                let ch = match name {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    _ => name
                        .strip_prefix("#x")
                        .or_else(|| name.strip_prefix("#X"))
                        .and_then(|h| u32::from_str_radix(h, 16).ok())
                        .or_else(|| name.strip_prefix('#').and_then(|d| d.parse().ok()))
                        .and_then(char::from_u32),
                };
                ch.map(|c| (c, end + 1))
            });
            match decoded {
                Some((c, used)) => {
                    out.push(c);
                    rest = &rest[used..];
                }
                None => {
                    out.push('&');
                    rest = &rest[1..];
                }
            }
        } else {
            let first = rest.chars().next().map_or(1, char::len_utf8);
            let next = rest[first..].find(['&', '<']).map_or(rest.len(), |i| i + first);
            out.push_str(&rest[..next]);
            rest = &rest[next..];
        }
    }
    out
}

/// Where an element named `name` (lowercase, any attributes) opens in
/// `lower`: the index just past the `>` that ends its start tag, and whether
/// it is self-closing.
fn find_open_tag(lower: &str, name: &str, from: usize) -> Option<(usize, bool)> {
    let needle = format!("<{name}");
    let mut at = from;
    while let Some(i) = lower[at..].find(&needle) {
        let after = at + i + needle.len();
        if matches!(lower.as_bytes().get(after), Some(b'>' | b'/' | b' ' | b'\t' | b'\r' | b'\n')) {
            let close = after + lower[after..].find('>')?;
            return Some((close + 1, lower[..close].ends_with('/')));
        }
        at = after;
    }
    None
}

/// The manifest's `<Properties><DisplayName>`, control characters (one
/// package has a newline in it) turned into spaces, as 3.x's
/// `$doc.Package.Properties.DisplayName` then `-replace '[\x00-\x1F]', ' '`.
pub fn manifest_display_name(xml: &str) -> String {
    // ASCII-only lowering keeps every byte offset the same as in `xml`.
    let lower = xml.to_ascii_lowercase();
    let Some((props, false)) = find_open_tag(&lower, "properties", 0) else { return String::new() };
    let Some((start, false)) = find_open_tag(&lower, "displayname", props) else { return String::new() };
    let Some(len) = lower[start..].find("</displayname>") else { return String::new() };
    xml_text(&xml[start..start + len])
        .chars()
        .map(|c| if (c as u32) < 0x20 { ' ' } else { c })
        .collect::<String>()
        .trim()
        .to_owned()
}

/// A manifest file as text. XML names its own encoding; the manifests seen
/// are UTF-8, with or without a byte order mark, and UTF-16 is read by its mark.
pub fn decode_manifest(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return String::from_utf16_lossy(
            &rest.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect::<Vec<_>>(),
        );
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        return String::from_utf16_lossy(
            &rest.as_chunks::<2>().0.iter().map(|c| u16::from_be_bytes(*c)).collect::<Vec<_>>(),
        );
    }
    String::from_utf8_lossy(bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes)).into_owned()
}

/// The architecture in the registry rows' words, so the Type column reads
/// the same whichever list a row came from. `Neutral` genuinely has none.
pub fn architecture_of(processor: &str) -> Option<Arch> {
    match processor.to_lowercase().as_str() {
        "x64" | "arm64" => Some(Arch::Bits64),
        "x86" | "arm" => Some(Arch::Bits32),
        _ => None,
    }
}

/// What one package gives, before it is a row.
#[derive(Debug, Clone, Default)]
pub struct RawPackage {
    pub name: String,
    pub package_full_name: String,
    pub publisher: String,
    pub version: String,
    pub install_location: String,
    pub display_name: String,
    pub architecture: String,
    pub size_bytes: Option<u64>,
    pub install_date: Option<String>,
}

pub fn normalize_store_app(raw: &RawPackage) -> Option<Program> {
    if raw.package_full_name.is_empty() {
        return None;
    }
    let name = friendly_store_name(&raw.display_name, &raw.name)?;
    Some(Program {
        // Prefixed so a package can never collide with a registry key name,
        // and keyed on the full name: two versions are two installs.
        id: format!("store:{}", raw.package_full_name),
        name,
        publisher: publisher_from_dn(&raw.publisher).unwrap_or_else(|| "Unknown Publisher".to_owned()),
        version: raw.version.clone(),
        install_location: Some(raw.install_location.clone()).filter(|l| !l.is_empty()),
        // Zero would read as "this app is free"; a folder that could not be
        // opened has no known size.
        size_bytes: raw.size_bytes.filter(|s| *s > 0),
        architecture: architecture_of(&raw.architecture),
        install_date_approximate: raw.install_date.is_some(),
        install_date: raw.install_date.clone(),
        package_full_name: Some(raw.package_full_name.clone()),
        package_name: Some(raw.name.clone()).filter(|n| !n.is_empty()),
        source: Source::Store,
        ..Program::default()
    })
}

/// Every Store app installed for this user, unmeasured. Frameworks and
/// system packages are left out in the query: a framework is a shared runtime
/// nobody installed on purpose, and the system packages are Windows itself.
#[cfg(windows)]
pub fn read_packages() -> Vec<RawPackage> {
    use windows::ApplicationModel::PackageSignatureKind;
    use windows::Management::Deployment::PackageManager;
    use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
    use windows::core::HSTRING;

    // SAFETY: initializes WinRT for this thread; a repeat call is harmless.
    unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
    }
    let Ok(manager) = PackageManager::new() else { return Vec::new() };
    // The empty user id means the current user, which needs no elevation.
    let Ok(packages) = manager.FindPackagesByUserSecurityId(&HSTRING::new()) else { return Vec::new() };
    let mut found = Vec::new();
    for package in packages {
        let read = || -> windows::core::Result<Option<RawPackage>> {
            if package.IsFramework()? || package.SignatureKind()? == PackageSignatureKind::System {
                return Ok(None);
            }
            let location = package.InstalledPath()?.to_string();
            if location.is_empty() {
                return Ok(None);
            }
            let id = package.Id()?;
            let v = id.Version()?;
            let manifest = std::fs::read(std::path::Path::new(&location).join("AppxManifest.xml"))
                .map(|b| decode_manifest(&b))
                .unwrap_or_default();
            let created = std::fs::symlink_metadata(&location).and_then(|m| m.created()).ok();
            Ok(Some(RawPackage {
                name: id.Name()?.to_string(),
                package_full_name: id.FullName()?.to_string(),
                publisher: id.Publisher()?.to_string(),
                version: format!("{}.{}.{}.{}", v.Major, v.Minor, v.Build, v.Revision),
                display_name: manifest_display_name(&manifest),
                architecture: match id.Architecture()?.0 {
                    9 => "X64",
                    12 => "Arm64",
                    0 => "X86",
                    5 => "Arm",
                    _ => "Neutral",
                }
                .to_owned(),
                install_date: created
                    .and_then(super::dates::system_time_to_ticks)
                    .and_then(super::dates::filetime_to_local_date),
                install_location: location,
                size_bytes: None,
            }))
        };
        if let Ok(Some(raw)) = read() {
            found.push(raw);
        }
    }
    found
}

#[cfg(not(windows))]
pub fn read_packages() -> Vec<RawPackage> {
    Vec::new()
}

/// Measures every package folder. WindowsApps is ACL-restricted but
/// readable unelevated on the dev machine; where it is not, the app reports
/// no size rather than zero.
pub fn measure_packages(packages: &mut [RawPackage]) {
    #[cfg(windows)]
    {
        let jobs: Vec<(String, Vec<String>)> =
            packages.iter().map(|p| (p.install_location.clone(), Vec::new())).collect();
        for (package, bytes) in packages.iter_mut().zip(super::walk::measure_many(&jobs)) {
            package.size_bytes = Some(bytes).filter(|b| *b > 0);
        }
    }
    #[cfg(not(windows))]
    let _ = packages;
}

/// The Store rows, measured. Empty when WinRT cannot answer, which on a
/// machine with the Appx stack disabled is not worth breaking the list over.
pub fn list_store_apps() -> Vec<Program> {
    let mut packages = read_packages();
    measure_packages(&mut packages);
    packages.iter().filter_map(normalize_store_app).collect()
}

/// `{ packageFullName: nonRemovable }`, from the one PowerShell call this
/// module makes. Empty when it fails: an unknown flag reads as "not removable".
///
/// Like 3.x's PowerShell calls it gives up after 15 seconds and tries once
/// more. Only the child this function started is ever stopped, by its handle.
pub fn read_non_removable() -> HashMap<String, bool> {
    #[cfg(windows)]
    {
        for _ in 0..2 {
            if let Some(text) = run_non_removable_script() {
                return parse_non_removable(&text);
            }
        }
    }
    HashMap::new()
}

#[cfg(windows)]
fn run_non_removable_script() -> Option<String> {
    use std::io::Read;
    use std::os::windows::process::CommandExt;
    use std::process::Stdio;
    use std::time::{Duration, Instant};
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let script = "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
                  ConvertTo-Json -Compress -InputObject @(Get-AppxPackage | ForEach-Object { [PSCustomObject]@{ n = [string]$_.PackageFullName; r = [bool]$_.NonRemovable } })";
    // By full path: Prune runs elevated, and a bare name is looked for in
    // Prune's own folder before System32.
    let mut command = std::process::Command::new(crate::system::powershell()?);
    command.args(["-NoProfile", "-NonInteractive", "-Command", script]);
    // Windows PowerShell started from PowerShell 7 can fail to load its own
    // modules with the other one's PSModulePath (Windows names are
    // case-insensitive, so any spelling goes).
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().eq_ignore_ascii_case("psmodulepath") {
            command.env_remove(key);
        }
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    // Read on a thread so a full pipe never stalls the child while we wait.
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = stdout.read_to_end(&mut bytes);
        bytes
    });
    let deadline = Instant::now() + Duration::from_secs(15);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(25)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let bytes = reader.join().ok()?;
    status.filter(|s| s.success())?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// The answer of [`read_non_removable`]'s script.
pub fn parse_non_removable(json: &str) -> HashMap<String, bool> {
    let json = json.trim().trim_start_matches('\u{feff}');
    let Ok(value) = serde_json::from_str::<serde_json::Value>(json) else { return HashMap::new() };
    let list = match value {
        serde_json::Value::Array(a) => a,
        other => vec![other],
    };
    list.iter().filter_map(|row| Some((row["n"].as_str()?.to_owned(), row["r"].as_bool()?))).collect()
}
