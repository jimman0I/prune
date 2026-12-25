//! The registry half of the leftover scan (`registryLeftovers.js`).
//!
//! 3.x ran one generated PowerShell script; each of its passes is a function
//! here, over the same roots, matching the same text, anchoring on the same
//! values, in the same order (the order decides which of two duplicate hits
//! survives). Keys are read through `winreg` in the 64-bit view, values as
//! .NET's `GetValue` hands them over (expanded, `[string]`-cast).
//!
//! Hit paths are spelled as PowerShell's `.Name` spells them
//! (`HKEY_CURRENT_USER\Software\Vendor`); every comparison is canonical.
use std::collections::HashSet;
use std::sync::OnceLock;

use super::model::{Group, RegistryItem};
use super::pattern::Pattern;
pub use crate::programs::chocolatey::canonical_key_path;

/// Every list of roots the scan reads, as PowerShell provider paths. The
/// default reads nothing (tests fill in only what they plant).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegistryRoots {
    pub software: Vec<String>,
    pub classes: Vec<String>,
    pub clsid: Vec<String>,
    pub registered_applications: Vec<String>,
    pub uninstall: Vec<String>,
    pub app_paths: Vec<String>,
    pub run: Vec<String>,
    pub shared_dlls: Vec<String>,
    pub firewall: Vec<String>,
    pub msconfig: Vec<String>,
    pub event_log: Vec<String>,
    pub ufh: Vec<String>,
    pub mui_cache: Vec<String>,
    pub app_compat: Vec<String>,
    pub user_assist: Vec<String>,
    pub audio_policy: Vec<String>,
    pub installer_folders: Vec<String>,
    pub tracing: Vec<String>,
    pub radar: Vec<String>,
}

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

