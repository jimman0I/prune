//! The assembled scan: `leftoverScan.test.js`, `.tiers`, `.trace`, the scan
//! cases of `.modes`, and `forcedUninstall.test.js`. 3.x mocked PowerShell's
//! answers; here the finishing rules take built groups, and the whole scan
//! runs on injected sources (temp folders, a throwaway registry key, fixed
//! task and service lists).
#![cfg(windows)]

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use prune_core::leftovers::forced::scan_forced_uninstall;
use prune_core::leftovers::model::*;
use prune_core::leftovers::modes::FileRoot;
use prune_core::leftovers::registry::RegistryRoots;
use prune_core::leftovers::scan::{
    Feed, ScanContext, ScanRequest, ScanSources, finish_files, finish_registry, finish_tasks, scan_for_leftovers,
    without_nested,
};
use prune_core::leftovers::services::ServiceRecord;
use prune_core::leftovers::tasks::TaskRecord;
use prune_core::leftovers::traces::{TraceFindings, load_trace_findings};
use prune_core::programs::model::Program;
use prune_core::programs::protection::{Env, canonical};
use serde_json::json;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey, RegCreateKeyExW, RegDeleteTreeW,
    RegSetValueExW,
};
use windows::core::HSTRING;

// ------------------------------------------------------------- helpers

struct Base(PathBuf);
impl Drop for Base {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn base(tag: &str) -> Base {
    static N: AtomicU64 = AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!(
        "PruneTest-scan-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    // In full: the temp folder can be given as `C:\Users\LONGNA~1\...`.
    Base(canonical(&p.display().to_string()).into())
}
fn folder(b: &Base, parts: &[&str]) -> String {
    let mut p = b.0.clone();
    for part in parts {
        p.push(part);
    }
    fs::create_dir_all(&p).unwrap();
    fs::write(p.join("f.bin"), [0u8; 10]).unwrap();
    p.display().to_string()
}
fn plant(b: &Base, parts: &[&str]) -> String {
    let mut p = b.0.clone();
    for part in parts {
        p.push(part);
    }
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, [0u8; 10]).unwrap();
    p.display().to_string()
}

struct Reg(String);
impl Reg {
    fn new(tag: &str) -> Reg {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        Reg(format!(r"Software\PruneTest-scan-{tag}-{nanos:x}"))
    }
    fn key(&self, rel: &str, value: Option<(&str, &str)>) -> String {
        let path = if rel.is_empty() { self.0.clone() } else { format!(r"{}\{rel}", self.0) };
        let mut h = HKEY::default();
        // SAFETY: valid strings; the handle is closed below.
        unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                &HSTRING::from(path.as_str()),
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
            if let Some((name, data)) = value {
                let bytes: Vec<u8> = data.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
                RegSetValueExW(h, &HSTRING::from(name), None, REG_SZ, Some(&bytes)).ok().unwrap();
            }
            let _ = RegCloseKey(h);
        }
        format!(r"HKCU:\{path}")
    }
}
impl Drop for Reg {
    fn drop(&mut self) {
        // SAFETY: deletes only this test's own key.
        unsafe {
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(self.0.as_str()));
            let _ = windows::Win32::System::Registry::RegDeleteKeyW(HKEY_CURRENT_USER, &HSTRING::from(self.0.as_str()));
        }
    }
}

fn req(name: &str, publisher: &str, mode: ScanMode) -> ScanRequest {
    ScanRequest { name: name.into(), publisher: publisher.into(), mode, ..ScanRequest::default() }
}
fn anchors(install: Option<&str>, key: Option<&str>) -> Anchors {
    Anchors { install_location: install.map(Into::into), registry_key: key.map(Into::into), ..Anchors::default() }
}
fn env() -> Env {
    Env::from_env()
}
/// Sources that find nothing unless a test gives them something.
fn quiet(e: Env) -> ScanSources {
    ScanSources::quiet(e)
}
fn f(path: &str) -> FileItem {
    FileItem { path: path.into(), size_bytes: 1, ..FileItem::default() }
}
fn r(path: &str) -> RegistryItem {
    RegistryItem { path: path.into(), ..RegistryItem::default() }
}
fn program(id: &str, name: &str, location: Option<&str>, key: Option<&str>) -> Program {
    Program {
        id: id.into(),
        name: name.into(),
        install_location: location.map(Into::into),
        registry_key: key.map(Into::into),
        ..Program::default()
    }
}
fn tier(items: &[FileItem], path: &str) -> Option<Confidence> {
    items.iter().find(|i| i.path == path).and_then(|i| i.confidence)
}

// --------------------------------------------------------------- tiers

#[test]
fn files_own_folder_certain_its_name_likely_only_its_publisher_possible() {
    let b = base("t1");
    let own = folder(&b, &["Games", "Elsewhere"]);
    let rq = ScanRequest { anchors: anchors(Some(&own), None), ..req("Acme Tool", "Acme Corp", ScanMode::Moderate) };
    let ctx = ScanContext::new(&rq, &[], &env());
    let g =
        finish_files(Group::of(vec![f(&own), f(r"C:\ProgramData\Acme Tool"), f(r"C:\ProgramData\Acme Corp")]), &ctx);
    assert_eq!(tier(&g.items, &own), Some(Confidence::Certain));
    assert_eq!(tier(&g.items, r"C:\ProgramData\Acme Tool"), Some(Confidence::Likely));
    assert_eq!(tier(&g.items, r"C:\ProgramData\Acme Corp"), Some(Confidence::Possible));
}

