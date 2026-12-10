//! One row of the Applications list, and the rules that shape the raw
//! registry data into it (`backend/src/services/programs.js`).

use std::collections::HashMap;

/// Where a row came from. A registry program has no `source` in 3.x.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Source {
    #[default]
    Registry,
    Store,
    Chocolatey,
    Extension,
    Unregistered,
    Feature,
    Update,
    OtherUser,
}

/// Which registry hive an Uninstall entry was read from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hive {
    LocalMachine,
    CurrentUser,
}

/// The Type column. Written only where Windows records it structurally.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch {
    Bits32,
    Bits64,
}

impl Arch {
    pub fn label(self) -> &'static str {
        match self {
            Arch::Bits32 => "32-bit",
            Arch::Bits64 => "64-bit",
        }
    }
}

/// Whether a registry entry can still uninstall itself
/// (`programHealth.js`). `orphaned` needs positive evidence.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Health {
    pub orphaned: bool,
    pub uninstaller_missing: Option<bool>,
    pub install_location_missing: Option<bool>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SigStatus {
    Valid,
    Unsigned,
    /// Signed, but the file changed after signing or the signer is not trusted.
    Broken,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    pub status: SigStatus,
    pub signer: Option<String>,
}

/// A row. Field names follow 3.x's program object; sizes are bytes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Program {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub version: String,
    /// `YYYY-MM-DD`.
    pub install_date: Option<String>,
    /// The date was inferred (key write time, folder creation time).
    pub install_date_approximate: bool,
    pub size_bytes: Option<u64>,
    pub size_measured: bool,
    pub uninstall_string: Option<String>,
    /// The vendor's own silent command (`QuietUninstallString`), which beats
    /// any flag Prune would add (`silentUninstall.js`).
    pub quiet_uninstall_string: Option<String>,
    pub install_location: Option<String>,
    /// `HKLM:\...` / `HKCU:\...`, the form Quarantine understands.
    pub registry_key: Option<String>,
    pub display_icon: Option<String>,
    pub architecture: Option<Arch>,
    pub website: Option<String>,
    pub health: Option<Health>,
    pub source: Source,
    pub version_from_binary: bool,
    pub signature: Option<Signature>,
    // Store
    pub package_full_name: Option<String>,
    pub package_name: Option<String>,
    /// `None` until Windows has said; read as "not removable".
    pub non_removable: Option<bool>,
    // Extension
    pub browser: Option<String>,
    pub extension_id: Option<String>,
    pub enabled: Option<bool>,
    // Chocolatey
    pub chocolatey_id: Option<String>,
    // Other accounts
    pub owner: Option<String>,
    // Windows features
    pub feature_protected: bool,
    /// The feature's own name (`Microsoft-Windows-Subsystem-Linux`), which
    /// turning it off needs; the row shows its caption.
    pub feature_name: Option<String>,
    // Windows updates
    /// The update's number without `KB`, which removing it needs.
    pub kb: Option<String>,
}

impl Program {
    /// No valid signature on the program's own files: none at all, or one
    /// that no longer matches. Programs not checked are not counted.
    pub fn is_unsigned(&self) -> bool {
        matches!(self.signature.as_ref().map(|s| s.status), Some(SigStatus::Unsigned | SigStatus::Broken))
    }

    pub fn is_orphaned(&self) -> bool {
        self.health.as_ref().is_some_and(|h| h.orphaned)
    }
}

/// What an Uninstall key holds, before any rule is applied.
#[derive(Debug, Clone, Default)]
pub struct RawEntry {
    /// The subkey's own name (`PSChildName`).
    pub id: String,
    pub hive: Option<Hive>,
    /// Read from `WOW6432Node`.
    pub wow: bool,
    /// The key under the hive: `SOFTWARE\...\Uninstall\<id>`.
    pub subkey_path: String,
    pub display_name: String,
    pub publisher: Option<String>,
    pub display_version: Option<String>,
    pub install_date: Option<String>,
    /// `EstimatedSize` as Windows holds it (KB): a DWORD, or a QWORD that
    /// some installers write.
    pub estimated_size_kb: Option<EstimatedSize>,
    pub uninstall_string: Option<String>,
    pub quiet_uninstall_string: Option<String>,
    pub install_location: Option<String>,
    pub display_icon: Option<String>,
    pub url_info_about: Option<String>,
    pub help_link: Option<String>,
}

fn non_empty(value: &Option<String>) -> Option<String> {
    value.as_ref().filter(|v| !v.is_empty()).cloned()
}

/// `EstimatedSize` in the type it was written as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstimatedSize {
    Dword(u32),
    Qword(u64),
}