impl RegistryRoots {
    /// 3.x's roots, exactly.
    pub fn system() -> Self {
        RegistryRoots {
            software: list(&[r"HKCU:\Software", r"HKLM:\Software", r"HKLM:\Software\WOW6432Node"]),
            classes: list(&[r"HKCU:\Software\Classes", r"HKLM:\Software\Classes"]),
            clsid: list(&[
                r"HKCU:\Software\Classes\CLSID",
                r"HKLM:\Software\Classes\CLSID",
                r"HKLM:\Software\Classes\WOW6432Node\CLSID",
            ]),
            registered_applications: list(&[
                r"HKCU:\Software\RegisteredApplications",
                r"HKLM:\Software\RegisteredApplications",
                r"HKLM:\Software\WOW6432Node\RegisteredApplications",
            ]),
            uninstall: list(&[
                r"HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall",
                r"HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
                r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall",
            ]),
            app_paths: list(&[
                r"HKLM:\Software\Microsoft\Windows\CurrentVersion\App Paths",
                r"HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\App Paths",
            ]),
            run: list(&[
                r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Run",
                r"HKCU:\Software\Microsoft\Windows\CurrentVersion\RunOnce",
                r"HKLM:\Software\Microsoft\Windows\CurrentVersion\Run",
                r"HKLM:\Software\Microsoft\Windows\CurrentVersion\RunOnce",
                r"HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
                r"HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\RunOnce",
                r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Policies\Explorer\Run",
                r"HKLM:\Software\Microsoft\Windows\CurrentVersion\Policies\Explorer\Run",
                r"HKCU:\Software\Microsoft\Windows\CurrentVersion\RunServices",
                r"HKLM:\Software\Microsoft\Windows\CurrentVersion\RunServices",
                r"HKCU:\Software\Microsoft\Windows\CurrentVersion\RunServicesOnce",
                r"HKLM:\Software\Microsoft\Windows\CurrentVersion\RunServicesOnce",
            ]),
            shared_dlls: list(&[
                r"HKLM:\Software\Microsoft\Windows\CurrentVersion\SharedDLLs",
                r"HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\SharedDLLs",
            ]),
            firewall: list(&[
                r"HKLM:\System\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules",
            ]),
            msconfig: list(&[r"HKLM:\Software\Microsoft\Shared Tools\MSConfig\startupreg"]),
            event_log: list(&[r"HKLM:\System\CurrentControlSet\Services\EventLog\Application"]),
            ufh: list(&[r"HKCU:\Software\Microsoft\Windows\CurrentVersion\UFH\SHC"]),
            mui_cache: list(&[r"HKCU:\Software\Classes\Local Settings\Software\Microsoft\Windows\Shell\MuiCache"]),
            app_compat: list(&[
                r"HKCU:\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers",
                r"HKLM:\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers",
                r"HKCU:\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Compatibility Assistant\Store",
            ]),
            user_assist: list(&[r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\UserAssist"]),
            audio_policy: list(&[
                r"HKCU:\Software\Microsoft\Internet Explorer\LowRegistry\Audio\PolicyConfig\PropertyStore",
            ]),
            installer_folders: list(&[r"HKLM:\Software\Microsoft\Windows\CurrentVersion\Installer\Folders"]),
            tracing: list(&[r"HKLM:\Software\Microsoft\Tracing", r"HKLM:\Software\WOW6432Node\Microsoft\Tracing"]),
            radar: list(&[r"HKLM:\Software\Microsoft\RADAR\HeapLeakDetection\DiagnosedApplications"]),
        }
    }
}

/// Windows' own file-type classes. Deleting one as a whole key breaks how
/// every file or folder opens, and a program's name can only reach one by
/// accident (`CORE_FILE_CLASSES` in 3.x).
const CORE_FILE_CLASSES: &[&str] = &[
    "*",
    "file",
    "folder",
    "directory",
    "drive",
    "AllFilesystemObjects",
    "Unknown",
    "Applications",
    "SystemFileAssociations",
    "exefile",
    "lnkfile",
    "batfile",
    "cmdfile",
    "dllfile",
    "inffile",
    "inifile",
    "txtfile",
    "regfile",
    "htmlfile",
];

/// Keys that belong to Windows or to every program at once, plus every
/// container the scan reads: a match inside one is a leftover, the container
/// never is. Values are exempt (removing one Run value is the point).
fn protected() -> &'static HashSet<String> {
    static SET: OnceLock<HashSet<String>> = OnceLock::new();
    SET.get_or_init(|| {
        let r = RegistryRoots::system();
        let extras = [
            r"HKLM:\System\CurrentControlSet\Services\EventLog",
            r"HKLM:\System\CurrentControlSet\Services",
            r"HKLM:\Software\Classes\Installer",
            r"HKLM:\Software\Classes\Interface",
            r"HKLM:\Software\Classes\TypeLib",
            r"HKLM:\Software\Classes\AppID",
            r"HKLM:\Software\Classes\WOW6432Node",
            r"HKLM:\Software\Microsoft",
            r"HKCU:\Software\Microsoft",
            r"HKLM:\Software\WOW6432Node\Microsoft",
            r"HKLM:\Software\Policies",
            r"HKCU:\Software\Policies",
            r"HKLM:\Software\Microsoft\Windows",
            r"HKCU:\Software\Microsoft\Windows",
            r"HKLM:\Software\Microsoft\Windows NT",
            r"HKCU:\Software\Microsoft\Windows NT",
            r"HKLM:\Software\WOW6432Node\Microsoft\Windows",
            r"HKLM:\Software\Microsoft\Windows\CurrentVersion",
            r"HKCU:\Software\Microsoft\Windows\CurrentVersion",
            r"HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion",
            r"HKLM:\Software\Microsoft\Windows NT\CurrentVersion",
        ];
        r.software
            .iter()
            .chain(&r.classes)
            .chain(&r.uninstall)
            .chain(&r.app_paths)
            .chain(&r.run)
            .chain(&r.shared_dlls)
            .chain(&r.firewall)
            .chain(&r.msconfig)
            .chain(&r.event_log)
            .chain(&r.clsid)
            .chain(&r.registered_applications)
            .map(String::as_str)
            .chain(extras)
            .map(canonical_key_path)
            .chain(CORE_FILE_CLASSES.iter().flat_map(|n| {
                [format!(r"HKLM:\Software\Classes\{n}"), format!(r"HKCU:\Software\Classes\{n}")]
                    .map(|p| canonical_key_path(&p))
            }))
            .collect()
    })
}

/// Whether this key must never be offered for deletion on its own. A path
/// shorter than hive\Software\Something cannot be one program's key.
pub fn is_protected_key(path: &str) -> bool {
    let canonical = canonical_key_path(path);
    canonical.split('\\').filter(|s| !s.is_empty()).count() < 3 || protected().contains(&canonical)
}

/// What one pass reported, before `normalize_registry_items`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RawRegistryHit {
    pub path: String,
    pub value_name: Option<String>,
    pub is_uninstall_entry: bool,
    /// Matched through the program's own folder (3.x `how: 'anchor'`).
    pub anchored: bool,
    pub text: Option<String>,
    pub label: Option<String>,
    /// A COM class that a file of Windows serves.
    pub of_windows: bool,
}

