//! The scan's inputs: `leftoverModes.test.js`, `leftoverAnchors.test.js`,
//! `leftoverExclusions.test.js`, and the JSON the result travels as.
use std::fs;

use prune_core::leftovers::anchors::{anchor_directories, virtual_store_mirrors};
use prune_core::leftovers::exclusions::{is_registry_path_excluded, registry_exclusion_pattern, without_excluded};
use prune_core::leftovers::model::*;
use prune_core::leftovers::modes::{advanced_file_roots, normalize_scan_mode};
use prune_core::programs::protection::Env;
use serde_json::{Value, json};

// ---------------------------------------------------------------- modes

#[test]
fn knows_exactly_three_modes_moderate_being_the_default() {
    assert_eq!(ScanMode::default(), ScanMode::Moderate);
    for (text, mode) in [("safe", ScanMode::Safe), ("moderate", ScanMode::Moderate), ("advanced", ScanMode::Advanced)] {
        assert_eq!(serde_json::to_value(mode).unwrap(), json!(text));
    }
}

#[test]
fn keeps_a_valid_mode_and_maps_anything_else_to_moderate() {
    assert_eq!(normalize_scan_mode(&json!("safe")), ScanMode::Safe);
    assert_eq!(normalize_scan_mode(&json!("advanced")), ScanMode::Advanced);
    for bad in [Value::Null, json!(""), json!("ADVANCED"), json!("deep"), json!(3), json!({})] {
        assert_eq!(normalize_scan_mode(&bad), ScanMode::Moderate, "{bad}");
    }
}

fn roots_env() -> Env {
    Env {
        program_files: Some(r"C:\Program Files".into()),
        program_files_x86: Some(r"C:\Program Files (x86)".into()),
        program_data: Some(r"C:\ProgramData".into()),
        app_data: Some(r"C:\Users\me\AppData\Roaming".into()),
        local_app_data: Some(r"C:\Users\me\AppData\Local".into()),
        user_profile: Some(r"C:\Users\me".into()),
        temp: Some(r"C:\Users\me\AppData\Local\Temp".into()),
        public: Some(r"C:\Users\Public".into()),
        ..Env::default()
    }
}

#[test]
fn covers_the_places_an_uninstaller_commonly_leaves_things_in() {
    let paths: Vec<String> = advanced_file_roots(&roots_env()).iter().map(|r| r.path.to_lowercase()).collect();
    for expected in [
        r"c:\program files",
        r"c:\program files (x86)",
        r"c:\programdata",
        r"c:\users\me\appdata\roaming",
        r"c:\users\me\appdata\local",
        r"c:\users\me\appdata\local\programs",
        r"c:\users\me\appdata\locallow",
        r"c:\users\me\appdata\local\temp",
        r"c:\program files\common files",
        r"c:\program files (x86)\common files",
        r"c:\users\me\appdata\roaming\microsoft\windows\start menu\programs",
        r"c:\programdata\microsoft\windows\start menu\programs",
        r"c:\users\me\desktop",
        r"c:\users\public\desktop",
    ] {
        assert!(paths.contains(&expected.to_owned()), "{expected}");
    }
}

#[test]
fn keeps_temp_shallow() {
    let roots = advanced_file_roots(&roots_env());
    let temp = roots.iter().find(|r| r.path == r"C:\Users\me\AppData\Local\Temp").unwrap();
    assert_eq!(temp.depth, 1);
}

#[test]
fn only_matches_shortcuts_inside_the_shortcut_roots() {
    let roots = advanced_file_roots(&roots_env());
    let start = roots.iter().find(|r| r.path.to_lowercase().contains("start menu")).unwrap();
    let roaming = roots.iter().find(|r| r.path == r"C:\Users\me\AppData\Roaming").unwrap();
    assert!(start.shortcuts);
    assert!(!roaming.shortcuts);
}

#[test]
fn also_looks_at_taskbar_pins_and_send_to_for_shortcuts_only() {
    let roots = advanced_file_roots(&roots_env());
    let quick = roots.iter().find(|r| r.path.to_lowercase().ends_with("quick launch")).unwrap();
    let send = roots.iter().find(|r| r.path.to_lowercase().ends_with(r"\sendto")).unwrap();
    assert!(quick.shortcuts && quick.depth >= 3);
    assert!(send.shortcuts && send.depth == 1);
}

