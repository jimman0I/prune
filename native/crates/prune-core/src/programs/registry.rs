//! The program list itself: the three Uninstall hives Windows actually uses
//! (`listInstalledPrograms` in `services/programs.js`), read with the
//! registry API instead of a PowerShell `Get-ItemProperty` pipeline.

use super::model::{EstimatedSize, Hive, Program, RawEntry, dedupe_ids, normalize_program};
use super::paths::assess_health;

/// Where the three hives keep their Uninstall keys, in 3.x's order: HKLM
/// 64-bit (machine-wide), HKLM WOW6432Node (32-bit apps on 64-bit Windows),
/// HKCU (per-user installs).
pub const UNINSTALL_LOCATIONS: [(Hive, bool, &str); 3] = [
    (Hive::LocalMachine, false, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
    (Hive::LocalMachine, true, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
    (Hive::CurrentUser, false, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
];

/// `Where-Object { $_.DisplayName -and -not $_.SystemComponent }`: a name,
/// and no truthy SystemComponent. PowerShell's truthiness: a DWORD is true
/// when not zero, a string when not empty.
pub fn is_listed(display_name: Option<&str>, system_component_truthy: bool) -> bool {
    display_name.is_some_and(|n| !n.is_empty()) && !system_component_truthy
}

#[cfg(windows)]
mod win {
    use super::*;
    use crate::winreg::{Key, Root, Value};

    fn root_of(hive: Hive) -> Root {
        match hive {
            Hive::LocalMachine => Root::LocalMachine,
            Hive::CurrentUser => Root::CurrentUser,
        }
    }

    /// Every Uninstall key that names a program, in registry order.
    pub fn read_raw_entries() -> Vec<RawEntry> {
        let mut entries = Vec::new();
        for (hive, wow, path) in UNINSTALL_LOCATIONS {
            let Some(parent) = Key::open(root_of(hive), path) else { continue };
            for id in parent.subkey_names() {
                let Some(key) = parent.open_sub(&id) else { continue };
                let name = key.string("DisplayName");
                let system = match key.value("SystemComponent") {
                    Some(Value::Dword(d)) => d != 0,
                    Some(Value::Qword(q)) => q != 0,
                    Some(Value::Str(s)) => !s.is_empty(),
                    _ => false,
                };
                if !is_listed(name.as_deref(), system) {
                    continue;
                }
                entries.push(RawEntry {
                    subkey_path: format!(r"{path}\{id}"),
                    id,
                    hive: Some(hive),
                    wow,
                    display_name: name.unwrap_or_default(),
                    publisher: key.string("Publisher"),
                    display_version: key.string("DisplayVersion"),
                    install_date: key.string("InstallDate"),
                    estimated_size_kb: match key.value("EstimatedSize") {
                        Some(Value::Dword(d)) => Some(EstimatedSize::Dword(d)),
                        Some(Value::Qword(q)) => Some(EstimatedSize::Qword(q)),
                        _ => None,
                    },
                    uninstall_string: key.string("UninstallString"),
                    quiet_uninstall_string: key.string("QuietUninstallString"),
                    install_location: key.string("InstallLocation"),
                    display_icon: key.string("DisplayIcon"),
                    url_info_about: key.string("URLInfoAbout"),
                    help_link: key.string("HelpLink"),
                });
            }
        }
        entries
    }
}

#[cfg(windows)]
pub use win::read_raw_entries;

#[cfg(not(windows))]
pub fn read_raw_entries() -> Vec<RawEntry> {
    Vec::new()
}

/// Turns raw entries into rows: normalized, ids made unique, health
/// assessed (a couple of existence checks per program, cheap enough for
/// every list).
pub fn programs_from(entries: &[RawEntry], exists: &dyn Fn(&str) -> bool) -> Vec<Program> {
    let mut programs: Vec<Program> = entries.iter().map(normalize_program).collect();
    dedupe_ids(&mut programs);
    for program in &mut programs {
        program.health = Some(assess_health(program, exists));
    }
    programs
}

/// The installed programs. An empty answer on a real machine almost never
/// means "nothing installed" (a registry read contended by antivirus at
/// first boot is the recorded cause), so it is tried once more after a
/// moment before the screen is allowed to say "Couldn't find any installed
/// programs". 3.x's last resort, a `reg.exe` text parse, existed because a
/// PowerShell pipeline could fail silently; there is no pipeline here.
pub fn list_installed_programs() -> Vec<Program> {
    let exists = |path: &str| std::path::Path::new(path).exists();
    let mut entries = read_raw_entries();
    if entries.is_empty() {
        std::thread::sleep(std::time::Duration::from_millis(400));
        entries = read_raw_entries();
    }
    programs_from(&entries, &exists)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listed_needs_a_name_and_no_truthy_system_component() {
        assert!(is_listed(Some("7-Zip"), false));
        assert!(!is_listed(Some("7-Zip"), true));
        assert!(!is_listed(Some(""), false));
        assert!(!is_listed(None, false));
    }

    #[test]
    fn the_three_hives_are_in_3xs_order() {
        let order: Vec<_> = UNINSTALL_LOCATIONS.iter().map(|(h, wow, _)| (*h, *wow)).collect();
        assert_eq!(order, [(Hive::LocalMachine, false), (Hive::LocalMachine, true), (Hive::CurrentUser, false)]);
    }
}