/// No duplicates (by canonical path and upper-cased value name, the anchored
/// one kept), no protected whole keys, no fields that say nothing.
pub fn normalize_registry_items(raw: Vec<RawRegistryHit>) -> Vec<RegistryItem> {
    let mut ordered = raw;
    ordered.sort_by_key(|h| !h.anchored);
    let mut seen = HashSet::new();
    let mut items = Vec::new();
    for entry in ordered {
        let path = entry.path.trim().to_owned();
        if path.is_empty() {
            continue;
        }
        let value_name = entry.value_name.filter(|v| !v.is_empty());
        if value_name.is_none() && is_protected_key(&path) {
            continue;
        }
        let identity = format!(
            "{}||{}",
            canonical_key_path(&path),
            value_name.as_deref().map(str::to_uppercase).unwrap_or_default()
        );
        if !seen.insert(identity) {
            continue;
        }
        let text = entry.text.filter(|t| !t.trim().is_empty()).map(|t| t.chars().take(300).collect());
        let value_label = match (&value_name, entry.label) {
            (Some(v), Some(l)) if !l.is_empty() && &l != v => Some(l),
            _ => None,
        };
        items.push(RegistryItem {
            path,
            value_name,
            value_label,
            is_uninstall_entry: entry.is_uninstall_entry,
            confidence: None,
            anchored: entry.anchored,
            text,
            of_windows: entry.of_windows,
        });
    }
    items
}

/// What a registry sweep searches with.
#[derive(Debug, Clone)]
pub struct RegistryScanOptions {
    pub advanced: bool,
    /// The Advanced scan's distinctive-word pattern, joined to the name's.
    pub extra: Option<Pattern>,
    /// The program's own folders: a value naming one is anchored.
    pub anchor_dirs: Vec<String>,
    pub roots: RegistryRoots,
    /// UserAssist's known-folder GUIDs (upper case) and their paths.
    pub known_folders: Vec<(String, String)>,
}

impl Default for RegistryScanOptions {
    fn default() -> Self {
        RegistryScanOptions {
            advanced: false,
            extra: None,
            anchor_dirs: Vec::new(),
            roots: RegistryRoots::system(),
            known_folders: system_known_folders(),
        }
    }
}

/// The thirteen known folders 3.x's UserAssist pass maps.
pub fn system_known_folders() -> Vec<(String, String)> {
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    let local = env("LOCALAPPDATA");
    vec![
        ("{6D809377-6AF0-444B-8957-A3773F02200E}".into(), env("ProgramW6432")),
        ("{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}".into(), env("ProgramFiles(x86)")),
        ("{905E63B6-C1BF-494E-B29C-65B732D3D21A}".into(), env("ProgramFiles")),
        ("{F38BF404-1D43-42F2-9305-67DE0B28FC23}".into(), env("windir")),
        ("{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}".into(), known_folder(KnownFolder::System)),
        ("{D65231B0-B2F1-4857-A4CE-A8E7C6EA7D27}".into(), known_folder(KnownFolder::SystemX86)),
        ("{F1B32785-6FBA-4FCF-9D55-7B8E7F157091}".into(), local.clone()),
        ("{3EB685DB-65F9-4CF6-A03A-E3EF65729F3D}".into(), env("APPDATA")),
        ("{62AB5D82-FDC1-4DC3-A9DD-070D1D495D97}".into(), env("ProgramData")),
        ("{5CD7AEE2-2219-4A67-B85D-6C9CE15660CB}".into(), format!(r"{local}\Programs")),
        ("{B4BFCC3A-DB2C-424C-B029-7FE99A87C641}".into(), known_folder(KnownFolder::Desktop)),
        ("{0139D44E-6AFE-49F2-8690-3DAFCAE6FFB8}".into(), known_folder(KnownFolder::CommonPrograms)),
        ("{A77F5D77-2E2B-44C3-A6A2-ABA601054A51}".into(), known_folder(KnownFolder::Programs)),
    ]
}

enum KnownFolder {
    System,
    SystemX86,
    Desktop,
    CommonPrograms,
    Programs,
}