impl EstimatedSize {
    /// Bytes, or `None` when the value is not a size. A DWORD of 0x8000_0000
    /// or more is what PowerShell reads as a negative Int32 (3.x showed
    /// "-1 KB"), so it is not recorded (deliberate difference 1). A QWORD is
    /// an Int64 to PowerShell and 3.x showed it: only one past Int64 (or too
    /// large to hold in bytes) is not a size.
    pub fn bytes(self) -> Option<u64> {
        match self {
            EstimatedSize::Dword(kb) => (kb < 0x8000_0000).then(|| u64::from(kb) * 1024),
            EstimatedSize::Qword(kb) => kb.checked_mul(1024).filter(|_| kb < 1 << 63),
        }
    }
}

/// The raw-registry-shape-to-row mapping (`normalizeProgram`).
pub fn normalize_program(raw: &RawEntry) -> Program {
    Program {
        id: raw.id.clone(),
        name: raw.display_name.clone(),
        publisher: non_empty(&raw.publisher).unwrap_or_else(|| "Unknown Publisher".to_owned()),
        version: non_empty(&raw.display_version).unwrap_or_default(),
        install_date: raw.install_date.as_deref().and_then(parse_registry_date),
        // EstimatedSize is KB in the registry; the app works in bytes.
        size_bytes: raw.estimated_size_kb.and_then(EstimatedSize::bytes),
        uninstall_string: non_empty(&raw.uninstall_string),
        quiet_uninstall_string: non_empty(&raw.quiet_uninstall_string),
        install_location: non_empty(&raw.install_location),
        registry_key: raw.hive.map(|h| registry_key_path(h, &raw.subkey_path)),
        display_icon: non_empty(&raw.display_icon),
        architecture: architecture_from(raw.hive, raw.wow),
        website: first_http_url(&[raw.url_info_about.as_deref(), raw.help_link.as_deref()]),
        ..Program::default()
    }
}

/// `HKLM:\SOFTWARE\...` for the hive and key (`toPowerShellRegistryPath`).
pub fn registry_key_path(hive: Hive, subkey_path: &str) -> String {
    let prefix = match hive {
        Hive::LocalMachine => "HKLM:",
        Hive::CurrentUser => "HKCU:",
    };
    format!("{prefix}\\{subkey_path}")
}

/// 32- or 64-bit from WHERE the entry lives. A per-user entry carries no
/// architecture and gives `None`: a wrong "64-bit" is worse than a blank.
pub fn architecture_from(hive: Option<Hive>, wow: bool) -> Option<Arch> {
    match hive {
        Some(Hive::LocalMachine) => Some(if wow { Arch::Bits32 } else { Arch::Bits64 }),
        _ => None,
    }
}

/// The first value that is an `http(s)://` address (`firstHttpUrl`). Both
/// fields are third-party text and plenty of them are not URLs.
pub fn first_http_url(candidates: &[Option<&str>]) -> Option<String> {
    candidates.iter().flatten().map(|c| c.trim()).find_map(|c| {
        let lower = c.to_ascii_lowercase();
        let rest = lower.strip_prefix("https://").or_else(|| lower.strip_prefix("http://"))?;
        rest.chars().next().filter(|ch| !ch.is_whitespace()).map(|_| c.to_owned())
    })
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => 29,
        _ => 28,
    }
}

/// Registry `InstallDate` is `YYYYMMDD` or absent. Returns `YYYY-MM-DD`, or
/// `None` for anything that is not a calendar date from 1980 on. Squirrel
/// installers write minutes where the month belongs ("20252515"), which 3.x
/// once showed as "Invalid Date": a date that is not on the calendar is no
/// date (`parseRegistryDate`).
pub fn parse_registry_date(raw: &str) -> Option<String> {
    if raw.len() != 8 || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let year = raw[0..4].parse::<u32>().ok()?;
    let month = raw[4..6].parse::<u32>().ok()?;
    let day = raw[6..8].parse::<u32>().ok()?;
    if year < 1980 || !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
        return None;
    }
    Some(format!("{}-{}-{}", &raw[0..4], &raw[4..6], &raw[6..8]))
}

/// Registry subkey names are not unique across the three hives (7-Zip uses
/// the literal "7-Zip" in both the 64-bit and the WOW6432Node hive).
/// Order-stable: the first keeps its id, later collisions get `#2`, `#3`.
pub fn dedupe_ids(programs: &mut [Program]) {
    let mut seen: HashMap<String, u32> = HashMap::new();
    for program in programs {
        let count = seen.entry(program.id.clone()).or_insert(0);
        *count += 1;
        if *count > 1 {
            program.id = format!("{}#{}", program.id, count);
        }
    }
}