#[test]
fn registry_an_entry_the_folder_vouches_for_is_certain_with_internal_fields_hidden() {
    let rq =
        ScanRequest { anchors: anchors(Some(r"D:\Apps\Acme"), None), ..req("Acme", "Other Inc", ScanMode::Moderate) };
    let ctx = ScanContext::new(&rq, &[], &env());
    let g = finish_registry(
        Group::of(vec![
            RegistryItem {
                value_name: Some("Whatever".into()),
                anchored: true,
                text: Some(r#"Whatever "D:\Apps\Acme\tray.exe""#.into()),
                ..r(r"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run")
            },
            r(r"HKEY_CURRENT_USER\Software\Acme"),
            r(r"HKEY_CURRENT_USER\Software\AcmeVendor\Other"),
        ]),
        &ctx,
    );
    let by = |k: &str| g.items.iter().find(|i| i.value_name.as_deref() == Some(k) || i.path == k).unwrap();
    assert_eq!(by("Whatever").confidence, Some(Confidence::Certain));
    assert_eq!(by(r"HKEY_CURRENT_USER\Software\Acme").confidence, Some(Confidence::Likely));
    for item in &g.items {
        let v = serde_json::to_value(item).unwrap();
        assert!(v.get("anchored").is_none() && v.get("text").is_none() && v.get("how").is_none());
    }
}

#[test]
fn registry_the_programs_own_add_remove_key_is_certain_whatever_it_is_called() {
    let key = r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{GUID}";
    let rq = ScanRequest { anchors: anchors(None, Some(key)), ..req("Acme", "", ScanMode::Moderate) };
    let ctx = ScanContext::new(&rq, &[], &env());
    let g = finish_registry(
        Group::of(vec![RegistryItem {
            is_uninstall_entry: true,
            text: Some("Display".into()),
            ..r(r"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Uninstall\{GUID}")
        }]),
        &ctx,
    );
    assert_eq!(g.items[0].confidence, Some(Confidence::Certain));
}

#[test]
fn tasks_a_task_running_from_the_folder_is_certain_a_name_match_likely() {
    let rq = ScanRequest { anchors: anchors(Some(r"D:\Apps\Acme"), None), ..req("Acme", "", ScanMode::Moderate) };
    let ctx = ScanContext::new(&rq, &[], &env());
    let g = finish_tasks(
        Group::of(vec![
            TaskItem {
                name: "Updater".into(),
                path: r"\Vendor\".into(),
                actions: r#""D:\Apps\Acme\up.exe""#.into(),
                anchored: true,
                ..TaskItem::default()
            },
            TaskItem { name: "Acme sync".into(), path: r"\".into(), actions: "x".into(), ..TaskItem::default() },
        ]),
        &ctx,
    );
    let got: Vec<(String, Option<Confidence>)> = g.items.iter().map(|t| (t.name.clone(), t.confidence)).collect();
    assert_eq!(
        got,
        vec![("Updater".into(), Some(Confidence::Certain)), ("Acme sync".into(), Some(Confidence::Likely))]
    );
}

#[test]
fn hands_the_registry_and_task_passes_the_folders_even_ones_no_longer_on_disk() {
    let rq = ScanRequest { anchors: anchors(Some(r"D:\Gone\Acme"), None), ..req("Acme", "", ScanMode::Moderate) };
    let ctx = ScanContext::new(&rq, &[], &env());
    assert_eq!(ctx.referenced_dirs, vec![r"D:\Gone\Acme".to_owned()]);
    assert!(ctx.anchor_dirs.is_empty());
}

#[test]
fn advanced_a_single_word_of_the_name_is_only_possible() {
    let b = base("word");
    folder(&b, &["roots", "Zephyr Cache"]);
    let mut src = quiet(Env::default());
    src.file_roots =
        vec![FileRoot { path: b.0.join("roots").display().to_string(), depth: 2, shortcuts: false, user_data: false }];
    let out = scan_for_leftovers(&req("Acme Zephyr", "", ScanMode::Advanced), &[], &src);
    assert_eq!(out.files.items.iter().map(|i| i.confidence).collect::<Vec<_>>(), vec![Some(Confidence::Possible)]);
}

#[test]
fn never_returns_windows_or_microsoft_components_however_they_matched() {
    let ctx = ScanContext::new(&req("Microsoft", "Microsoft Corporation", ScanMode::Moderate), &[], &env());
    let g = finish_files(
        Group::of(vec![
            f(r"C:\ProgramData\Microsoft"),
            f(r"C:\Windows\Temp\Microsoft"),
            f(r"C:\Users\me\AppData\Local\Microsoft"),
            f(r"C:\Program Files\Windows Defender"),
            f(r"C:\Program Files"),
            f(r"C:\Program Files\Microsoft Office"),
        ]),
        &ctx,
    );
    assert_eq!(g.items.iter().map(|i| i.path.as_str()).collect::<Vec<_>>(), vec![r"C:\Program Files\Microsoft Office"]);
    assert_eq!(g.protected, Some(5));
}

#[test]
fn never_returns_another_installed_programs_folder_nor_a_folder_that_contains_one() {
    let installed = vec![program("other", "Other Product", Some(r"D:\Vendor\Other"), None)];
    let ctx = ScanContext::new(&req("Acme", "Vendor", ScanMode::Moderate), &installed, &env());
    let g = finish_files(
        Group::of(vec![
            f(r"D:\Vendor"),
            f(r"D:\Vendor\Other"),
            f(r"D:\Vendor\Other\plugins\Acme"),
            f(r"D:\Vendor\Acme Cache"),
        ]),
        &ctx,
    );
    assert_eq!(g.items.iter().map(|i| i.path.as_str()).collect::<Vec<_>>(), vec![r"D:\Vendor\Acme Cache"]);
    assert_eq!(g.protected, Some(3));
}

#[test]
fn does_not_treat_the_program_being_uninstalled_as_another_program() {
    let b = base("self");
    let own = folder(&b, &["Apps", "Acme"]);
    let key = r"HKLM:\SOFTWARE\Acme";
    let installed = vec![program("acme", "Acme", Some(&own), Some(key))];
    let rq = ScanRequest { anchors: anchors(Some(&own), Some(key)), ..req("Acme", "", ScanMode::Safe) };
    let out = scan_for_leftovers(&rq, &installed, &quiet(env()));
    assert_eq!(out.files.items.iter().map(|i| i.path.as_str()).collect::<Vec<_>>(), vec![own.as_str()]);
}

#[test]
fn drops_the_add_remove_entry_of_a_different_installed_program() {
    let installed = vec![program(
        "VS2022",
        "Visual Studio 2022",
        None,
        Some(r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\VS2022"),
    )];
    let ctx = ScanContext::new(&req("Visual Studio", "", ScanMode::Moderate), &installed, &env());
    let g = finish_registry(
        Group::of(vec![
            RegistryItem {
                is_uninstall_entry: true,
                text: Some("Visual Studio 2022".into()),
                ..r(r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\VS2022")
            },
            RegistryItem {
                is_uninstall_entry: true,
                text: Some("Visual Studio 2019".into()),
                ..r(r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\VS2019")
            },
        ]),
        &ctx,
    );
    assert_eq!(g.items.iter().map(|i| i.path.rsplit('\\').next().unwrap()).collect::<Vec<_>>(), vec!["VS2019"]);
    assert_eq!(g.protected, Some(1));
}

#[test]
fn drops_an_add_remove_entry_that_only_shares_a_single_word_with_the_program() {
    let ctx = ScanContext::new(&req("Acme Tool", "Acme Team", ScanMode::Advanced), &[], &env());
    let g = finish_registry(
        Group::of(vec![
            RegistryItem {
                is_uninstall_entry: true,
                text: Some("Windows Team Extension SDK".into()),
                ..r(r"HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\{E4C93AF3}")
            },
            RegistryItem {
                is_uninstall_entry: true,
                text: Some("Acme Tool".into()),
                ..r(r"HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Acme Tool")
            },
        ]),
        &ctx,
    );
    assert_eq!(g.items.iter().map(|i| i.path.rsplit('\\').next().unwrap()).collect::<Vec<_>>(), vec!["Acme Tool"]);
    assert_eq!(g.protected, Some(1));
}

#[test]
fn offers_the_virtualstore_copy_as_certain_even_after_the_real_folder_is_gone() {
    let b = base("vs");
    let mirror = folder(&b, &["VirtualStore", "Program Files", "PruneVsFixture9137"]);
    let e = Env {
        local_app_data: Some(b.0.display().to_string()),
        program_files: Some(r"C:\Program Files".into()),
        system_drive: Some("C:".into()),
        ..env()
    };
    let rq = ScanRequest {
        anchors: anchors(Some(r"C:\Program Files\PruneVsFixture9137"), None),
        ..req("Prune VS Fixture", "", ScanMode::Moderate)
    };
    let out = scan_for_leftovers(&rq, &[], &quiet(e));
    assert_eq!(tier(&out.files.items, &mirror), Some(Confidence::Certain));
}

#[test]
fn never_rates_a_match_in_the_persons_own_documents_above_possible() {
    let b = base("docs");
    let docs = folder(&b, &["docs", "Acme Zephyr"]);
    let roots = folder(&b, &["roots", "Acme Zephyr"]);
    let mut src = quiet(Env::default());
    src.file_roots = vec![
        FileRoot { path: b.0.join("docs").display().to_string(), depth: 1, shortcuts: false, user_data: true },
        FileRoot { path: b.0.join("roots").display().to_string(), depth: 1, shortcuts: false, user_data: false },
    ];
    let out = scan_for_leftovers(&req("Acme Zephyr", "", ScanMode::Advanced), &[], &src);
    assert_eq!(tier(&out.files.items, &docs), Some(Confidence::Possible));
    assert_eq!(tier(&out.files.items, &roots), Some(Confidence::Likely));
    assert!(serde_json::to_value(&out.files).unwrap().to_string().find("userData").is_none());
}

#[test]
fn advanced_offers_the_crash_dumps_and_prefetch_trace_past_every_guard() {
    let b = base("crash");
    let dump = plant(&b, &["Local", "CrashDumps", "zephyr.exe.4242.dmp"]);
    let pf = plant(&b, &["Windows", "Prefetch", "ZEPHYR.EXE-1A2B3C4D.pf"]);
    let e = Env {
        system_root: Some(b.0.join("Windows").display().to_string()),
        local_app_data: Some(b.0.join("Local").display().to_string()),
        program_data: Some(b.0.join("ProgramData").display().to_string()),
        ..env()
    };
    let out = scan_for_leftovers(&req("Zephyr", "", ScanMode::Advanced), &[], &quiet(e));
    let paths: Vec<&str> = out.files.items.iter().map(|i| i.path.as_str()).collect();
    assert!(paths.contains(&dump.as_str()) && paths.contains(&pf.as_str()), "{paths:?}");
}

#[test]
fn drops_scheduled_tasks_windows_ships() {
    let ctx = ScanContext::new(&req("Acme", "", ScanMode::Moderate), &[], &env());
    let g = finish_tasks(
        Group::of(vec![
            TaskItem { name: "Acme".into(), path: r"\Microsoft\Windows\Acme\".into(), ..TaskItem::default() },
            TaskItem { name: "Acme".into(), path: r"\".into(), ..TaskItem::default() },
        ]),
        &ctx,
    );
    assert_eq!(g.items.len(), 1);
    assert_eq!(g.protected, Some(1));
}

// ------------------------------------------------------ the whole scan

#[test]
fn returns_files_registry_keys_and_scheduled_tasks_from_independent_scans() {
    let b = base("three");
    let found = folder(&b, &["root", "OldApp"]);
    let reg = Reg::new("three");
    reg.key(r"SW\OldApp", None);
    let mut src = quiet(env());
    src.search_roots = vec![b.0.join("root").display().to_string()];
    src.registry.software = vec![format!(r"HKCU:\{}\SW", reg.0)];
    src.tasks = Feed::Fixed(vec![TaskRecord {
        name: "OldAppUpdater".into(),
        path: r"\OldApp\".into(),
        actions: String::new(),
        ..TaskRecord::default()
    }]);
    let out = scan_for_leftovers(&req("OldApp", "Old Inc", ScanMode::Moderate), &[], &src);
    assert_eq!(out.mode, ScanMode::Moderate);
    assert_eq!(out.files.items.iter().map(|i| i.path.as_str()).collect::<Vec<_>>(), vec![found.as_str()]);
    assert_eq!(out.registry_keys.items.len(), 1);
    assert_eq!(out.scheduled_tasks.items.len(), 1);
    assert!(out.services.is_none(), "services only in Advanced");
}

#[test]
fn degrades_one_failing_sub_scan_to_ok_false_without_failing_the_others() {
    let mut src = quiet(env());
    src.tasks = Feed::Failed;
    let out = scan_for_leftovers(&req("OldApp", "", ScanMode::Moderate), &[], &src);
    assert!(out.files.ok && out.registry_keys.ok);
    assert!(!out.scheduled_tasks.ok);
}

#[test]
fn returns_empty_results_for_a_program_with_no_name_or_publisher() {
    let mut src = quiet(env());
    src.tasks = Feed::Fixed(vec![TaskRecord { name: "Anything".into(), path: r"\".into(), ..TaskRecord::default() }]);
    let out = scan_for_leftovers(&req("", "", ScanMode::Moderate), &[], &src);
    assert!(out.files.items.is_empty() && out.registry_keys.items.is_empty() && out.scheduled_tasks.items.is_empty());
}

#[test]
fn safe_reports_the_install_location_and_nothing_it_had_to_guess() {
    let b = base("safe");
    let own = folder(&b, &["Games", "Acme"]);
    folder(&b, &["Games", "Acme Other"]);
    let mut src = quiet(env());
    src.search_roots = vec![b.0.join("Games").display().to_string()];
    let rq = ScanRequest { anchors: anchors(Some(&own), None), ..req("Acme", "Acme Inc", ScanMode::Safe) };
    let out = scan_for_leftovers(&rq, &[], &src);
    assert_eq!(
        out.files.items,
        vec![FileItem { path: own, size_bytes: 10, confidence: Some(Confidence::Certain), user_data: false }]
    );
    assert_eq!(out.mode, ScanMode::Safe);
}

#[test]
fn advanced_also_reports_services() {
    let mut src = quiet(env());
    src.services = Feed::Fixed(vec![ServiceRecord {
        name: "AcmeSvc".into(),
        display_name: "Acme Service".into(),
        path_name: r"C:\Acme\svc.exe".into(),
        ..ServiceRecord::default()
    }]);
    let out = scan_for_leftovers(&req("Acme", "", ScanMode::Advanced), &[], &src);
    let services = out.services.expect("Advanced lists services");
    assert_eq!(services.items.len(), 1);
    assert_eq!(services.items[0].confidence, Some(Confidence::Likely));
    assert!(scan_for_leftovers(&req("Acme", "", ScanMode::Safe), &[], &src).services.is_none());
}

#[test]
fn says_so_when_the_walk_ran_out_of_budget() {
    let b = base("budget");
    for i in 0..4 {
        folder(&b, &["roots", &format!("d{i}")]);
    }
    let mut src = quiet(Env::default());
    src.file_roots =
        vec![FileRoot { path: b.0.join("roots").display().to_string(), depth: 2, shortcuts: false, user_data: false }];
    src.walk.max_entries = 2;
    assert!(scan_for_leftovers(&req("Acme", "", ScanMode::Advanced), &[], &src).files.truncated);
}

// --------------------------------------------------------------- traces

fn trace(files: Vec<FileItem>, imported: bool) -> TraceFindings {
    TraceFindings { files, imported, ..TraceFindings::default() }
}

#[test]
fn trace_items_come_back_as_certain_whatever_the_names_say() {
    let b = base("tr1");
    let traced = folder(&b, &["Data", "Q7Z"]);
    let rq = ScanRequest {
        trace: Some(trace(vec![FileItem { path: traced.clone(), size_bytes: 5, ..FileItem::default() }], false)),
        ..req("Acme", "", ScanMode::Moderate)
    };
    let out = scan_for_leftovers(&rq, &[], &quiet(env()));
    assert_eq!(tier(&out.files.items, &traced), Some(Confidence::Certain));
}

#[test]
fn a_trace_is_used_by_every_mode_safe_included() {
    let b = base("tr2");
    let traced = folder(&b, &["Data", "Q7Z"]);
    let rq = ScanRequest { trace: Some(trace(vec![f(&traced)], false)), ..req("Acme", "", ScanMode::Safe) };
    let out = scan_for_leftovers(&rq, &[], &quiet(env()));
    assert_eq!(tier(&out.files.items, &traced), Some(Confidence::Certain));
}

#[test]
fn a_traced_item_is_not_listed_twice_when_the_name_search_found_it() {
    let b = base("tr3");
    let found = folder(&b, &["root", "Acme"]);
    let mut src = quiet(env());
    src.search_roots = vec![b.0.join("root").display().to_string()];
    let rq = ScanRequest {
        trace: Some(trace(vec![f(&found.to_uppercase())], false)),
        ..req("Acme", "", ScanMode::Moderate)
    };
    let out = scan_for_leftovers(&rq, &[], &src);
    assert_eq!(out.files.items.len(), 1);
}

#[test]
fn a_traced_item_still_goes_through_the_protections() {
    let installed = vec![program("other", "Other", Some(r"D:\Vendor\Other"), None)];
    let rq = ScanRequest {
        trace: Some(trace(vec![f(r"C:\Windows\System32\acme.dll"), f(r"D:\Vendor")], false)),
        ..req("Acme", "", ScanMode::Moderate)
    };
    let out = scan_for_leftovers(&rq, &installed, &quiet(env()));
    assert!(out.files.items.is_empty());
    assert_eq!(out.files.protected, Some(2));
}

#[test]
fn an_imported_trace_is_listed_but_never_certain_on_its_say_so() {
    let b = base("tr5");
    let unnamed = folder(&b, &["Data", "Q7Z"]);
    let named = folder(&b, &["Data", "Acme Cache"]);
    let rq =
        ScanRequest { trace: Some(trace(vec![f(&unnamed), f(&named)], true)), ..req("Acme", "", ScanMode::Moderate) };
    let out = scan_for_leftovers(&rq, &[], &quiet(env()));
    assert_eq!(tier(&out.files.items, &unnamed), Some(Confidence::Possible));
    assert_eq!(tier(&out.files.items, &named), Some(Confidence::Likely));
}

#[test]
fn an_imported_trace_does_not_upgrade_what_the_name_search_found() {
    let b = base("tr6");
    let found = folder(&b, &["root", "Acme Corp"]);
    let mut src = quiet(env());
    src.search_roots = vec![b.0.join("root").display().to_string()];
    let rq =
        ScanRequest { trace: Some(trace(vec![f(&found)], true)), ..req("Acme Tool", "Acme Corp", ScanMode::Moderate) };
    assert_eq!(tier(&scan_for_leftovers(&rq, &[], &src).files.items, &found), Some(Confidence::Possible));
}

#[test]
fn an_imported_trace_rates_registry_and_tasks_on_the_scans_own_evidence() {
    let mut src = quiet(env());
    src.tasks = Feed::Fixed(vec![]);
    let findings = TraceFindings {
        registry: vec![r(r"HKEY_CURRENT_USER\Software\Q7Z")],
        tasks: vec![TaskItem { name: "Q7Z".into(), path: r"\".into(), ..TaskItem::default() }],
        imported: true,
        ..TraceFindings::default()
    };
    let out = scan_for_leftovers(
        &ScanRequest { trace: Some(findings.clone()), ..req("Acme", "", ScanMode::Moderate) },
        &[],
        &src,
    );
    assert_eq!(out.registry_keys.items[0].confidence, Some(Confidence::Possible));
    assert_eq!(out.scheduled_tasks.items[0].confidence, Some(Confidence::Possible));
    let here = TraceFindings { imported: false, ..findings };
    let out = scan_for_leftovers(&ScanRequest { trace: Some(here), ..req("Acme", "", ScanMode::Moderate) }, &[], &src);
    assert_eq!(out.registry_keys.items[0].confidence, Some(Confidence::Certain));
    assert_eq!(out.scheduled_tasks.items[0].confidence, Some(Confidence::Certain));
}

#[test]
fn no_trace_changes_nothing() {
    let out = scan_for_leftovers(&req("Acme", "", ScanMode::Moderate), &[], &quiet(env()));
    assert!(out.files.items.is_empty() && out.registry_keys.items.is_empty());
}

#[test]
fn a_record_that_names_prunes_own_files_never_offers_them() {
    let b = base("own-trace");
    let own = folder(&b, &["AppData", "Roaming", "Prune"]);
    let also = folder(&b, &["AppData", "Local", "Prune", "Quarantine"]);
    let theirs = folder(&b, &["AppData", "Roaming", "Prune Juice"]);
    let file = b.0.join("trace.json");
    let entry = |path: &str| json!({ "path": path, "isDirectory": true });
    fs::write(&file, json!({ "files": [entry(&own), entry(&also), entry(&theirs)] }).to_string()).unwrap();
    let found = load_trace_findings(&file).unwrap();
    assert_eq!(found.files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), [theirs.as_str()]);
}

#[test]
fn load_trace_findings_keeps_only_what_is_still_there() {
    let b = base("load");
    let present = folder(&b, &["Data", "Acme"]);
    let reg = Reg::new("load");
    reg.key("Acme", Some(("Keep", "1")));
    let full = format!(r"HKEY_CURRENT_USER\{}\Acme", reg.0);
    let file = b.0.join("trace.json");
    fs::write(
        &file,
        json!({
            "id": "0123456789abcdef",
            "files": [
                { "path": present, "isDirectory": true },
                { "path": b.0.join("gone").display().to_string(), "isDirectory": true }
            ],
            "registry": [
                { "path": full },
                { "path": full, "valueName": "Keep" },
                { "path": full, "valueName": "Gone" },
                { "path": format!(r"HKEY_CURRENT_USER\{}\Gone", reg.0) }
            ],
            "services": [{ "name": "AcmeSvc", "pathName": "C:\\Acme\\svc.exe" }],
            "importedAt": 1700000000000u64
        })
        .to_string(),
    )
    .unwrap();
    let t = load_trace_findings(&file).unwrap();
    assert_eq!(t.files.iter().map(|i| i.path.as_str()).collect::<Vec<_>>(), vec![present.as_str()]);
    assert_eq!(t.files[0].size_bytes, 10);
    assert_eq!(t.registry.len(), 2);
    assert_eq!(t.services[0].display_name, "AcmeSvc");
    assert!(t.imported);
}

// --------------------------------------------------------------- forced

#[test]
fn forced_rejects_an_empty_name_instead_of_scanning_for_everything() {
    let err =
        scan_forced_uninstall("  ", "", None, ScanMode::Moderate, &Anchors::default(), &[], &quiet(env())).unwrap_err();
    assert_eq!(err, "A program name or folder is required to scan for leftovers.");
}

#[test]
fn forced_searches_on_the_last_folder_name_when_only_a_folder_is_given_and_prefers_a_typed_name() {
    let b = base("forced");
    let hit = folder(&b, &["root", "Zed Tool"]);
    folder(&b, &["root", "Typed Name"]);
    let mut src = quiet(env());
    src.search_roots = vec![b.0.join("root").display().to_string()];
    let a = anchors(Some(r"D:\Nowhere\Zed Tool\"), None);
    let out = scan_forced_uninstall("", "", None, ScanMode::Moderate, &a, &[], &src).unwrap();
    assert_eq!(out.files.items.iter().map(|i| i.path.as_str()).collect::<Vec<_>>(), vec![hit.as_str()]);
    let typed = scan_forced_uninstall("Typed Name", "", None, ScanMode::Moderate, &a, &[], &src).unwrap();
    assert!(typed.files.items.iter().all(|i| !i.path.ends_with("Zed Tool")));
}

#[test]
fn forced_includes_the_programs_own_add_remove_entry_first() {
    let key = r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\PruneForcedGone";
    let out = scan_forced_uninstall("Acme", "", Some(key), ScanMode::Moderate, &Anchors::default(), &[], &quiet(env()))
        .unwrap();
    assert_eq!(out.registry_keys.items[0].path, key);
    assert!(out.registry_keys.items[0].is_uninstall_entry);
    assert_eq!(out.registry_keys.items[0].confidence, None);
}

#[test]
fn forced_does_not_duplicate_the_entry_the_scan_found_under_another_spelling() {
    let reg = Reg::new("forced");
    let ps = reg.key(r"UN\Acme", None);
    let out = scan_forced_uninstall(
        "Acme",
        "",
        Some(&ps.to_uppercase()),
        ScanMode::Safe,
        &Anchors::default(),
        &[],
        &quiet(env()),
    )
    .unwrap();
    assert_eq!(out.registry_keys.items.len(), 1);
    assert!(out.registry_keys.items[0].is_uninstall_entry);
    assert!(out.registry_keys.items[0].path.starts_with(r"HKEY_CURRENT_USER\"));
}

#[test]
fn forced_works_with_no_registry_key_at_all() {
    let out =
        scan_forced_uninstall("Acme", "", None, ScanMode::Moderate, &Anchors::default(), &[], &quiet(env())).unwrap();
    assert!(out.registry_keys.items.is_empty());
}

#[test]
fn quiet_sources_read_nothing_from_the_machine() {
    let src = quiet(env());
    assert!(src.search_roots.is_empty() && src.file_roots.is_empty());
    assert_eq!(src.registry, RegistryRoots::default());
}

// ------------------------------------ what others still use (2026-12-25)

#[test]
fn a_key_of_windows_is_held_back_however_well_its_name_fits() {
    let ctx = ScanContext::new(&req("Nimbus", "", ScanMode::Advanced), &[], &env());
    let g = finish_registry(
        Group::of(vec![
            RegistryItem {
                of_windows: true,
                text: Some("Nimbus".into()),
                ..r(r"HKEY_LOCAL_MACHINE\Software\Classes\CLSID\{1}")
            },
            RegistryItem { text: Some("Nimbus".into()), ..r(r"HKEY_LOCAL_MACHINE\Software\Classes\CLSID\{2}") },
        ]),
        &ctx,
    );
    assert_eq!(g.items.iter().map(|i| i.path.rsplit('\\').next().unwrap()).collect::<Vec<_>>(), ["{2}"]);
    assert_eq!(g.protected, Some(1));
}

/// Removing one of a maker's programs offered the maker's whole settings key,
/// which its printer driver was still using.
#[test]
fn the_makers_key_stays_while_another_of_its_programs_is_installed() {
    let maker = |publisher: &str, name: &str| Program { publisher: publisher.into(), ..program("d", name, None, None) };
    let look = |installed: &[Program]| {
        let ctx =
            ScanContext::new(&req("Nimbus Printer Assistant", "Nimbus Inc.", ScanMode::Advanced), installed, &env());
        let g = finish_registry(
            Group::of(vec![
                r(r"HKEY_LOCAL_MACHINE\Software\NIMBUS"),
                r(r"HKEY_LOCAL_MACHINE\Software\Nimbus\Nimbus Printer Assistant"),
                RegistryItem { anchored: true, ..r(r"HKEY_CURRENT_USER\Software\Nimbus") },
                RegistryItem {
                    value_name: Some("nimbus".into()),
                    ..r(r"HKEY_LOCAL_MACHINE\Software\RegisteredApplications")
                },
            ]),
            &ctx,
        );
        (g.items.len(), g.protected)
    };
    assert_eq!(look(&[]), (4, None), "nothing else of theirs is installed");
    assert_eq!(look(&[maker("Nimbusoft", "Nimbusoft Editor")]), (4, None), "part of a word is another name");
    assert_eq!(look(&[maker("Nimbus Inc.", "Driver")]), (3, Some(1)), "by its publisher");
    assert_eq!(look(&[maker("", "Nimbus TS300 series Printer Driver")]), (3, Some(1)), "or by its name");
}

#[test]
fn the_makers_folder_stays_while_another_of_its_programs_is_installed() {
    let other = Program { publisher: "Nimbus Inc.".into(), ..program("d", "Driver", None, None) };
    let ctx = ScanContext::new(&req("Nimbus Printer Assistant", "Nimbus Inc.", ScanMode::Advanced), &[other], &env());
    let g = finish_files(
        Group::of(vec![f(r"D:\Data\Nimbus"), f(r"D:\Data\Nimbus Printer Assistant"), f(r"D:\Data\Nimbus Cache")]),
        &ctx,
    );
    let left: Vec<&str> = g.items.iter().map(|i| i.path.as_str()).collect();
    assert_eq!(left, [r"D:\Data\Nimbus Printer Assistant", r"D:\Data\Nimbus Cache"]);
    assert_eq!(g.protected, Some(1));
}

#[test]
fn microsoft_alone_is_never_searched_for_as_a_publisher() {
    let reg = Reg::new("mspub");
    let software = reg.key(r"SW\Microsoft Things", None);
    let root = software.trim_end_matches(r"\Microsoft Things").to_owned();
    let b = base("mspub");
    folder(&b, &["roots", "Microsoft Things"]);
    let look = |publisher: &str| {
        let mut src = quiet(Env::default());
        src.registry = RegistryRoots { software: vec![root.clone()], ..RegistryRoots::default() };
        src.file_roots = vec![FileRoot {
            path: b.0.join("roots").display().to_string(),
            depth: 2,
            shortcuts: false,
            user_data: false,
        }];
        let out = scan_for_leftovers(&req("Build of Zephyr", publisher, ScanMode::Advanced), &[], &src);
        (out.files.items.len(), out.registry_keys.items.len())
    };
    assert_eq!(look("Microsoft"), (0, 0));
    assert_eq!(look("Microsoft Things"), (1, 1), "a longer name is a name");
}

/// Uninstalling a web app offered the whole browser profile, and one NVIDIA
/// program the uninstaller the others still need (2026-12-25).
#[test]
fn holds_back_what_a_host_or_a_sister_program_still_uses() {
    let local = std::env::temp_dir().join(format!("PruneTest-host-{}", std::process::id()));
    let profile = local.join(r"Browser\User Data\Default");
    let app = profile.join(r"Web Applications\_crx_a");
    fs::create_dir_all(&app).unwrap();
    fs::write(profile.join("Bookmarks"), "").unwrap();
    let env = Env {
        program_files: Some(r"C:\Program Files".into()),
        local_app_data: Some(local.display().to_string()),
        ..Env::default()
    };
    let web = Anchors {
        display_icon: Some(app.join("a.ico").display().to_string()),
        uninstall_string: Some(r#""C:\Program Files\Browser\Application\b.exe" --uninstall-app-id=a"#.into()),
        ..Anchors::default()
    };
    let dirs = prune_core::leftovers::anchors::anchor_directories(&web, false, &env);
    fs::remove_dir_all(&local).unwrap();
    assert_eq!(dirs, [profile.join("Web Applications").display().to_string()], "not the profile, not the browser");

    let sister = Program {
        name: "Vendor Driver".into(),
        uninstall_string: Some(r#""C:\Program Files\Vendor\Shared\Core\u.exe" /x"#.into()),
        ..Program::default()
    };
    let used = prune_core::programs::protection::build_footprints(&[sister], &env);
    let refused = |p: &str| prune_core::programs::protection::footprint_refusal(p, &used, true).is_some();
    assert!(refused(r"C:\Program Files\Vendor\Shared\Core"));
    assert!(refused(r"C:\Program Files\Vendor\Shared"));
    assert!(!refused(r"C:\Program Files\Vendor\Product"));
}

// ------------------------------------- folders named like the program's own

/// The folders offered for `name`, installed in `...\Maker\<own>` and gone
/// from there, with one folder of each of `beside` in its data root.
fn named_like_its_own(name: &str, own: &str, beside: &[&str], installed: &[Program]) -> Vec<(String, Confidence)> {
    let b = base("own-name");
    let mut src = quiet(env());
    src.search_roots = vec![b.0.join("Roaming").display().to_string()];
    for one in beside {
        folder(&b, &["Roaming", one]);
    }
    let gone = b.0.join("Programs").join("Maker").join(own).display().to_string();
    let request = ScanRequest { anchors: anchors(Some(&gone), None), ..req(name, "VideoLAN", ScanMode::Moderate) };
    let found = scan_for_leftovers(&request, installed, &src).files.items;
    found.iter().map(|i| (i.path.rsplit('\\').next().unwrap().to_owned(), i.confidence.unwrap())).collect()
}

#[test]
fn offers_the_data_folder_named_like_the_folder_the_program_was_in() {
    // VLC keeps its settings in `Roaming\vlc`; "VLC media player" and
    // "VideoLAN" both miss it.
    let found = named_like_its_own("VLC media player", "VLC", &["vlc", "vlcj", "Other"], &[]);
    assert_eq!(found, vec![("vlc".to_owned(), Confidence::Possible)]);
}

#[test]
fn a_folder_name_that_says_nothing_about_the_program_is_not_searched_for() {
    // Not a word of its name, a word any program could have, and a folder
    // every installer makes.
    assert!(named_like_its_own("VLC media player", "Stuff", &["Stuff"], &[]).is_empty());
    assert!(named_like_its_own("VLC media player", "media", &["media"], &[]).is_empty());
    assert!(named_like_its_own("VLC media player", "player", &["player"], &[]).is_empty());
    assert!(named_like_its_own("Acme Client", "client", &["client"], &[]).is_empty());
    assert!(named_like_its_own("Acme 7", "7", &["7"], &[]).is_empty());
}

#[test]
fn a_folder_another_installed_program_goes_by_stays() {
    let other = program("Skins", "VLC Skin Editor", None, None);
    assert!(named_like_its_own("VLC media player", "VLC", &["vlc"], &[other]).is_empty());
}

#[test]
fn safe_does_not_guess_by_the_folders_name() {
    let b = base("own-name-safe");
    let mut src = quiet(env());
    folder(&b, &["Roaming", "vlc"]);
    src.search_roots = vec![b.0.join("Roaming").display().to_string()];
    let gone = b.0.join("VLC").display().to_string();
    let request = ScanRequest { anchors: anchors(Some(&gone), None), ..req("VLC media player", "", ScanMode::Safe) };
    assert!(scan_for_leftovers(&request, &[], &src).files.items.is_empty());
}

#[test]
fn a_folder_inside_a_listed_one_is_not_listed_again() {
    let item = |path: &str, confidence| FileItem { size_bytes: 80, confidence: Some(confidence), ..f(path) };
    let left = |items: Vec<FileItem>| -> Vec<String> {
        let result = ScanResult { files: Group::of(items), ..ScanResult::default() };
        without_nested(result).files.items.into_iter().map(|i| i.path).collect()
    };
    use Confidence::*;
    // A game that names its folder and, for its icon, a folder in it.
    let game = left(vec![item(r"C:\Games\Over\_retail_", Certain), item(r"c:\games\over\", Certain)]);
    assert_eq!(game, [r"c:\games\over\"]);
    // One that only starts with the same letters is another folder.
    let beside = [r"C:\Games\Over", r"C:\Games\Overlay"];
    assert_eq!(left(beside.map(|p| item(p, Certain)).to_vec()), beside);
    // The outer one is not ticked: the inner one has to stay to be.
    let unsure = [(r"C:\Games\Over", Possible), (r"C:\Games\Over\_retail_", Certain)];
    assert_eq!(left(unsure.map(|(p, c)| item(p, c)).to_vec()).len(), 2);
}
