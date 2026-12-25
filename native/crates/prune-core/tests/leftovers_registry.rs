//! The registry search: the behavioural cases of `registryLeftovers.test.js`,
//! `.script`, `.machine`, `.shared`, `.pathCaches` and `.modes`, planted
//! under one throwaway key (`HKCU\Software\PruneTest-<hex>`) that a test
//! `RegistryRoots` points every pass at; the 3.x cases that only read the
//! text of the PowerShell script become `every_root_list_is_3x`. Two
//! read-only cases run against the real registry.
#![cfg(windows)]

use prune_core::leftovers::model::RegistryItem;
use prune_core::leftovers::pattern::Pattern;
use prune_core::leftovers::registry::{
    RawRegistryHit, RegistryRoots, RegistryScanOptions, is_protected_key, normalize_registry_items,
    scan_registry_anchor, scan_registry_leftovers,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_BINARY, REG_DWORD, REG_MULTI_SZ, REG_OPTION_NON_VOLATILE, REG_SZ,
    REG_VALUE_TYPE, RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegSetValueExW,
};
use windows::core::HSTRING;

// ---------------------------------------------------------------- fixture

struct Fixture {
    sub: String,
}

impl Fixture {
    fn new(tag: &str) -> Fixture {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        Fixture { sub: format!(r"Software\PruneTest-{tag}-{:x}", nanos ^ u128::from(std::process::id())) }
    }
    fn ps(&self, rel: &str) -> String {
        format!(r"HKCU:\{}\{rel}", self.sub)
    }
    fn key(&self, rel: &str) {
        self.set(rel, None, REG_SZ, None);
    }
    fn sz(&self, rel: &str, name: &str, data: &str) {
        self.set(rel, Some(name), REG_SZ, Some(wide(data)));
    }
    fn default_sz(&self, rel: &str, data: &str) {
        self.set(rel, Some(""), REG_SZ, Some(wide(data)));
    }
    fn multi(&self, rel: &str, name: &str, items: &[&str]) {
        let mut bytes: Vec<u8> = Vec::new();
        for item in items {
            bytes.extend(wide(item));
        }
        bytes.extend([0, 0]);
        self.set(rel, Some(name), REG_MULTI_SZ, Some(bytes));
    }
    fn binary(&self, rel: &str, name: &str) {
        self.set(rel, Some(name), REG_BINARY, Some(vec![0]));
    }
    fn dword(&self, rel: &str, name: &str) {
        self.set(rel, Some(name), REG_DWORD, Some(1u32.to_le_bytes().to_vec()));
    }
    fn set(&self, rel: &str, name: Option<&str>, kind: REG_VALUE_TYPE, data: Option<Vec<u8>>) {
        let path = format!(r"{}\{rel}", self.sub);
        let mut h = HKEY::default();
        // SAFETY: valid strings and an out handle that is closed below.
        unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                &HSTRING::from(path),
                None,
                None,
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                None,
                &mut h,
                None,
            )
            .ok()
            .unwrap();
            if let (Some(name), Some(data)) = (name, data) {
                RegSetValueExW(h, &HSTRING::from(name), None, kind, Some(&data)).ok().unwrap();
            }
            let _ = RegCloseKey(h);
        }
    }
    fn roots(&self) -> RegistryRoots {
        let one = |rel: &str| vec![self.ps(rel)];
        RegistryRoots {
            software: one("SW"),
            classes: one("CLS"),
            clsid: one("CLSID"),
            registered_applications: one("RA"),
            uninstall: one("UN"),
            app_paths: one("AP"),
            run: one("RUN"),
            shared_dlls: one("SD"),
            firewall: one("FW"),
            msconfig: one("MSC"),
            event_log: one("EVT"),
            ufh: one("UFH"),
            mui_cache: one("MUI"),
            app_compat: one("LAYERS"),
            user_assist: one("UA"),
            audio_policy: one("PS"),
            installer_folders: one("IF"),
            tracing: one("TR"),
            radar: one("RADAR"),
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        // SAFETY: a valid string; deletes only this test's own key.
        unsafe {
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(self.sub.as_str()));
            let _ =
                windows::Win32::System::Registry::RegDeleteKeyW(HKEY_CURRENT_USER, &HSTRING::from(self.sub.as_str()));
        }
    }
}

fn wide(text: &str) -> Vec<u8> {
    text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

fn opts(f: &Fixture, advanced: bool, anchors: &[&str]) -> RegistryScanOptions {
    RegistryScanOptions {
        advanced,
        extra: None,
        anchor_dirs: anchors.iter().map(|a| (*a).to_owned()).collect(),
        roots: f.roots(),
        known_folders: vec![(
            "{F1B32785-6FBA-4FCF-9D55-7B8E7F157091}".to_owned(),
            std::env::var("LOCALAPPDATA").unwrap(),
        )],
    }
}

fn under<'a>(items: &'a [RegistryItem], f: &Fixture, rel: &str) -> Vec<&'a RegistryItem> {
    let needle = format!(r"{}\{rel}", f.sub).to_uppercase();
    items.iter().filter(|i| i.path.to_uppercase().contains(&needle)).collect()
}
fn leaves(items: &[&RegistryItem]) -> Vec<String> {
    let mut v: Vec<String> = items
        .iter()
        .map(|i| {
            let leaf = i.path.rsplit('\\').next().unwrap().to_owned();
            match &i.value_name {
                Some(v) => format!("{leaf} :: {v}"),
                None => leaf,
            }
        })
        .collect();
    v.sort();
    v
}
fn rot13(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'a'..='z' => (((c as u8 - b'a' + 13) % 26) + b'a') as char,
            'A'..='Z' => (((c as u8 - b'A' + 13) % 26) + b'A') as char,
            _ => c,
        })
        .collect()
}

