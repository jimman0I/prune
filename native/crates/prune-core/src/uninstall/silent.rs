//! Running a program's uninstaller without a person at the keyboard
//! (3.x `silentUninstall.js`).
//!
//! Different installer systems take different silent flags, and guessing a
//! flag risks passing one the installer does not understand. So nothing
//! here guesses: every branch is reached only on evidence, and anything
//! unidentified runs exactly as registered.
//!
//! Measured by 3.x on two real machines before any of it was written: 52 of
//! 345 programs published a `QuietUninstallString`, 245 were MsiExec, 10
//! Squirrel, the rest mostly NSIS; the second machine added 22 WiX Burn
//! bundles, 13 Inno Setup uninstallers without a quiet string, 7-Zip and
//! WinRAR.
use std::path::Path;

use crate::programs::paths::parse_uninstaller_path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallerKind {
    Msi,
    Nsis,
    Squirrel,
    Inno,
    Burn,
    SevenZip,
    WinRar,
    Chromium,
    Unknown,
}

/// Silent flags per installer system, and why each is what it is.
fn silent_flags(kind: InstallerKind) -> &'static [&'static str] {
    match kind {
        // Case-sensitive in NSIS: /s is not /S.
        InstallerKind::Nsis | InstallerKind::SevenZip | InstallerKind::WinRar => &["/S"],
        InstallerKind::Squirrel => &["-s"],
        // Inno's /VERYSILENT on its own reboots WITHOUT ASKING when a
        // restart is needed, so /NORESTART is not optional.
        InstallerKind::Inno => &["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"],
        InstallerKind::Burn => &["/quiet", "/norestart"],
        _ => &[],
    }
}

fn tokens(command: &str) -> impl Iterator<Item = &str> {
    command.split_whitespace()
}

/// A flag already on the command line, as a whole word. Case-sensitive for
/// NSIS's `/S` only: treating `/s` as the same would leave a wizard open
/// while reporting the command as already silent.
fn has_flag(command: &str, flag: &str) -> bool {
    tokens(command).any(|t| if flag == "/S" { t == flag } else { t.eq_ignore_ascii_case(flag) })
}

/// An MsiExec command that already states a UI level (`/q`, `/qn`, `/qb`,
/// `/quiet`, `/passive`...): a deliberate choice, not to be overridden.
fn has_ui_level(command: &str) -> bool {
    tokens(command).any(|t| {
        let t = t.to_ascii_lowercase();
        let Some(rest) = t.strip_prefix('/') else { return false };
        rest == "quiet"
            || rest == "passive"
            || rest.strip_prefix('q').is_some_and(|m| m.chars().all(|c| "nbrf!+-".contains(c)))
    })
}

/// A Burn bundle's command that already says how quiet to be.
fn has_burn_ui_level(command: &str) -> bool {
    tokens(command).any(|t| {
        let t = t.to_ascii_lowercase();
        t.strip_prefix(['/', '-']).is_some_and(|r| matches!(r, "q" | "quiet" | "passive" | "s" | "silent"))
    })
}

/// `MsiExec.exe /I{GUID}` is msiexec's INSTALL verb: made silent, it would
/// quietly repair the program instead of removing it. A known authoring
/// mistake; the first `/I{...}` becomes `/X{...}`.
fn use_uninstall_verb(command: &str) -> String {
    let bytes = command.as_bytes();
    for (i, _) in command.match_indices(['/']) {
        let at_start = i == 0 || bytes[i - 1].is_ascii_whitespace();
        let verb = bytes.get(i + 1).is_some_and(|b| b.eq_ignore_ascii_case(&b'i'));
        let brace = bytes.get(i + 2) == Some(&b'{') && command[i + 3..].contains('}');
        if at_start && verb && brace {
            return format!("{}/X{}", &command[..i], &command[i + 2..]);
        }
    }
    command.to_owned()
}

/// The command to run. The vendor's quiet string beats anything derived;
/// only without one does the installer kind decide a flag.
pub fn silent_uninstall_command(
    uninstall: &str,
    quiet: Option<&str>,
    kind: InstallerKind,
    running: Option<bool>,
) -> String {
    if let Some(vendor) = quiet.map(str::trim).filter(|q| !q.is_empty()) {
        return vendor.to_owned();
    }
    // Nothing to make silent: the caller reports a missing command.
    if uninstall.trim().is_empty() {
        return uninstall.to_owned();
    }
    match kind {
        InstallerKind::Msi => {
            let mut command = use_uninstall_verb(uninstall);
            if !has_ui_level(&command) {
                command.push_str(" /qn");
            }
            if !has_flag(&command, "/norestart") {
                command.push_str(" /norestart");
            }
            command
        }
        // --force-uninstall skips the dialog that asks you to close the
        // browser first, so on a running browser it kills every tab. Added
        // only on an explicit "not running": "could not tell" is running.
        // Browsing data is never touched (no --delete-profile).
        InstallerKind::Chromium => {
            if running != Some(false) || has_flag(uninstall, "--force-uninstall") {
                uninstall.to_owned()
            } else {
                format!("{uninstall} --force-uninstall")
            }
        }
        InstallerKind::Burn if has_burn_ui_level(uninstall) => {
            if has_flag(uninstall, "/norestart") || has_flag(uninstall, "-norestart") {
                uninstall.to_owned()
            } else {
                format!("{uninstall} /norestart")
            }
        }
        other => silent_flags(other).iter().fold(uninstall.to_owned(), |command, flag| {
            if has_flag(&command, flag) { command } else { format!("{command} {flag}") }
        }),
    }
}