#[test]
fn looks_one_level_into_documents_my_games_and_saved_games_as_the_persons_own_data() {
    let roots = advanced_file_roots(&roots_env());
    for tail in ["documents", r"documents\my games", "saved games"] {
        let root = roots.iter().find(|r| r.path.to_lowercase() == format!(r"c:\users\me\{tail}")).unwrap();
        assert!(root.depth == 1 && root.user_data, "{tail}");
    }
    assert_eq!(roots.iter().filter(|r| r.user_data).count(), 3);
}

#[test]
fn skips_a_root_whose_variable_is_not_set() {
    let roots = advanced_file_roots(&Env { program_files: Some(r"C:\Program Files".into()), ..Env::default() });
    assert!(!roots.is_empty());
    assert!(roots.iter().all(|r| !r.path.contains("undefined") && r.path.starts_with(r"C:\")));
}

// -------------------------------------------------------------- anchors

fn a(install: Option<&str>, icon: Option<&str>, uninstall: Option<&str>) -> Anchors {
    Anchors {
        install_location: install.map(Into::into),
        display_icon: icon.map(Into::into),
        uninstall_string: uninstall.map(Into::into),
        registry_key: None,
    }
}

fn host_env() -> Env {
    Env::from_env()
}

#[test]
fn returns_the_install_location_as_the_one_authoritative_folder() {
    assert_eq!(anchor_directories(&a(Some(r"D:\Games\Acme"), None, None), false, &host_env()), vec![r"D:\Games\Acme"]);
}

#[test]
fn drops_a_trailing_separator_and_quotes() {
    assert_eq!(
        anchor_directories(&a(Some(r#""D:\Games\Acme\""#), None, None), false, &host_env()),
        vec![r"D:\Games\Acme"]
    );
}

#[test]
fn ignores_a_missing_blank_or_relative_location() {
    for loc in [None, Some(""), Some("   "), Some("Acme"), Some(r".\Acme"), Some(r"..\Acme")] {
        assert!(anchor_directories(&a(loc, None, None), false, &host_env()).is_empty(), "{loc:?}");
    }
}

#[test]
fn refuses_windows_a_whole_drive_or_the_folder_holding_every_program() {
    for loc in [
        r"C:\Windows",
        r"C:\Windows\System32",
        r"C:\",
        r"D:\",
        "D:",
        r"D:\\",
        r"C:\Program Files",
        r"C:\Program Files (x86)",
        r"C:\ProgramData",
        r"C:\Users",
    ] {
        assert!(anchor_directories(&a(Some(loc), None, None), false, &host_env()).is_empty(), "{loc}");
    }
}

#[test]
fn also_anchors_on_the_folders_of_the_icon_and_uninstaller_deduplicated() {
    let dirs = anchor_directories(
        &a(None, Some(r#""D:\Apps\Acme\acme.exe",0"#), Some(r#""D:\Apps\Acme\unins000.exe" /SILENT"#)),
        false,
        &host_env(),
    );
    assert_eq!(dirs, vec![r"D:\Apps\Acme"]);
}

#[test]
fn adds_a_different_folder_when_the_icon_lives_somewhere_else() {
    let dirs =
        anchor_directories(&a(Some(r"D:\Apps\Acme"), Some(r"D:\Apps\AcmeTools\icon.ico"), None), false, &host_env());
    assert_eq!(dirs, vec![r"D:\Apps\Acme", r"D:\Apps\AcmeTools"]);
}

#[test]
fn gets_nothing_from_a_command_with_no_path_or_in_windows() {
    assert!(anchor_directories(&a(None, None, Some("MsiExec.exe /X{GUID}")), false, &host_env()).is_empty());
    assert!(
        anchor_directories(&a(None, None, Some(r"C:\Windows\System32\msiexec.exe /x {GUID}")), false, &host_env())
            .is_empty()
    );
}

#[test]
fn refuses_a_windows_or_microsoft_component_named_as_the_location() {
    for loc in [r"C:\Program Files\Windows Defender", r"C:\ProgramData\Microsoft", r"C:\Program Files\WindowsApps\X"] {
        assert!(anchor_directories(&a(Some(loc), None, None), false, &host_env()).is_empty(), "{loc}");
    }
}

#[test]
fn copes_with_no_anchors_at_all() {
    assert!(anchor_directories(&Anchors::default(), false, &host_env()).is_empty());
}

#[test]
fn can_keep_only_the_folders_that_still_exist() {
    let base = std::env::temp_dir().join(format!("PruneTest-anchor-{}", std::process::id()));
    let present = base.join("Present");
    fs::create_dir_all(&present).unwrap();
    let p = present.display().to_string();
    assert_eq!(anchor_directories(&a(Some(&p), None, None), true, &host_env()), vec![p.clone()]);
    let gone = base.join("Gone").display().to_string();
    assert!(anchor_directories(&a(Some(&gone), None, None), true, &host_env()).is_empty());
    fs::remove_dir_all(&base).unwrap();
}

fn vs_env() -> Env {
    Env {
        system_drive: Some("C:".into()),
        program_files: Some(r"C:\Program Files".into()),
        program_files_x86: Some(r"C:\Program Files (x86)".into()),
        program_data: Some(r"C:\ProgramData".into()),
        local_app_data: Some(r"C:\Users\me\AppData\Local".into()),
        ..Env::default()
    }
}

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn mirrors_a_folder_under_program_files_or_programdata() {
    assert_eq!(
        virtual_store_mirrors(
            &strings(&[r"C:\Program Files (x86)\Acme", r"C:\Program Files\Zed\bin", r"C:\ProgramData\Acme"]),
            &vs_env()
        ),
        strings(&[
            r"C:\Users\me\AppData\Local\VirtualStore\Program Files (x86)\Acme",
            r"C:\Users\me\AppData\Local\VirtualStore\Program Files\Zed\bin",
            r"C:\Users\me\AppData\Local\VirtualStore\ProgramData\Acme",
        ])
    );
}

#[test]
fn ignores_folders_windows_never_virtualizes() {
    assert!(
        virtual_store_mirrors(
            &strings(&[r"C:\Users\me\AppData\Local\Programs\Acme", r"D:\Program Files\Acme", r"C:\Games\Acme"]),
            &vs_env()
        )
        .is_empty()
    );
}

#[test]
fn never_mirrors_a_root_itself() {
    assert!(virtual_store_mirrors(&strings(&[r"C:\Program Files", r"C:\ProgramData\"]), &vs_env()).is_empty());
}

#[test]
fn returns_nothing_without_local_app_data() {
    let e = Env { local_app_data: None, ..vs_env() };
    assert!(virtual_store_mirrors(&strings(&[r"C:\Program Files\Acme"]), &e).is_empty());
}

// ----------------------------------------------------------- exclusions

fn file(path: &str) -> FileItem {
    FileItem { path: path.into(), ..FileItem::default() }
}
fn key(path: &str, value: Option<&str>) -> RegistryItem {
    RegistryItem { path: path.into(), value_name: value.map(Into::into), ..RegistryItem::default() }
}

fn scan() -> ScanResult {
    ScanResult {
        mode: ScanMode::Moderate,
        files: Group::of(vec![file(r"D:\Keep\a.dll"), file(r"D:\Keeper\b.dll"), file(r"C:\Other\c.dll")]),
        registry_keys: Group::of(vec![
            key(r"HKEY_CURRENT_USER\Software\Vendor", None),
            key(r"HKEY_CURRENT_USER\Software\Vendor\Child", None),
            key(r"HKEY_CURRENT_USER\Software\VendorTwo", None),
            key(r"HKEY_LOCAL_MACHINE\Software\Vendor", None),
            key(r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Run", Some("Vendor")),
        ]),
        scheduled_tasks: Group::of(vec![TaskItem { name: "VendorTask".into(), ..TaskItem::default() }]),
        services: None,
    }
}

fn s(v: &[&str]) -> Vec<String> {
    strings(v)
}

#[test]
fn reads_every_spelling_of_a_hive_ignoring_case_and_a_trailing_slash() {
    let want = registry_exclusion_pattern(r"HKCU\Software\Vendor");
    assert!(want.is_some());
    for spelling in [r"hkcu:\software\vendor", r"HKEY_CURRENT_USER\Software\Vendor\", r"HKCU:\Software\Vendor"] {
        assert_eq!(registry_exclusion_pattern(spelling), want, "{spelling}");
    }
}

#[test]
fn refuses_what_would_exclude_the_whole_registry_or_is_not_a_key() {
    for bad in ["HKCU", r"HKCU\", "HKEY_LOCAL_MACHINE", r"D:\Games", r"Software\Vendor", "", "  "] {
        assert_eq!(registry_exclusion_pattern(bad), None, "{bad}");
    }
}

#[test]
fn matches_the_key_its_subkeys_and_values_but_never_a_sibling() {
    let patterns: Vec<String> = registry_exclusion_pattern(r"HKCU\Software\Vendor").into_iter().collect();
    assert!(is_registry_path_excluded(r"HKEY_CURRENT_USER\Software\Vendor", &patterns));
    assert!(is_registry_path_excluded(r"HKEY_CURRENT_USER\SOFTWARE\VENDOR\Child\Deeper", &patterns));
    assert!(!is_registry_path_excluded(r"HKEY_CURRENT_USER\Software\VendorTwo", &patterns));
    assert!(!is_registry_path_excluded(r"HKEY_LOCAL_MACHINE\Software\Vendor", &patterns));
    assert!(!is_registry_path_excluded(r"HKEY_CURRENT_USER\Software\Vendor", &[]));
}

#[test]
fn passes_the_scan_through_untouched_when_nothing_is_excluded() {
    assert_eq!(without_excluded(scan(), &[], &[]), scan());
}

#[test]
fn leaves_out_folders_at_or_under_an_excluded_folder_and_counts_them() {
    let out = without_excluded(scan(), &s(&[r"D:\Keep"]), &[]);
    let paths: Vec<&str> = out.files.items.iter().map(|i| i.path.as_str()).collect();
    assert_eq!(paths, vec![r"D:\Keeper\b.dll", r"C:\Other\c.dll"]);
    assert_eq!(out.files.excluded, Some(1));
    assert_eq!(out.registry_keys.excluded, None);
}

#[test]
fn leaves_out_an_excluded_key_its_subkeys_and_values_and_counts_them() {
    let out = without_excluded(scan(), &[], &s(&[r"HKCU\Software\Vendor"]));
    let paths: Vec<&str> = out.registry_keys.items.iter().map(|i| i.path.as_str()).collect();
    assert_eq!(
        paths,
        vec![
            r"HKEY_CURRENT_USER\Software\VendorTwo",
            r"HKEY_LOCAL_MACHINE\Software\Vendor",
            r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Run"
        ]
    );
    assert_eq!(out.registry_keys.excluded, Some(2));
    assert_eq!(out.files.items.len(), 3);
}

#[test]
fn excludes_a_single_value_by_excluding_the_key_that_holds_it() {
    let out = without_excluded(scan(), &[], &s(&[r"HKLM\Software\Microsoft\Windows\CurrentVersion\Run"]));
    assert!(!out.registry_keys.items.iter().any(|i| i.value_name.as_deref() == Some("Vendor")));
}

#[test]
fn applies_both_lists_at_once_and_leaves_tasks_alone() {
    let out = without_excluded(scan(), &s(&[r"C:\Other"]), &s(&[r"HKLM\Software\Vendor"]));
    assert_eq!(out.files.excluded, Some(1));
    assert_eq!(out.registry_keys.excluded, Some(1));
    assert_eq!(out.scheduled_tasks.items.len(), 1);
}

#[test]
fn ignores_entries_that_are_not_usable_exclusions() {
    assert_eq!(without_excluded(scan(), &[], &s(&["HKCU", r"D:\Games", ""])), scan());
}

#[test]
fn passes_a_group_that_failed_to_scan_straight_through() {
    let failed = ScanResult { files: Group::failed(), registry_keys: Group::failed(), mode: ScanMode::Safe, ..scan() };
    assert_eq!(without_excluded(failed.clone(), &s(&[r"D:\Keep"]), &s(&[r"HKCU\Software\Vendor"])), failed);
}

// ----------------------------------------------------------------- JSON

#[test]
fn scan_result_serialises_like_3x() {
    let result = ScanResult {
        mode: ScanMode::Advanced,
        files: Group {
            protected: Some(2),
            ..Group::of(vec![FileItem {
                path: r"C:\A".into(),
                size_bytes: 10,
                confidence: Some(Confidence::Certain),
                user_data: true,
            }])
        },
        registry_keys: Group::of(vec![
            RegistryItem {
                path: r"HKEY_CURRENT_USER\Software\A".into(),
                confidence: Some(Confidence::Likely),
                ..RegistryItem::default()
            },
            RegistryItem {
                path: r"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\UserAssist\{X}\Count"
                    .into(),
                value_name: Some("P:\\N.rkr".into()),
                value_label: Some("C:\\A.exe".into()),
                is_uninstall_entry: false,
                confidence: Some(Confidence::Possible),
                // Never serialised: the JSON below must not show them.
                anchored: true,
                text: Some("C:\\A.exe".into()),
                of_windows: true,
            },
            RegistryItem {
                path: r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\A".into(),
                is_uninstall_entry: true,
                confidence: Some(Confidence::Certain),
                ..RegistryItem::default()
            },
        ]),
        scheduled_tasks: Group { excluded: None, truncated: false, ..Group::failed() },
        services: Some(Group::of(vec![ServiceItem {
            name: "AService".into(),
            display_name: "A Service".into(),
            path_name: r#""C:\A\svc.exe""#.into(),
            confidence: Some(Confidence::Likely),
            anchored: true,
        }])),
    };
    assert_eq!(
        serde_json::to_value(&result).unwrap(),
        json!({
            "files": { "ok": true, "items": [{ "path": "C:\\A", "sizeBytes": 10, "confidence": "certain" }], "protected": 2 },
            "registryKeys": { "ok": true, "items": [
                { "path": "HKEY_CURRENT_USER\\Software\\A", "confidence": "likely" },
                { "path": "HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\UserAssist\\{X}\\Count",
                  "valueName": "P:\\N.rkr", "valueLabel": "C:\\A.exe", "confidence": "possible" },
                { "path": "HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\A", "isUninstallEntry": true, "confidence": "certain" }
            ] },
            "scheduledTasks": { "ok": false, "items": [] },
            "mode": "advanced",
            "services": { "ok": true, "items": [{ "name": "AService", "displayName": "A Service", "pathName": "\"C:\\A\\svc.exe\"", "confidence": "likely" }] }
        })
    );
}

/// A maker's folder holds more than one program: uninstalling Canon's survey
/// program offered everything under `Program Files (x86)\Canon` (2026-12-25).
#[test]
fn takes_the_programs_own_folder_and_not_its_makers() {
    let root = std::env::temp_dir().join(format!("PruneTest-anchors-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for folder in [
        r"Canon\IJPLM",
        r"Canon\Quick Menu",
        r"Solo\Tool",
        r"AMD\Master\bin",
        r"AMD\Other",
        r"Acme\1.2.3",
        r"InstallShield\{A}",
        r"InstallShield\{B}",
    ] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    fs::write(root.join(r"Acme\acme.exe"), "").unwrap();
    let env = Env { program_files: Some(root.display().to_string()), ..host_env() };
    let found = |file: &str| {
        let command = format!("\"{}\" -R", root.join(file).display());
        anchor_directories(&a(None, None, Some(&command)), true, &env)
    };
    let own = |folder: &str| vec![root.join(folder).display().to_string()];
    assert_eq!(found(r"Canon\IJPLM\SETUP.EXE"), own(r"Canon\IJPLM"));
    assert_eq!(found(r"AMD\Master\bin\u.exe"), own(r"AMD\Master"), "bin is inside the program");
    assert_eq!(found(r"Acme\1.2.3\u.exe"), own("Acme"), "so is a version");
    assert_eq!(found(r"Solo\Tool\u.exe"), own("Solo"), "nothing else is in the maker's folder");
    assert_eq!(found(r"InstallShield\{A}\setup.exe"), own(r"InstallShield\{A}"), "everyone's installers are above it");
    assert!(found(r"Canon\Gone\u.exe").is_empty(), "a folder that is gone does not pass the claim up");
    fs::remove_dir_all(&root).unwrap();
}