// ------------------------------------------------------------- normalize

fn hit(path: &str, value: Option<&str>) -> RawRegistryHit {
    RawRegistryHit { path: path.into(), value_name: value.map(Into::into), ..RawRegistryHit::default() }
}

#[test]
fn protects_anything_too_shallow_to_belong_to_one_program() {
    assert!(is_protected_key(r"HKLM:\Software"));
    assert!(is_protected_key("HKCU"));
    assert!(!is_protected_key(r"HKCU:\Software\Acme"));
}

#[test]
fn keeps_one_entry_per_key_and_drops_case_differing_duplicates() {
    let items = normalize_registry_items(vec![
        hit(r"HKCU:\Software\Acme", None),
        hit(r"HKEY_CURRENT_USER\SOFTWARE\ACME", None),
    ]);
    assert_eq!(items.len(), 1);
}

#[test]
fn keeps_a_value_entry_separate_from_its_own_key() {
    let items =
        normalize_registry_items(vec![hit(r"HKCU:\Software\Acme", None), hit(r"HKCU:\Software\Acme", Some("Startup"))]);
    assert_eq!(items.len(), 2);
}

#[test]
fn drops_a_protected_key_but_keeps_a_value_living_under_it() {
    let run = r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Run";
    let items = normalize_registry_items(vec![hit(run, None), hit(run, Some("Acme"))]);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].value_name.as_deref(), Some("Acme"));
}

#[test]
fn carries_the_uninstall_entry_marker_through() {
    let items = normalize_registry_items(vec![RawRegistryHit {
        is_uninstall_entry: true,
        ..hit(r"HKCU:\Software\Acme", None)
    }]);
    assert!(items[0].is_uninstall_entry);
}

#[test]
fn drops_the_fields_that_say_nothing() {
    let items = normalize_registry_items(vec![RawRegistryHit {
        text: Some("   ".into()),
        label: Some("Run".into()),
        ..hit(r"HKCU:\Software\Acme", Some("Run"))
    }]);
    assert_eq!(items[0].text, None);
    assert_eq!(items[0].value_label, None);
}

#[test]
fn drops_entries_with_no_path_and_copes_with_no_input() {
    assert!(normalize_registry_items(vec![hit("  ", None)]).is_empty());
    assert!(normalize_registry_items(Vec::new()).is_empty());
}

#[test]
fn the_anchored_entry_survives_a_duplicate_reached_by_name() {
    let items = normalize_registry_items(vec![
        hit(r"HKCU:\Software\Acme", None),
        RawRegistryHit { anchored: true, ..hit(r"HKEY_CURRENT_USER\Software\Acme", None) },
    ]);
    assert_eq!(items.len(), 1);
    assert!(items[0].anchored);
    assert_eq!(items[0].path, r"HKEY_CURRENT_USER\Software\Acme");
}

#[test]
fn never_offers_the_containers_themselves_or_services_as_a_whole() {
    for key in [
        r"HKLM:\System\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules",
        r"HKLM:\Software\Microsoft\Shared Tools\MSConfig\startupreg",
        r"HKLM:\System\CurrentControlSet\Services\EventLog\Application",
        r"HKLM:\System\CurrentControlSet\Services",
        r"HKLM:\System\CurrentControlSet\Services\EventLog",
        r"HKLM:\Software\Classes\CLSID",
        r"HKLM:\Software\Microsoft\Windows\CurrentVersion\SharedDLLs",
        r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Policies\Explorer\Run",
        r"HKLM:\Software\Microsoft\Windows\CurrentVersion\RunServices",
        r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion",
    ] {
        assert!(is_protected_key(key), "{key}");
    }
}