fn is_flag_token(command: &str, flag: &str) -> bool {
    tokens(command).any(|t| t.eq_ignore_ascii_case(flag))
}

/// The Application folder of a Chromium-based browser, read from its
/// uninstall command's shape (`<Application>\<version>\Installer\setup.exe
/// --uninstall`), lower-cased, or `None`. The browser runs from there, two
/// levels above the uninstaller. Edge (`--msedge`) and the shared WebView2
/// runtime (`--msedgewebview`) are excluded: both keep Microsoft's dialog.
pub fn chromium_application_folder(uninstall: &str) -> Option<String> {
    if !is_flag_token(uninstall, "--uninstall") {
        return None;
    }
    let edge = tokens(uninstall).any(|t| {
        let t = t.to_ascii_lowercase();
        ["--msedge", "--msedgewebview"].iter().any(|f| t == *f || t.starts_with(&format!("{f}=")))
    });
    if edge {
        return None;
    }
    let exe = parse_uninstaller_path(uninstall).executable?;
    let mut path = String::new();
    for c in exe.chars() {
        let c = if c == '/' { '\\' } else { c };
        if !(c == '\\' && path.ends_with('\\')) {
            path.push(c);
        }
    }
    let path = path.to_lowercase();
    let version_dir = path.strip_suffix("\\installer\\setup.exe")?;
    let (app, version) = version_dir.rsplit_once('\\')?;
    (!app.is_empty() && !version.is_empty()).then(|| app.to_owned())
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|w| w == needle)
}

/// `(^|[\s"'\\/])msiexec(\.exe)?($|[\s"'])`, case-insensitive.
fn mentions_msiexec_command(command: &str) -> bool {
    let lower = command.to_ascii_lowercase();
    let end_ok = |rest: &str| rest.is_empty() || rest.starts_with(|c: char| c.is_whitespace() || c == '"' || c == '\'');
    lower.match_indices("msiexec").any(|(i, m)| {
        let before_ok = lower[..i].chars().next_back().is_none_or(|c| c.is_whitespace() || "\"'\\/".contains(c));
        let rest = &lower[i + m.len()..];
        before_ok && (end_ok(rest) || rest.strip_prefix(".exe").is_some_and(end_ok))
    })
}

/// What kind of installer produced this uninstaller. MsiExec and Squirrel
/// read from the command; the rest from the uninstaller's own bytes, never
/// its name (four of five `uninstall.exe` files on 3.x's reference machine
/// were NSIS, and one was not).
pub fn detect_installer_kind(uninstall: &str) -> InstallerKind {
    if uninstall.trim().is_empty() {
        return InstallerKind::Unknown;
    }
    if mentions_msiexec_command(uninstall) {
        return InstallerKind::Msi;
    }
    let lower = uninstall.to_ascii_lowercase();
    // `--uninstall\b`: Update.exe alone is also how Squirrel apps update.
    let squirrel_flag = lower
        .match_indices("--uninstall")
        .any(|(i, m)| lower[i + m.len()..].chars().next().is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_')));
    if squirrel_flag && lower.contains("update.exe") {
        return InstallerKind::Squirrel;
    }
    let Some(exe) = parse_uninstaller_path(uninstall).executable else { return InstallerKind::Unknown };
    // Unreadable or gone (the list on screen is a snapshot): unknown, which
    // runs the command unchanged.
    let Ok(contents) = std::fs::read(&exe) else { return InstallerKind::Unknown };
    // Chromium: the shape says it might be one; the binary has to say it
    // supports the switch.
    if chromium_application_folder(uninstall).is_some() {
        return if contains(&contents, b"force-uninstall") { InstallerKind::Chromium } else { InstallerKind::Unknown };
    }
    if contains(&contents, b"NullsoftInst") || contains(&contents, b"Nullsoft Install") {
        return InstallerKind::Nsis;
    }
    kind_from_contents(Path::new(&exe), &contents, uninstall)
}

/// Each needs two pieces of evidence, never a name alone: a signature in
/// the binary AND the shape around it.
fn kind_from_contents(exe: &Path, contents: &[u8], uninstall: &str) -> InstallerKind {
    let dir = exe.parent().unwrap_or(Path::new(""));
    let name = exe.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    let burn_verb =
        tokens(uninstall).any(|t| t.strip_prefix(['/', '-']).is_some_and(|r| r.eq_ignore_ascii_case("uninstall")));
    if contains(contents, b".wixburn") && burn_verb {
        return InstallerKind::Burn;
    }
    let inno_name = name.len() == 12
        && name.starts_with("unins")
        && name.ends_with(".exe")
        && name[5..8].chars().all(|c| c.is_ascii_digit());
    if inno_name && contains(contents, b"Inno Setup") && dir.join(name.replace(".exe", ".dat")).exists() {
        return InstallerKind::Inno;
    }
    if name == "uninstall.exe"
        && contains(contents, b"7-Zip")
        && dir.join("7z.exe").exists()
        && dir.join("7z.dll").exists()
    {
        return InstallerKind::SevenZip;
    }
    if name == "uninstall.exe" && contains(contents, b"WinRAR") && dir.join("WinRAR.exe").exists() {
        return InstallerKind::WinRar;
    }
    InstallerKind::Unknown
}

/// Both steps together. The vendor's string skips the file read entirely.
pub fn resolve_silent_command(uninstall: &str, quiet: Option<&str>, running: Option<bool>) -> String {
    if let Some(vendor) = quiet.map(str::trim).filter(|q| !q.is_empty()) {
        return vendor.to_owned();
    }
    silent_uninstall_command(uninstall, None, detect_installer_kind(uninstall), running)
}