/// `[Environment]::GetFolderPath(...)`, through `SHGetKnownFolderPath`.
#[cfg(windows)]
fn known_folder(which: KnownFolder) -> String {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{
        FOLDERID_CommonPrograms, FOLDERID_Desktop, FOLDERID_Programs, FOLDERID_System, FOLDERID_SystemX86,
        KF_FLAG_DEFAULT, SHGetKnownFolderPath,
    };
    let id = match which {
        KnownFolder::System => FOLDERID_System,
        KnownFolder::SystemX86 => FOLDERID_SystemX86,
        KnownFolder::Desktop => FOLDERID_Desktop,
        KnownFolder::CommonPrograms => FOLDERID_CommonPrograms,
        KnownFolder::Programs => FOLDERID_Programs,
    };
    // SAFETY: the returned buffer is read once and freed with CoTaskMemFree.
    unsafe {
        match SHGetKnownFolderPath(&id, KF_FLAG_DEFAULT, None) {
            Ok(p) => {
                let text = p.to_string().unwrap_or_default();
                CoTaskMemFree(Some(p.0 as *const _));
                text
            }
            Err(_) => String::new(),
        }
    }
}

#[cfg(not(windows))]
fn known_folder(_: KnownFolder) -> String {
    String::new()
}

/// The registry sweep for one program. With nothing to match by name it
/// still runs on the program's folders alone; with neither it finds nothing.
pub fn scan_registry_leftovers(name: &str, publisher: &str, opts: &RegistryScanOptions) -> Group<RegistryItem> {
    let base = Pattern::for_program(name, Some(publisher));
    if base.is_none() && opts.anchor_dirs.is_empty() {
        return Group::empty();
    }
    // The Classes hive holds the file-type registrations of every program on
    // the machine, so a single shared word would match hundreds of them: it is
    // searched by the program's name and publisher only, never by the words
    // the Advanced scan adds.
    let classes = base.clone();
    let own = Pattern::for_program(name, None);
    let pattern = if opts.advanced { Pattern::either(base, opts.extra.clone()) } else { base };
    #[cfg(windows)]
    {
        let raw = sweep::run(pattern.as_ref(), classes.as_ref(), own.as_ref(), opts);
        Group::of(normalize_registry_items(raw))
    }
    #[cfg(not(windows))]
    {
        let _ = (pattern, classes, own);
        Group::empty()
    }
}

/// Safe mode's registry half: the program's own key, reported only if it is
/// still there. Only an `HKLM:\` or `HKCU:\` path is looked at.
pub fn scan_registry_anchor(registry_key: Option<&str>) -> Group<RegistryItem> {
    let Some(key) = registry_key else { return Group::empty() };
    let scannable = key.len() > 6
        && (key[..6].eq_ignore_ascii_case(r"HKLM:\") || key[..6].eq_ignore_ascii_case(r"HKCU:\"))
        && !key[6..].chars().any(|c| (c as u32) < 0x20);
    if !scannable {
        return Group::empty();
    }
    #[cfg(windows)]
    {
        match sweep::open(key) {
            Some(node) => Group::of(normalize_registry_items(vec![RawRegistryHit {
                path: node.name,
                is_uninstall_entry: true,
                ..RawRegistryHit::default()
            }])),
            None => Group::empty(),
        }
    }
    #[cfg(not(windows))]
    Group::empty()
}

/// Whether a key (any spelling: `HKEY_CURRENT_USER\...`, `HKCU:\...`,
/// `HKLM\...`) exists, and when `value` is given whether that value does.
pub fn key_exists(path: &str, value: Option<&str>) -> bool {
    #[cfg(windows)]
    {
        use crate::winreg::{Key, Root};
        let canonical = canonical_key_path(path);
        let (root, rest) = match canonical.split_once('\\') {
            Some(("HKLM", rest)) => (Root::LocalMachine, rest.to_owned()),
            Some(("HKCU", rest)) => (Root::CurrentUser, rest.to_owned()),
            Some(("HKU", rest)) => (Root::Users, rest.to_owned()),
            _ => return false,
        };
        // canonical_key_path upper-cases; registry names are case-insensitive.
        let Some(key) = Key::open(root, &rest) else { return false };
        value.is_none_or(|v| key.value(v).is_some())
    }
    #[cfg(not(windows))]
    {
        let _ = (path, value);
        false
    }
}

/// ROT13 on ASCII letters, its own inverse (UserAssist's encoding).
pub fn rot13(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'a'..='z' => (((c as u8 - b'a' + 13) % 26) + b'a') as char,
            'A'..='Z' => (((c as u8 - b'A' + 13) % 26) + b'A') as char,
            _ => c,
        })
        .collect()
}

#[cfg(windows)]
mod sweep {
    use super::{Pattern, RawRegistryHit, RegistryScanOptions, rot13};
    use crate::programs::protection::is_at_or_under;
    use crate::winreg::{Key, Root, expand_env};

    pub(super) struct Node {
        key: Key,
        pub name: String,
    }