#[test]
fn every_root_list_is_3x() {
    let r = RegistryRoots::system();
    assert_eq!(r.software, [r"HKCU:\Software", r"HKLM:\Software", r"HKLM:\Software\WOW6432Node"]);
    assert_eq!(r.classes, [r"HKCU:\Software\Classes", r"HKLM:\Software\Classes"]);
    assert_eq!(
        r.clsid,
        [r"HKCU:\Software\Classes\CLSID", r"HKLM:\Software\Classes\CLSID", r"HKLM:\Software\Classes\WOW6432Node\CLSID"]
    );
    assert_eq!(
        r.registered_applications,
        [
            r"HKCU:\Software\RegisteredApplications",
            r"HKLM:\Software\RegisteredApplications",
            r"HKLM:\Software\WOW6432Node\RegisteredApplications"
        ]
    );
    assert_eq!(
        r.uninstall,
        [
            r"HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall",
            r"HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
            r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall"
        ]
    );
    assert_eq!(
        r.app_paths,
        [
            r"HKLM:\Software\Microsoft\Windows\CurrentVersion\App Paths",
            r"HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\App Paths"
        ]
    );
    assert_eq!(r.run.len(), 12);
    assert_eq!(r.run[0], r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Run");
    assert_eq!(r.run[11], r"HKLM:\Software\Microsoft\Windows\CurrentVersion\RunServicesOnce");
    assert_eq!(
        r.shared_dlls,
        [
            r"HKLM:\Software\Microsoft\Windows\CurrentVersion\SharedDLLs",
            r"HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\SharedDLLs"
        ]
    );
    assert_eq!(
        r.firewall,
        [r"HKLM:\System\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules"]
    );
    assert_eq!(r.msconfig, [r"HKLM:\Software\Microsoft\Shared Tools\MSConfig\startupreg"]);
    assert_eq!(r.event_log, [r"HKLM:\System\CurrentControlSet\Services\EventLog\Application"]);
    assert_eq!(r.ufh, [r"HKCU:\Software\Microsoft\Windows\CurrentVersion\UFH\SHC"]);
    assert_eq!(r.mui_cache, [r"HKCU:\Software\Classes\Local Settings\Software\Microsoft\Windows\Shell\MuiCache"]);
    assert_eq!(r.app_compat.len(), 3);
    assert_eq!(r.user_assist, [r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\UserAssist"]);
    assert_eq!(
        r.audio_policy,
        [r"HKCU:\Software\Microsoft\Internet Explorer\LowRegistry\Audio\PolicyConfig\PropertyStore"]
    );
    assert_eq!(r.installer_folders, [r"HKLM:\Software\Microsoft\Windows\CurrentVersion\Installer\Folders"]);
    assert_eq!(r.tracing, [r"HKLM:\Software\Microsoft\Tracing", r"HKLM:\Software\WOW6432Node\Microsoft\Tracing"]);
    assert_eq!(r.radar, [r"HKLM:\Software\Microsoft\RADAR\HeapLeakDetection\DiagnosedApplications"]);
}

// ---------------------------------------------------------- planted scans

const MARK: &str = "PruneScanFixture9137";

#[test]
fn finds_every_shape_of_leftover_it_plants() {
    let f = Fixture::new("shapes");
    f.key(&format!(r"SW\{MARK}"));
    f.key(&format!(r"SW\PruneVendorFixture\{MARK}"));
    f.sz(&format!(r"UN\{{{MARK}}}"), "DisplayName", MARK);
    f.sz("RUN", MARK, r"C:\nowhere\fixture.exe");
    f.sz("RUN", "PruneFixtureByCommand", &format!(r"C:\nowhere\{MARK}.exe"));
    let g = scan_registry_leftovers(MARK, "", &opts(&f, false, &[]));
    assert!(g.ok);
    let items = g.items;
    assert_eq!(under(&items, &f, &format!(r"SW\{MARK}")).len(), 1);
    assert_eq!(under(&items, &f, &format!(r"SW\PruneVendorFixture\{MARK}")).len(), 1);
    let uninstall = under(&items, &f, "UN");
    assert_eq!(uninstall.len(), 1);
    assert!(uninstall[0].is_uninstall_entry);
    let mut values: Vec<String> = items.iter().filter_map(|i| i.value_name.clone()).collect();
    values.sort();
    assert_eq!(values, vec!["PruneFixtureByCommand".to_owned(), MARK.to_owned()]);
}

#[test]
fn does_not_walk_wow6432node_or_classes_twice() {
    let f = Fixture::new("twice");
    f.key(&format!(r"SW\Classes\{MARK}"));
    f.key(&format!(r"SW\WOW6432Node\{MARK}"));
    f.key(&format!(r"SW\Other\{MARK}"));
    let items = scan_registry_leftovers(MARK, "", &opts(&f, false, &[])).items;
    assert_eq!(leaves(&under(&items, &f, "SW")), vec![MARK.to_owned()]);
}

#[test]
fn finds_an_entry_that_only_the_programs_folder_gives_away_and_not_its_sibling() {
    let f = Fixture::new("anchor");
    let dir = r"C:\PruneAnchorFixture9137";
    f.sz(r"UN\PruneAnchorUninstall9137", "DisplayName", "Totally Unrelated Name");
    f.sz(r"UN\PruneAnchorUninstall9137", "InstallLocation", dir);
    f.sz(r"UN\PruneAnchorSibling9137", "DisplayName", "Another Unrelated Name");
    f.sz(r"UN\PruneAnchorSibling9137", "InstallLocation", r"C:\PruneAnchorFixture9137Other");
    f.sz("RUN", "PruneAnchorRun9137", &format!(r#""{dir}\bin\tray.exe" --minimized"#));
    f.sz("RUN", "PruneAnchorRunSibling9137", r"C:\PruneAnchorFixture9137Other\tray.exe");
    let items = scan_registry_leftovers("", "", &opts(&f, false, &[dir])).items;
    let uninstall = under(&items, &f, "UN");
    assert_eq!(leaves(&uninstall), vec!["PruneAnchorUninstall9137".to_owned()]);
    assert!(uninstall[0].anchored && uninstall[0].is_uninstall_entry);
    let run = under(&items, &f, "RUN");
    assert_eq!(run.iter().filter_map(|i| i.value_name.clone()).collect::<Vec<_>>(), vec!["PruneAnchorRun9137"]);
    assert!(run[0].anchored);
}

#[test]
fn finds_nothing_with_no_name_and_no_folders() {
    let f = Fixture::new("none");
    f.key(&format!(r"SW\{MARK}"));
    let g = scan_registry_leftovers("", "  ", &opts(&f, false, &[]));
    assert!(g.ok && g.items.is_empty());
}

#[test]
fn finds_every_cache_entry_that_points_into_the_programs_folder_and_none_that_do_not() {
    let f = Fixture::new("caches");
    let app = r"C:\PruneFixtureApps\Zephyr";
    let other = r"C:\PruneFixtureApps\Unrelated";
    let local_app = format!(r"{}\PruneFixtureZephyr", std::env::var("LOCALAPPDATA").unwrap());
    let guid = "{F1B32785-6FBA-4FCF-9D55-7B8E7F157091}";
    f.multi("UFH", "0", &[r"C:\ProgramData\Start Menu\Zephyr.lnk", &format!(r"{app}\zephyr.exe")]);
    f.multi("UFH", "1", &[r"C:\ProgramData\Start Menu\Other.lnk", &format!(r"{other}\other.exe")]);
    f.sz("MUI", &format!(r"{app}\zephyr.exe.FriendlyAppName"), "Zephyr");
    f.sz("MUI", &format!(r"{other}\other.exe.FriendlyAppName"), "Other");
    f.sz("LAYERS", &format!(r"{app}\zephyr.exe"), "~ RUNASADMIN");
    f.binary(r"UA\{GUIDA}\Count", &rot13(&format!(r"{app}\zephyr.exe")));
    f.binary(r"UA\{GUIDA}\Count", &rot13(&format!(r"{guid}\PruneFixtureZephyr\zephyr.exe")));
    f.binary(r"UA\{GUIDA}\Count", &rot13(&format!(r"{other}\other.exe")));
    f.default_sz(r"PS\a1", r"\Device\HarddiskVolume3\PruneFixtureApps\Zephyr\zephyr.exe%b{0000}");
    f.default_sz(r"PS\b2", r"\Device\HarddiskVolume3\PruneFixtureApps\Unrelated\other.exe%b{0000}");
    f.sz("IF", &format!(r"{app}\"), "");
    f.key(r"TR\Zephyr_RASAPI32");
    f.key(r"TR\Other_RASAPI32");
    f.key(r"RADAR\Zephyr.exe");

    let items = scan_registry_leftovers("Zephyr", "", &opts(&f, false, &[app, &local_app])).items;
    let mut found: Vec<String> = items
        .iter()
        .filter(|i| !i.path.to_uppercase().contains(&format!(r"{}\SW", f.sub).to_uppercase()))
        .map(|i| {
            let leaf = i.path.rsplit('\\').next().unwrap();
            match &i.value_name {
                Some(v) => format!("{leaf} :: {v}"),
                None => leaf.to_owned(),
            }
        })
        .collect();
    found.sort();
    let mut want = vec![
        format!(r"IF :: {app}\"),
        format!(r"LAYERS :: {app}\zephyr.exe"),
        format!(r"MUI :: {app}\zephyr.exe.FriendlyAppName"),
        format!(r"Count :: {}", rot13(&format!(r"{app}\zephyr.exe"))),
        format!(r"Count :: {}", rot13(&format!(r"{guid}\PruneFixtureZephyr\zephyr.exe"))),
        "UFH :: 0".to_owned(),
        "a1".to_owned(),
    ];
    want.sort();
    assert_eq!(found, want);
    assert!(items.iter().all(|i| i.anchored));
    let mut labels: Vec<String> =
        items.iter().filter(|i| i.path.ends_with("Count")).filter_map(|i| i.value_label.clone()).collect();
    labels.sort();
    let mut want_labels = vec![format!(r"{app}\zephyr.exe"), format!(r"{local_app}\zephyr.exe")];
    want_labels.sort();
    assert_eq!(labels, want_labels);
}

#[test]
fn advanced_also_finds_the_per_executable_keys_named_for_the_program() {
    let f = Fixture::new("caches-adv");
    f.key(r"TR\Zephyr_RASAPI32");
    f.key(r"TR\Other_RASAPI32");
    f.key(r"RADAR\Zephyr.exe");
    let items = scan_registry_leftovers("Zephyr", "", &opts(&f, true, &[r"C:\PruneFixtureApps\Zephyr"])).items;
    let found = leaves(&items.iter().collect::<Vec<_>>());
    assert!(found.contains(&"Zephyr_RASAPI32".to_owned()));
    assert!(found.contains(&"Zephyr.exe".to_owned()));
    assert!(!found.contains(&"Other_RASAPI32".to_owned()));
}

const MMARK: &str = "PruneMachineFixture5521";

fn machine_fixture(f: &Fixture, present: &str) {
    let own = format!(r"C:\nowhere\{MMARK}");
    let rule =
        |app: &str, name: &str| format!("v2.31|Action=Allow|Active=TRUE|Dir=In|Protocol=6|App={app}|Name={name}|");
    f.sz("FW", "{A-anchored}", &rule(&format!(r"{own}\app.exe"), "Some app"));
    f.sz("FW", "{B-name-gone}", &rule(r"C:\nowhere\elsewhere\y.exe", &format!("{MMARK} helper")));
    f.sz("FW", "{C-name-present}", &rule(present, &format!("{MMARK} present")));
    f.sz("FW", "{D-unrelated}", &rule(r"C:\nowhere\unrelated\z.exe", "Unrelated"));
    f.sz(&format!(r"MSC\{MMARK} entry"), "command", r"C:\nowhere\named\run.exe");
    f.sz(r"MSC\SomethingElse", "command", &format!(r"{own}\run.exe"));
    f.sz(r"MSC\Unrelated", "command", r"C:\nowhere\unrelated\run.exe");
    f.sz(&format!(r"EVT\{MMARK}Stale"), "EventMessageFile", r"C:\nowhere\gone\msg.dll");
    f.sz(&format!(r"EVT\{MMARK}Live"), "EventMessageFile", present);
    f.sz(r"EVT\InOwnFolder", "EventMessageFile", &format!(r"{own}\msg.dll"));
    f.sz(r"EVT\Unrelated", "EventMessageFile", r"C:\nowhere\unrelated\msg.dll");
}

fn present_file(tag: &str) -> String {
    let p = std::env::temp_dir().join(format!("{MMARK}-{tag}-present.exe"));
    std::fs::write(&p, "x").unwrap();
    p.display().to_string()
}

fn values_of(items: &[RegistryItem], f: &Fixture, rel: &str) -> Vec<String> {
    let mut v: Vec<String> = under(items, f, rel).iter().filter_map(|i| i.value_name.clone()).collect();
    v.sort();
    v
}
fn keys_of(items: &[RegistryItem], f: &Fixture, rel: &str) -> Vec<String> {
    let mut v: Vec<String> = under(items, f, rel)
        .iter()
        .filter(|i| i.value_name.is_none())
        .map(|i| i.path.rsplit('\\').next().unwrap().to_owned())
        .collect();
    v.sort();
    v
}

#[test]
fn firewall_msconfig_and_event_log_by_mode() {
    let f = Fixture::new("machine");
    let present = present_file("m");
    machine_fixture(&f, &present);
    let anchors = [format!(r"C:\nowhere\{MMARK}")];
    let anchor_refs: Vec<&str> = anchors.iter().map(String::as_str).collect();

    let moderate = scan_registry_leftovers(MMARK, "", &opts(&f, false, &anchor_refs)).items;
    // a rule whose program is in the program's own folder, in every mode
    assert_eq!(values_of(&moderate, &f, "FW"), vec!["{A-anchored}"]);
    assert!(moderate.iter().find(|i| i.value_name.as_deref() == Some("{A-anchored}")).unwrap().anchored);
    // msconfig records: the whole subkey, by name or by a command in the folder
    assert_eq!(keys_of(&moderate, &f, "MSC"), vec![format!("{MMARK} entry"), "SomethingElse".to_owned()]);
    // event log sources are left alone outside Advanced
    assert!(keys_of(&moderate, &f, "EVT").is_empty());

    let advanced = scan_registry_leftovers(MMARK, "", &opts(&f, true, &anchor_refs)).items;
    // the by-name rule only in Advanced, and only when its program is gone
    assert_eq!(values_of(&advanced, &f, "FW"), vec!["{A-anchored}", "{B-name-gone}"]);
    // a stale source by name, and one whose message file is in the folder
    assert_eq!(keys_of(&advanced, &f, "EVT"), vec!["InOwnFolder".to_owned(), format!("{MMARK}Stale")]);
    let _ = std::fs::remove_file(present);
}

const SMARK: &str = "PruneSharedFixture4471";

#[test]
fn shared_dll_counts() {
    let f = Fixture::new("shared");
    let gone = format!(r"C:\nowhere\{SMARK}\gone.dll");
    let present = present_file("shared");
    let unrelated = r"C:\nowhere\SomethingElse\other.dll";
    for name in [gone.as_str(), present.as_str(), unrelated] {
        f.dword("SD", name);
    }
    let named = scan_registry_leftovers(SMARK, "", &opts(&f, false, &[])).items;
    let names = values_of(&named, &f, "SD");
    // a count for a file that is gone is offered, one value at a time
    assert!(names.contains(&gone));
    // a count for a file still on disk is left alone
    assert!(!names.iter().any(|n| n.contains("present")));
    // a count that does not match the program is never offered
    assert!(!names.contains(&unrelated.to_owned()));
    // a count under the program's own folder is anchored, whether or not the file exists
    let anchored = scan_registry_leftovers("", "", &opts(&f, false, &[&format!(r"C:\nowhere\{SMARK}")])).items;
    let hit = anchored.iter().find(|i| i.value_name.as_deref() == Some(gone.as_str())).unwrap();
    assert!(hit.anchored);
    let _ = std::fs::remove_file(present);
}

#[test]
fn advanced_goes_a_level_deeper_without_entering_microsoft_or_policies() {
    let f = Fixture::new("deeper");
    f.key(&format!(r"SW\Vendor\Product\{MARK}"));
    f.key(&format!(r"SW\Microsoft\Product\{MARK}"));
    f.key(&format!(r"SW\Policies\Product\{MARK}"));
    let moderate = scan_registry_leftovers(MARK, "", &opts(&f, false, &[])).items;
    assert!(under(&moderate, &f, "SW").is_empty());
    let advanced = scan_registry_leftovers(MARK, "", &opts(&f, true, &[])).items;
    let found: Vec<String> = under(&advanced, &f, "SW").iter().map(|i| i.path.clone()).collect();
    assert_eq!(found.len(), 1);
    assert!(found[0].contains(r"\Vendor\Product\"));
}

#[test]
fn advanced_com_registrations_and_registered_applications() {
    let f = Fixture::new("com");
    f.default_sz(r"CLSID\{11111111-1111-1111-1111-111111111111}", &format!("{MARK} Shell Extension"));
    f.default_sz(r"CLSID\{22222222-2222-2222-2222-222222222222}", "Something");
    f.default_sz(r"CLSID\{22222222-2222-2222-2222-222222222222}\InprocServer32", r"C:\PruneComFixture\ext.dll");
    f.default_sz(r"CLSID\{33333333-3333-3333-3333-333333333333}", "Unrelated");
    f.sz("RA", MARK, r"Software\Acme\Capabilities");
    f.sz("RA", "Other", r"Software\Other\Capabilities");
    let moderate = scan_registry_leftovers(MARK, "", &opts(&f, false, &[r"C:\PruneComFixture"])).items;
    assert!(under(&moderate, &f, "CLSID").is_empty());
    let advanced = scan_registry_leftovers(MARK, "", &opts(&f, true, &[r"C:\PruneComFixture"])).items;
    let com = under(&advanced, &f, "CLSID");
    assert_eq!(leaves(&com), vec!["{11111111-1111-1111-1111-111111111111}", "{22222222-2222-2222-2222-222222222222}"]);
    assert!(com.iter().find(|i| i.path.contains("2222")).unwrap().anchored);
    assert_eq!(values_of(&advanced, &f, "RA"), vec![MARK]);
}

#[test]
fn advanced_tokens_widen_the_sweep() {
    let f = Fixture::new("tokens");
    f.key(r"SW\Zephyrine");
    f.key(r"SW\Zephyr");
    let mut o = opts(&f, true, &[]);
    o.extra = Pattern::tokens(&["zephyr".to_owned()]);
    let items = scan_registry_leftovers("Acme Photo", "", &o).items;
    assert_eq!(leaves(&under(&items, &f, "SW")), vec!["Zephyr"]);
}

// ------------------------------------------------------------ the anchor

#[test]
fn reports_the_programs_own_key_when_it_is_still_there() {
    let f = Fixture::new("own");
    f.key(r"UN\Acme");
    let g = scan_registry_anchor(Some(&f.ps(r"UN\Acme")));
    assert_eq!(g.items.len(), 1);
    assert!(g.items[0].is_uninstall_entry);
    assert!(g.items[0].path.starts_with(r"HKEY_CURRENT_USER\"));
}

#[test]
fn is_empty_when_the_key_is_gone_or_not_a_user_hive_path() {
    let f = Fixture::new("gone");
    assert!(scan_registry_anchor(Some(&f.ps(r"UN\Gone"))).items.is_empty());
    assert!(scan_registry_anchor(Some(r"HKEY_USERS\S-1-5-18\Software\X")).items.is_empty());
    assert!(scan_registry_anchor(None).items.is_empty());
}

#[test]
fn an_apostrophe_in_a_key_name_is_just_text() {
    let f = Fixture::new("quote");
    f.key(r"UN\Baldur's Gate 3");
    assert_eq!(scan_registry_anchor(Some(&f.ps(r"UN\Baldur's Gate 3"))).items.len(), 1);
}

#[test]
fn still_refuses_a_protected_key_whatever_it_was_asked_for() {
    assert!(scan_registry_anchor(Some(r"HKLM:\Software\Microsoft")).items.is_empty());
}

// ----------------------------------------------------- the real registry

#[test]
fn never_offers_a_key_that_belongs_to_windows_rather_than_to_a_program() {
    let o = RegistryScanOptions { roots: RegistryRoots::system(), ..opts(&Fixture::new("ro"), false, &[]) };
    let items = scan_registry_leftovers("Microsoft", "", &o).items;
    let keys: Vec<String> = items.iter().filter(|i| i.value_name.is_none()).map(|i| i.path.to_uppercase()).collect();
    for forbidden in [
        r"HKEY_LOCAL_MACHINE\SOFTWARE\MICROSOFT",
        r"HKEY_CURRENT_USER\SOFTWARE\MICROSOFT",
        r"HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432NODE\MICROSOFT",
        r"HKEY_LOCAL_MACHINE\SOFTWARE\MICROSOFT\WINDOWS",
        r"HKEY_LOCAL_MACHINE\SOFTWARE\MICROSOFT\WINDOWS NT",
    ] {
        assert!(!keys.contains(&forbidden.to_owned()), "{forbidden}");
    }
    assert!(!items.is_empty());
}

#[test]
fn finds_nothing_at_all_for_a_program_that_was_never_installed() {
    let o = RegistryScanOptions { roots: RegistryRoots::system(), ..opts(&Fixture::new("ro2"), false, &[]) };
    let g = scan_registry_leftovers("Zzq-No-Such-Program-4471", "", &o);
    assert!(g.ok);
    assert!(g.items.is_empty(), "{:?}", g.items);
}

// ------------------------------------------- file-type classes (2026-12-21)

#[test]
fn windows_own_file_type_classes_are_never_offered_in_either_hive() {
    for name in ["file", "Folder", "Directory", "Drive", "*", "AllFilesystemObjects", "exefile", "lnkfile"] {
        for hive in ["HKEY_LOCAL_MACHINE", "HKEY_CURRENT_USER"] {
            let key = format!(r"{hive}\SOFTWARE\Classes\{name}");
            assert!(is_protected_key(&key), "{key}");
        }
    }
    // A ProgID that belongs to one program is still its own.
    assert!(!is_protected_key(r"HKEY_LOCAL_MACHINE\SOFTWARE\Classes\FileConverterExtension.FileConverterExtension"));
}

#[test]
fn the_classes_hive_is_searched_by_name_and_publisher_never_by_single_words() {
    let f = Fixture::new("classes");
    f.key(r"CLS\FileConverterExtension.FileConverterExtension");
    f.key(r"CLS\FileConverter");
    f.key(r"CLS\chm.file");
    f.key(r"CLS\Python.File");
    f.key(r"CLS\file");
    f.key(r"SW\FileConverter_Vendor");
    let mut o = opts(&f, true, &[]);
    // The words an Advanced scan would add; "file" is one a program could still carry.
    o.extra = Pattern::tokens(&["file".to_owned()]);
    let items = scan_registry_leftovers("File Converter", "Adrien Allard", &o).items;
    let classes = leaves(&under(&items, &f, "CLS"));
    assert_eq!(classes, vec!["FileConverter".to_owned(), "FileConverterExtension.FileConverterExtension".to_owned()]);
    // Elsewhere the program's own spaceless name is found, and a word still counts.
    assert_eq!(leaves(&under(&items, &f, "SW")), vec!["FileConverter_Vendor".to_owned()]);
}

#[test]
fn a_single_word_still_finds_what_it_always_did_outside_classes() {
    let f = Fixture::new("word");
    f.key(r"SW\file");
    f.key(r"CLS\file");
    let mut o = opts(&f, true, &[]);
    o.extra = Pattern::tokens(&["file".to_owned()]);
    let items = scan_registry_leftovers("Zzzz Unrelated", "Nobody", &o).items;
    assert_eq!(leaves(&under(&items, &f, "SW")), vec!["file".to_owned()]);
    assert!(under(&items, &f, "CLS").is_empty());
}

// ----------------------------------------------- COM classes (2026-12-25)

/// Removing a printer tool offered Windows' own printing classes, because
/// their labels hold the word "Printer", and two of them were removed.
#[test]
fn com_classes_and_registered_applications_are_searched_by_the_programs_own_name() {
    let f = Fixture::new("comwords");
    f.default_sz(r"CLSID\{AAAAAAAA-0000-0000-0000-000000000001}", "Printer Extension Manager Class");
    f.default_sz(r"CLSID\{AAAAAAAA-0000-0000-0000-000000000002}", "Something");
    f.default_sz(r"CLSID\{AAAAAAAA-0000-0000-0000-000000000002}\InprocServer32", r"D:\Elsewhere\printer\x.dll");
    f.default_sz(r"CLSID\{AAAAAAAA-0000-0000-0000-000000000003}", "Nimbus Printer Assistant Preview");
    let mut o = opts(&f, true, &[]);
    o.extra = Pattern::tokens(&["nimbus".to_owned(), "printer".to_owned(), "assistant".to_owned()]);
    f.default_sz(r"CLSID\{AAAAAAAA-0000-0000-0000-000000000004}", "Nimbus Html Window");
    f.sz("RA", "Nimbus Mail", r"Software\Clients\Mail");
    f.sz("RA", "Other", r"Software\Nimbus\Windows\Capabilities");
    f.sz("RA", "Viewer", r"Software\Nimbus\Nimbus Printer Assistant\Capabilities");
    let items = scan_registry_leftovers("Nimbus Printer Assistant", "Nimbus", &o).items;
    assert_eq!(leaves(&under(&items, &f, "CLSID")), vec!["{AAAAAAAA-0000-0000-0000-000000000003}"]);
    assert_eq!(values_of(&items, &f, "RA"), vec!["Viewer"]);
}

#[test]
fn a_com_class_that_windows_itself_loads_is_marked_as_windows() {
    let f = Fixture::new("comwin");
    let windows = std::env::var("SystemRoot").unwrap();
    let class = |n: u32, server: &str| {
        let key = format!(r"CLSID\{{BBBBBBBB-0000-0000-0000-{n:012}}}");
        f.default_sz(&key, &format!("{MARK} class"));
        if !server.is_empty() {
            f.default_sz(&format!(r"{key}\InprocServer32"), server);
        }
        key
    };
    class(1, &format!(r"{windows}\System32\spool\drivers\x64\3\PrintConfig.dll"));
    class(2, r"%SystemRoot%\system32\PrinterServicesAdapter.dll");
    class(3, "shell32.dll");
    class(4, &format!(r#""{windows}\System32\some.exe" /Embedding"#));
    // .NET is loaded by the same Windows file for everybody's classes: the
    // assembly it names says whose they are.
    class(5, "mscoree.dll");
    let framework = class(6, &format!(r"{windows}\System32\mscoree.dll"));
    f.sz(
        &format!(r"{framework}\InprocServer32"),
        "Assembly",
        "System.Drawing, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b03f5f7f11d50a3a",
    );
    class(7, r"D:\Nimbus\nimbus.dll");
    class(8, "");
    // A sync client's sidebar folder: its own, served by Windows.
    let pinned = class(9, r"%SYSTEMROOT%\system32\shell32.dll");
    f.sz(&pinned, "System.IsPinnedToNamespaceTree", "1");
    let items = scan_registry_leftovers(MARK, "", &opts(&f, true, &[])).items;
    let mut of_windows: Vec<(char, bool)> = under(&items, &f, "CLSID")
        .iter()
        .map(|i| (i.path.trim_end_matches('}').chars().next_back().unwrap(), i.of_windows))
        .collect();
    of_windows.sort();
    let want = [
        ('1', true),
        ('2', true),
        ('3', true),
        ('4', true),
        ('5', false),
        ('6', true),
        ('7', false),
        ('8', false),
        ('9', false),
    ];
    assert_eq!(of_windows, want);
}

#[test]
fn a_single_word_inside_a_vendors_key_counts_only_where_the_vendor_is_the_programs() {
    let f = Fixture::new("undervendor");
    f.key(r"SW\Microsoft\Device Framework");
    f.key(r"SW\Microsoft\Nimbus Device Support");
    f.key(r"SW\ODBC\Drivers\Nimbus Device Driver");
    f.key(r"SW\Elsewhere\Device Store");
    f.key(r"SW\Elsewhere\Games\Device Pack");
    f.key(r"SW\Nimbus\Device Cache");
    f.key(r"SW\Nimbus\Shared\Device Logs");
    let mut o = opts(&f, true, &[]);
    o.extra = Pattern::tokens(&["nimbus".to_owned(), "device".to_owned()]);
    let items = scan_registry_leftovers("Nimbus Device Support", "Nimbus Inc.", &o).items;
    let mut found = leaves(&under(&items, &f, "SW"));
    found.sort();
    assert_eq!(found, vec!["Device Cache", "Device Logs", "Nimbus", "Nimbus Device Support"]);
    // Microsoft leaves its own name off the keys it keeps under its own.
    let g = Fixture::new("undermicrosoft");
    g.key(r"SW\Microsoft\Nimbus Input");
    g.key(r"SW\Microsoft\Input");
    g.key(r"SW\Microsoft\Nimbus InputView");
    let items = scan_registry_leftovers("Microsoft Nimbus Input", "", &opts(&g, true, &[])).items;
    assert_eq!(leaves(&under(&items, &g, "SW")), vec!["Nimbus Input"]);
}

#[test]
fn another_programs_startup_entry_and_windows_own_app_path_are_not_guessed_at() {
    let f = Fixture::new("runwords");
    f.sz("RUN", "Chat", r"C:\Chat\Update.exe --processStart Chat.exe");
    f.sz("RUN", "Nimbus Tray", r"D:\Somewhere\tray.exe");
    f.sz("RUN", "Helper", r"D:\Nimbus Process\helper.exe");
    let windows = std::env::var("SystemRoot").unwrap();
    f.default_sz(r"AP\Process.exe", &format!(r"{windows}\System32\process.exe"));
    f.default_sz(r"AP\Nimbus.exe", r"D:\Somewhere\nimbus.exe");
    let mut o = opts(&f, true, &[]);
    o.extra = Pattern::tokens(&["nimbus".to_owned(), "process".to_owned(), "processstart".to_owned()]);
    let items = scan_registry_leftovers("Nimbus Process", "", &o).items;
    let mut run = values_of(&items, &f, "RUN");
    run.sort();
    assert_eq!(run, vec!["Helper", "Nimbus Tray"]);
    let mut paths: Vec<(bool, String)> = under(&items, &f, "AP")
        .iter()
        .map(|i| (i.of_windows, i.path.rsplit('\\').next().unwrap().to_owned()))
        .collect();
    paths.sort();
    assert_eq!(paths, [(false, "Nimbus.exe".to_owned()), (true, "Process.exe".to_owned())]);
}