    /// Opens a provider path (`HKCU:\Software\X`) and names it as `.Name` does.
    pub(super) fn open(path: &str) -> Option<Node> {
        let (root, hive) = if path.len() >= 5 && path[..5].eq_ignore_ascii_case("HKCU:") {
            (Root::CurrentUser, "HKEY_CURRENT_USER")
        } else if path.len() >= 5 && path[..5].eq_ignore_ascii_case("HKLM:") {
            (Root::LocalMachine, "HKEY_LOCAL_MACHINE")
        } else {
            return None;
        };
        let sub = path[5..].trim_start_matches('\\');
        Key::open(root, sub).map(|key| Node { key, name: format!(r"{hive}\{sub}") })
    }

    impl Node {
        /// Every subkey that opens, with its own name (`PSChildName`).
        fn children(&self) -> Vec<(String, Node)> {
            self.key
                .subkey_names()
                .into_iter()
                .filter_map(|n| {
                    let key = self.key.open_sub(&n)?;
                    let name = format!(r"{}\{n}", self.name);
                    Some((n, Node { key, name }))
                })
                .collect()
        }
        fn child(&self, name: &str) -> Option<Node> {
            self.key.open_sub(name).map(|key| Node { key, name: format!(r"{}\{name}", self.name) })
        }
        /// `[string]$key.GetValue(name)`: "" when absent.
        fn text(&self, name: &str) -> String {
            self.key.value(name).map(|v| v.ps_text()).unwrap_or_default()
        }
        fn has(&self, name: &str) -> bool {
            self.key.value(name).is_some()
        }
        /// `@($key.GetValue(name)) -join '|'`.
        fn joined(&self, name: &str) -> String {
            match self.key.value(name) {
                Some(crate::winreg::Value::MultiStr(items)) => items.join("|"),
                Some(v) => v.ps_text(),
                None => String::new(),
            }
        }
        fn value_names(&self) -> Vec<String> {
            self.key.value_names()
        }
    }

    struct Sweep<'a> {
        pattern: Option<&'a Pattern>,
        /// What the Classes roots are matched by: name and publisher only.
        classes: Option<&'a Pattern>,
        /// What the lists that are mostly Windows' are matched by: the name.
        own: Option<&'a Pattern>,
        /// Lower case, one trailing separator.
        anchors: Vec<String>,
        found: Vec<RawRegistryHit>,
    }

    fn exists(path: &str) -> bool {
        !path.is_empty() && std::path::Path::new(path).exists()
    }

    /// `[regex]::Match($data, '(?:^|\|)App=([^|]*)')`: the first field
    /// that starts with `App=`.
    fn field(data: &str, name: &str) -> String {
        let prefix = format!("{name}=");
        data.split('|').find_map(|s| s.strip_prefix(prefix.as_str())).unwrap_or_default().to_owned()
    }

    /// The keys Microsoft signs .NET's own assemblies with.
    const FRAMEWORK_KEYS: [&str; 3] = ["b77a5c561934e089", "b03f5f7f11d50a3a", "31bf3856ad364e35"];

    /// Whether the file that serves a COM class is one of Windows'. A bare
    /// file name is looked up in System32. `mscoree.dll` serves every .NET
    /// class, so there the assembly it names decides.
    fn served_by_windows(command: &str, assembly: &str, windows: &str) -> bool {
        let command = expand_env(command.trim());
        let path = command.trim_start_matches('"');
        if path.is_empty() {
            return false;
        }
        let end = path.find('"').unwrap_or(path.len());
        let file = path[..end].to_lowercase();
        if file.rsplit(['\\', '/']).next() == Some("mscoree.dll") {
            let assembly = assembly.to_lowercase();
            return FRAMEWORK_KEYS.iter().any(|k| assembly.contains(k));
        }
        !file.contains(['\\', '/']) || is_at_or_under(&file, windows)
    }

    fn eq_ci(a: &str, b: &str) -> bool {
        a.eq_ignore_ascii_case(b)
    }

    impl Sweep<'_> {
        fn matches(&self, text: &str) -> bool {
            self.pattern.is_some_and(|p| p.is_match(text))
        }
        fn matches_classes(&self, text: &str) -> bool {
            self.classes.is_some_and(|p| p.is_match(text))
        }
        /// The program's own name, and nothing looser.
        fn named(&self, text: &str) -> bool {
            self.own.is_some_and(|p| p.is_match(text))
        }
        /// A key inside a vendor's own. One word is enough only where the vendor
        /// is this program's: anywhere else it is someone else's key, and most
        /// of all under Microsoft ("Device" named Windows' Device Association
        /// Framework when Apple's device support was removed).
        fn matches_under(&self, vendor: &str, child: &str) -> bool {
            let of_everyone = ["Microsoft", "ODBC", "Clients", "Policies"].iter().any(|s| eq_ci(vendor, s));
            if !of_everyone && self.matches(vendor) {
                return self.matches(child);
            }
            // The vendor's name is often left off (`Microsoft\Edge`); then the
            // rest must be the whole name, or Edge would take `EdgeWebView`,
            // which other programs run on.
            let full = format!("{vendor} {child}");
            self.named(child) || self.own.is_some_and(|p| p.terms().iter().any(|t| eq_ci(t, &full)))
        }
        /// `Test-Anchored`: the value, lower-cased with one trailing
        /// separator, contains one of the program's folders.
        fn anchored(&self, value: &str) -> bool {
            if value.is_empty() {
                return false;
            }
            let lower = format!(r"{}\", value.to_lowercase().trim_end_matches('\\'));
            self.anchors.iter().any(|a| lower.contains(a.as_str()))
        }
        fn add(
            &mut self,
            path: &str,
            value: Option<&str>,
            uninstall: bool,
            anchor: bool,
            text: Option<String>,
            label: Option<String>,
        ) {
            self.found.push(RawRegistryHit {
                path: path.to_owned(),
                value_name: value.map(str::to_owned),
                is_uninstall_entry: uninstall,
                anchored: anchor,
                text,
                label,
                of_windows: false,
            });
        }

        fn each_root(roots: &[String]) -> impl Iterator<Item = Node> + '_ {
            roots.iter().filter_map(|r| open(r))
        }

        fn vendor_keys(&mut self, opts: &RegistryScanOptions) {
            for root in Self::each_root(&opts.roots.software) {
                for (child, node) in root.children() {
                    if self.matches(&child) {
                        self.add(&node.name, None, false, false, None, None);
                    }
                }
            }
            for root in Self::each_root(&opts.roots.classes) {
                for (child, node) in root.children() {
                    if self.matches_classes(&child) {
                        self.add(&node.name, None, false, false, None, None);
                    }
                }
            }
            for root in Self::each_root(&opts.roots.software) {
                for (vendor, vnode) in root.children() {
                    if eq_ci(&vendor, "Classes") || eq_ci(&vendor, "WOW6432Node") {
                        continue;
                    }
                    for (child, node) in vnode.children() {
                        if self.matches_under(&vendor, &child) {
                            self.add(&node.name, None, false, false, None, None);
                        }
                    }
                }
            }
        }

        fn path_caches(&mut self, opts: &RegistryScanOptions) {
            if self.anchors.is_empty() {
                return;
            }
            let r = &opts.roots;
            for root in Self::each_root(&r.ufh) {
                for v in root.value_names() {
                    let data = root.joined(&v);
                    if self.anchored(&data) {
                        self.add(&root.name, Some(&v), false, true, Some(data), None);
                    }
                }
            }
            // A value name containing a folder followed by `\` or its end.
            let trimmed: Vec<String> = self.anchors.iter().map(|a| a.trim_end_matches('\\').to_owned()).collect();
            let names_folder = |name: &str| {
                let lower = name.to_lowercase();
                trimmed.iter().any(|a| {
                    lower
                        .match_indices(a.as_str())
                        .any(|(i, _)| matches!(lower[i + a.len()..].chars().next(), None | Some('\\')))
                })
            };
            let roots: Vec<String> =
                r.mui_cache.iter().chain(&r.app_compat).chain(&r.installer_folders).cloned().collect();
            for root in Self::each_root(&roots) {
                for v in root.value_names() {
                    if names_folder(&v) {
                        self.add(&root.name, Some(&v), false, true, Some(v.clone()), None);
                    }
                }
            }
            let mut encoded: Vec<String> = Vec::new();
            for anchor in &self.anchors {
                encoded.push(rot13(anchor));
                for (guid, folder) in &opts.known_folders {
                    if folder.is_empty() {
                        continue;
                    }
                    let prefix = format!(r"{}\", folder.to_lowercase().trim_end_matches('\\'));
                    if let Some(rest) = anchor.strip_prefix(prefix.as_str()) {
                        encoded.push(rot13(&format!(r"{}\{rest}", guid.to_lowercase())));
                    }
                }
            }
            for root in Self::each_root(&r.user_assist) {
                for (_, guid_key) in root.children() {
                    let Some(count) = guid_key.child("Count") else { continue };
                    for v in count.value_names() {
                        let lower = v.to_lowercase();
                        if !encoded.iter().any(|e| lower.contains(e.as_str())) {
                            continue;
                        }
                        let mut decoded = rot13(&v);
                        if decoded.len() >= 38 && decoded.starts_with('{') && decoded.as_bytes()[37] == b'}' {
                            let guid = &decoded[..38];
                            let well_formed = guid[1..37].chars().all(|c| c.is_ascii_hexdigit() || c == '-');
                            if well_formed
                                && let Some((_, folder)) = opts
                                    .known_folders
                                    .iter()
                                    .find(|(g, f)| g.eq_ignore_ascii_case(guid) && !f.is_empty())
                            {
                                decoded = format!("{folder}{}", &decoded[38..]);
                            }
                        }
                        self.add(&count.name, Some(&v), false, true, Some(decoded.clone()), Some(decoded));
                    }
                }
            }
            let unrooted: Vec<String> = self
                .anchors
                .iter()
                .map(|a| {
                    let b = a.as_bytes();
                    if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
                        a[2..].to_owned()
                    } else {
                        a.clone()
                    }
                })
                .collect();
            for root in Self::each_root(&r.audio_policy) {
                for (_, node) in root.children() {
                    let data = node.text("");
                    let lower = data.to_lowercase();
                    if !data.is_empty() && unrooted.iter().any(|a| lower.contains(a.as_str())) {
                        self.add(&node.name, None, false, true, Some(data), None);
                    }
                }
            }
        }

        fn advanced(&mut self, opts: &RegistryScanOptions) {
            let r = &opts.roots;
            for root in Self::each_root(&r.software) {
                for (vendor, vnode) in root.children() {
                    if ["Classes", "WOW6432Node", "Microsoft", "Policies"].iter().any(|s| eq_ci(&vendor, s)) {
                        continue;
                    }
                    for (_, product) in vnode.children() {
                        for (child, node) in product.children() {
                            if self.matches_under(&vendor, &child) {
                                self.add(&node.name, None, false, false, None, None);
                            }
                        }
                    }
                }
            }
            // By the program's own name or folder only. These two lists are
            // mostly Windows': the word "Printer" named fourteen of its printing
            // classes when a printer tool was removed, and the publisher
            // "Microsoft" over a thousand (2026-12-25).
            let windows = crate::programs::protection::Env::from_env().windows_dir();
            for root in Self::each_root(&r.clsid) {
                for (_, key) in root.children() {
                    let label = key.text("");
                    let mut hit = self.named(&label);
                    let mut anchor = false;
                    let mut of_windows = false;
                    for server in ["InprocServer32", "LocalServer32"] {
                        if let Some(sub) = key.child(server) {
                            let command = sub.text("");
                            if self.anchored(&command) {
                                hit = true;
                                anchor = true;
                                break;
                            }
                            if !hit && self.named(&command) {
                                hit = true;
                            }
                            // A sync client's folder in File Explorer's sidebar is its
                            // own, though Windows serves every one of them.
                            of_windows |= hit
                                && !key.has("System.IsPinnedToNamespaceTree")
                                && served_by_windows(&command, &sub.text("Assembly"), &windows);
                        }
                    }
                    if hit {
                        self.add(&key.name, None, false, anchor, Some(label), None);
                        if let Some(last) = self.found.last_mut() {
                            last.of_windows = of_windows && !anchor;
                        }
                    }
                }
            }
            for root in Self::each_root(&r.registered_applications) {
                for v in root.value_names() {
                    if self.named(&v) || self.named(&root.text(&v)) {
                        self.add(&root.name, Some(&v), false, false, Some(v.clone()), None);
                    }
                }
            }
            for root in Self::each_root(&r.firewall) {
                for v in root.value_names() {
                    let data = root.text(&v);
                    let name = field(&data, "Name");
                    let app = field(&data, "App");
                    if !self.anchored(&app) && !app.is_empty() && self.matches(&name) && !exists(&expand_env(&app)) {
                        self.add(&root.name, Some(&v), false, false, Some(format!("{name} {app}")), None);
                    }
                }
            }
            for root in Self::each_root(&r.event_log) {
                for (child, key) in root.children() {
                    let message = key.text("EventMessageFile");
                    if self.anchored(&message) {
                        self.add(&key.name, None, false, true, Some(child.clone()), None);
                    } else if self.matches(&child) && !message.is_empty() {
                        let first = expand_env(message.split(';').next().unwrap_or("").trim_matches('"'));
                        if !first.is_empty() && !exists(&first) {
                            self.add(&key.name, None, false, false, Some(child.clone()), None);
                        }
                    }
                }
            }
            // The by-name half of the path caches: keys named for an executable.
            for root in Self::each_root(&r.tracing) {
                for (child, key) in root.children() {
                    if let Some(cut) = child.rfind('_').filter(|c| *c > 0)
                        && self.matches(&child[..cut])
                    {
                        self.add(&key.name, None, false, false, Some(child.clone()), None);
                    }
                }
            }
            for root in Self::each_root(&r.radar) {
                for (child, key) in root.children() {
                    let base = if child.len() >= 4 && child[child.len() - 4..].eq_ignore_ascii_case(".exe") {
                        &child[..child.len() - 4]
                    } else {
                        child.as_str()
                    };
                    if self.matches(base) {
                        self.add(&key.name, None, false, false, Some(child.clone()), None);
                    }
                }
            }
        }

        fn the_rest(&mut self, opts: &RegistryScanOptions) {
            let r = &opts.roots;
            for root in Self::each_root(&r.uninstall) {
                for (child, key) in root.children() {
                    let display = key.text("DisplayName");
                    let anchor = ["InstallLocation", "UninstallString", "DisplayIcon"]
                        .iter()
                        .any(|v| self.anchored(&key.text(v)));
                    if anchor {
                        self.add(&key.name, None, true, true, Some(display), None);
                    } else if self.matches(&child) || self.matches(&display) {
                        self.add(&key.name, None, true, false, Some(display), None);
                    }
                }
            }
            let windows = crate::programs::protection::Env::from_env().windows_dir();
            for root in Self::each_root(&r.app_paths) {
                for (child, key) in root.children() {
                    if self.anchored(&key.text("")) {
                        self.add(&key.name, None, false, true, None, None);
                    } else if self.matches(&child) {
                        self.add(&key.name, None, false, false, None, None);
                        if let Some(last) = self.found.last_mut() {
                            last.of_windows = served_by_windows(&key.text(""), "", &windows);
                        }
                    }
                }
            }
            for root in Self::each_root(&r.run) {
                for v in root.value_names() {
                    let data = root.text(&v);
                    let text = Some(format!("{v} {data}"));
                    if self.anchored(&data) {
                        self.add(&root.name, Some(&v), false, true, text, None);
                    } else if self.matches(&v) || self.named(&data) {
                        // One word is not enough in a command: "process" is in
                        // Discord's `--processStart`.
                        self.add(&root.name, Some(&v), false, false, text, None);
                    }
                }
            }
            for root in Self::each_root(&r.firewall) {
                for v in root.value_names() {
                    let data = root.text(&v);
                    let app = field(&data, "App");
                    if !app.is_empty() && self.anchored(&expand_env(&app)) {
                        let name = field(&data, "Name");
                        self.add(&root.name, Some(&v), false, true, Some(format!("{name} {app}")), None);
                    }
                }
            }
            for root in Self::each_root(&r.msconfig) {
                for (child, key) in root.children() {
                    let command = key.text("command");
                    let text = Some(format!("{child} {command}"));
                    if self.anchored(&command) {
                        self.add(&key.name, None, false, true, text, None);
                    } else if self.matches(&child) || self.matches(&command) {
                        self.add(&key.name, None, false, false, text, None);
                    }
                }
            }
            for root in Self::each_root(&r.shared_dlls) {
                for v in root.value_names() {
                    if self.anchored(&v) {
                        self.add(&root.name, Some(&v), false, true, Some(v.clone()), None);
                    } else if self.matches(&v) && !exists(&v) {
                        self.add(&root.name, Some(&v), false, false, Some(v.clone()), None);
                    }
                }
            }
        }
    }

    /// The passes in 3.x's order.
    pub(super) fn run(
        pattern: Option<&Pattern>,
        classes: Option<&Pattern>,
        own: Option<&Pattern>,
        opts: &RegistryScanOptions,
    ) -> Vec<RawRegistryHit> {
        let anchors =
            opts.anchor_dirs.iter().map(|a| format!(r"{}\", a.to_lowercase().trim_end_matches(['\\', '/']))).collect();
        let mut s = Sweep { pattern, classes, own, anchors, found: Vec::new() };
        s.vendor_keys(opts);
        s.path_caches(opts);
        if opts.advanced {
            s.advanced(opts);
        }
        s.the_rest(opts);
        s.found
    }
}
