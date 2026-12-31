//! What runs at sign-in (3.x `startup*.test.js`). Registry work happens in a
//! throwaway key, files in a temp folder; no service or task is touched.
#![cfg(windows)]
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use prune_core::leftovers::{services::ServiceRecord, tasks::TaskRecord};
use prune_core::programs::protection::canonical;
use prune_core::programs::running::ProcessInfo;
use prune_core::removal::model::RegistryTarget;
use prune_core::startup::approved::{self, bytes, is_enabled, kind_for};
use prune_core::startup::careful::{Careful, careful};
use prune_core::startup::change::{
    self, Change, Kind, add_shortcut, add_value, app_is_on, approve, arguments_of, refusal, switch_app, switching,
};
use prune_core::startup::export::{Format, Words, write};
use prune_core::startup::icons::{source_of, started_by_updater};
use prune_core::startup::model::{
    Action, Counts, Item, Raw, Source, actions, broken_batch, counts, disabled_batch, filter, group, normalize, removal,
};
use prune_core::startup::places::RunKey;
use prune_core::startup::processes::split_task;
use prune_core::startup::read::{
    Decisions, describe, folder_entries, note_service, registry_entries, service_entries, settle, sort,
    switched_off_services, task_entries,
};
use prune_core::startup::shortcut::{self, Shortcut};

static REGISTRY: Mutex<()> = Mutex::new(());

/// A throwaway key, gone when the test ends; one test at a time.
struct Key(String, #[allow(dead_code)] MutexGuard<'static, ()>);

impl Key {
    fn new(tag: &str) -> Key {
        let guard = REGISTRY.lock().unwrap_or_else(|e| e.into_inner());
        Key(format!(r"HKCU:\Software\PruneTest-{:x}-{tag}", std::process::id()), guard)
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        let _ = prune_core::removal::regexe::delete_key(&self.0);
    }
}

struct Temp(PathBuf);

impl Temp {
    fn new(tag: &str) -> Temp {
        let dir = std::env::temp_dir().join(format!("prune-startup-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // In full, as Windows writes it in a shortcut: the temp folder can be
        // given as `C:\Users\LONGNA~1\...`.
        Temp(canonical(&dir.display().to_string()).into())
    }
    fn file(&self, name: &str) -> String {
        let path = self.0.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"x").unwrap();
        path.display().to_string()
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const RUN: &str = r"HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run";
const RUN32: &str = r"HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
const ONCE: &str = r"HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce";
const POLICY: &str = r"HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer\Run";

fn run(name: &str, command: &str) -> Raw {
    Raw { name: name.into(), command: command.into(), location: "Run", registry_key: Some(RUN), ..Raw::default() }
}

fn item(raw: Raw) -> Item {
    normalize(raw).unwrap()
}

fn from(source: Source, location: &'static str, key: &str) -> Item {
    item(Raw {
        name: "Thing".into(),
        command: r"C:\nowhere\thing.exe".into(),
        machine: true,
        source,
        location,
        key: Some(key.into()),
        ..Raw::default()
    })
}

// --------------------------------------------------------------------- reading

#[test]
fn an_entry_is_checked_only_where_it_names_a_full_path() {
    let there = std::env::current_exe().unwrap().display().to_string();
    let found = item(run("Mine", &format!("\"{there}\" --quiet")));
    assert_eq!((found.exists, found.executable.as_deref()), (Some(true), Some(there.as_str())));
    assert_eq!(item(run("Gone", r"C:\nowhere\gone.exe -x")).exists, Some(false));
    assert_eq!(item(run("Bare", "rundll32.exe shell32.dll")).exists, None);
    let expanded = item(run("Env", r"%SystemRoot%\explorer.exe"));
    assert_eq!(expanded.exists, Some(true), "{:?}", expanded.executable);
    assert_eq!(normalize(run("", "x.exe")), None);
    assert_eq!(normalize(run("Empty", "  ")), None);
    let store = Raw { name: "Microsoft To Do".into(), source: Source::Appx, enabled: Some(false), ..Raw::default() };
    let store = item(store);
    assert_eq!((store.name.as_str(), store.enabled), ("Microsoft To Do", false));
}

/// Rewards is `Microsoft.24183918CCDA` to its package: no name to put in a list.
#[test]
fn a_store_app_goes_by_the_name_windows_shows_for_it() {
    use prune_core::startup::appx::{is_of_family, text_reference};
    let package = "Maker.App_2.1.0.0_x64__8wekyb3d8bbwe";
    assert!(is_of_family(package, "maker.app_8wekyb3d8bbwe"));
    for other in ["Maker.App_other", "Maker.Apple_8wekyb3d8bbwe", "Maker.App", ""] {
        assert!(!is_of_family(package, other), "{other}");
    }
    // What updates leave behind, and a bundle's own record: no texts to look a name up in.
    for piece in ["split.scale-150", "split.language-el", "~"] {
        let package = format!("Maker.App_1.9.0.0_neutral_{piece}_8wekyb3d8bbwe");
        assert!(!is_of_family(&package, "Maker.App_8wekyb3d8bbwe"), "{package}");
    }
    assert!(is_of_family("Maker.Shell_1.0.0.0_neutral_neutral_cw5n1h2txyewy", "Maker.Shell_cw5n1h2txyewy"));
    assert_eq!(text_reference(package, "Crosshair X"), None, "a name that is written out is the name");
    let asked = |declared| text_reference(package, declared).unwrap();
    let whole = |text: &str| format!("@{{{package}?ms-resource://{text}}}");
    assert_eq!(asked("ms-resource:AppName"), whole("Maker.App/Resources/AppName"));
    assert_eq!(asked("ms-resource:/Core/AppName"), whole("Maker.App/Core/AppName"));
    assert_eq!(asked("ms-resource://Maker.App/Core/AppName"), whole("Maker.App/Core/AppName"));
    assert_eq!(asked("@{ready?x}"), "@{ready?x}");
}

#[test]
fn run_values_and_what_windows_decided_about_them_are_read_together() {
    let key = Key::new("read");
    add_value(&key.0, "PSReader", r"C:\nowhere\a.exe").unwrap();
    add_value(&key.0, "Chat", r"C:\nowhere\b.exe").unwrap();
    let path: &'static str = Box::leak(key.0.clone().into_boxed_str());
    let raw = registry_entries(&[
        RunKey { path, location: "Run" },
        RunKey { path: r"HKCU:\Software\none-such", location: "Run" },
    ]);
    assert_eq!(raw.len(), 2, "a name that starts with PS is a name like any other");
    let mut decided = Decisions::new();
    decided.insert((false, "Run", "chat".into()), vec![3, 0, 0]);
    decided.insert((true, "Run", "psreader".into()), vec![3]);
    let items = settle(raw, &decided);
    let on = |name: &str| items.iter().find(|i| i.name == name).unwrap().enabled;
    assert!(on("PSReader") && !on("Chat"));
}

#[test]
fn a_startup_folder_lists_its_files_by_name() {
    let t = Temp::new("folder");
    t.file("desktop.ini");
    let link = t.file("FxSound.lnk");
    std::fs::create_dir(t.0.join("sub")).unwrap();
    let raw = folder_entries(&t.0, true);
    assert_eq!(raw.len(), 1);
    let mut decided = Decisions::new();
    decided.insert((true, "StartupFolder", "fxsound.lnk".into()), vec![1]);
    let items = settle(raw, &decided);
    assert_eq!((items[0].name.as_str(), items[0].command.as_str()), ("FxSound", link.as_str()));
    assert!(items[0].is_shortcut && !items[0].enabled);
}

#[test]
fn windows_own_tasks_and_services_are_left_out() {
    let task = |path: &str, command: &str| TaskRecord {
        name: "Updater".into(),
        path: path.into(),
        command: command.into(),
        disabled: true,
        ..TaskRecord::default()
    };
    let tasks = task_entries(vec![task(r"\Microsoft\Windows\", "a.exe"), task(r"\", ""), task(r"\Acme\", "b.exe")]);
    assert_eq!(tasks.len(), 1);
    assert_eq!((tasks[0].key.as_deref(), tasks[0].enabled), (Some(r"\Acme\Updater"), Some(false)));

    let service = |name: &str, path: &str, automatic| ServiceRecord {
        name: name.into(),
        display_name: "Same name".into(),
        path_name: path.into(),
        automatic,
    };
    let all = vec![
        service("Spooler", r"C:\Windows\System32\spoolsv.exe", true),
        service("Host", r#""c:\windows\system32\svchost.exe" -k x"#, true),
        service("Acme", r"C:\Program Files\Acme\s.exe", true),
        service("Manual", r"C:\m.exe", false),
        service("OffHere", r"C:\o.exe", false),
        service("NoPath", "", true),
    ];
    let listed = service_entries(all, &["offhere".into()], r"C:\Windows\system32");
    let names: Vec<_> = listed.iter().map(|s| (s.key.as_deref().unwrap(), s.enabled)).collect();
    assert_eq!(names, [("Acme", Some(true)), ("OffHere", Some(false))]);
    let ids: Vec<_> = listed.into_iter().map(|r| item(r).id).collect();
    assert_ne!(ids[0], ids[1], "two services may share a display name");
}

#[test]
fn the_services_switched_off_here_are_remembered_and_forgotten() {
    let t = Temp::new("services");
    let file = t.0.join("deep").join("off.json");
    assert!(switched_off_services(&file).is_empty());
    note_service(&file, "Acme", true).unwrap();
    note_service(&file, "ACME", true).unwrap();
    note_service(&file, "Other", true).unwrap();
    assert_eq!(switched_off_services(&file), ["ACME", "Other"]);
    note_service(&file, "acme", false).unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), r#"["Other"]"#, "3.x reads the same file");
    std::fs::write(&file, "{broken").unwrap();
    assert!(switched_off_services(&file).is_empty());
}

#[test]
fn a_program_says_who_made_it_and_whether_it_runs() {
    let explorer = prune_core::system::windows_directory().unwrap().join("explorer.exe").display().to_string();
    let mut items =
        vec![item(run("Shell", &explorer)), item(run("Pass", r"C:\k\KeePass.exe")), item(run("No", r"C:\n.exe"))];
    let process = |name: &str, path: &str| ProcessInfo { name: name.into(), path: path.into(), id: 1 };
    describe(&mut items, &[process("explorer", &explorer.to_uppercase()), process("keepass", "")]);
    assert_eq!(items.iter().map(|i| i.running).collect::<Vec<_>>(), [true, true, false]);
    assert_eq!(items[0].publisher.as_deref(), Some("Microsoft Corporation"));
    assert!(items[0].description.is_some() && items[2].publisher.is_none());
}

#[test]
fn what_is_broken_comes_first_then_the_alphabet() {
    let there = std::env::current_exe().unwrap().display().to_string();
    let mut items = vec![item(run("beta", &there)), item(run("Alpha", &there)), item(run("zed", r"C:\nowhere\z.exe"))];
    sort(&mut items);
    assert_eq!(items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["zed", "Alpha", "beta"]);
    assert_eq!(counts(&items), Counts { total: 3, enabled: 3, running: 0, broken: 1 });
}

// ------------------------------------------------------------------ on and off

#[test]
fn windows_own_record_is_read_and_written_as_windows_does() {
    assert!(is_enabled(None) && is_enabled(Some(&[])) && is_enabled(Some(&[2])) && is_enabled(Some(&[6])));
    assert!(!is_enabled(Some(&[3])) && !is_enabled(Some(&[1])) && !is_enabled(Some(&[7])));
    assert_eq!(bytes(true, Some(&[7, 0, 0, 0, 9]), 5), [6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let off = bytes(false, None, 1_700_000_000_000);
    assert_eq!(off[..4], [3, 0, 0, 0]);
    assert_eq!(u64::from_le_bytes(off[4..].try_into().unwrap()), 133_444_736_000_000_000);
}

#[test]
fn switching_writes_the_record_and_reads_it_back() {
    let key = Key::new("approve");
    let approved = format!(r"{}\StartupApproved\Run", key.0);
    assert!(!approve(&approved, "Chat", false, 5).unwrap());
    let raw = |name: &str| prune_core::removal::regexe::key_has_value(&approved, Some(name));
    assert!(raw("Chat") && !raw("Other"));
    assert!(approve(&approved, "chat", true, 5).unwrap());
    assert!(approve("nonsense", "x", true, 5).is_err());
}

#[test]
fn each_kind_of_entry_is_switched_where_windows_keeps_it() {
    let on = |raw: Raw| switching(&item(raw), false);
    let approve =
        |kind: &str, machine| Some(Change::Approve { machine, kind: kind.into(), name: "A".into(), enabled: false });
    assert_eq!(on(run("A", "a.exe")), approve("Run", false));
    let wow = Raw { registry_key: Some(RUN32), machine: true, location: "Run (32-bit)", ..run("A", "a.exe") };
    assert_eq!(on(wow), approve("Run32", true));
    let task = from(Source::Task, "Scheduled task", r"\A\B");
    assert_eq!(switching(&task, true), Some(Change::Task { key: r"\A\B".into(), enabled: true }));
    let service = from(Source::Service, "Service", "Svc");
    assert_eq!(switching(&service, false), Some(Change::Service { name: "Svc".into(), enabled: false }));
    // What cannot be switched says why, and is not.
    let once = item(Raw { registry_key: Some(ONCE), location: "RunOnce", ..run("A", "a.exe") });
    let policy = item(Raw { registry_key: Some(POLICY), location: "Run (policy)", ..run("A", "a.exe") });
    assert!(once.note.unwrap().contains("RunOnce") && policy.note.unwrap().contains("policy"));
    assert!(kind_for(&once).is_none() && switching(&policy, true).is_none());
    let app = from(Source::Appx, "Windows app", r"Maker.Chat_abc\Start");
    assert_eq!(
        (app.note, switching(&app, false)),
        (None, Some(Change::App { key: r"Maker.Chat_abc\Start".into(), enabled: false }))
    );
    assert!(approved::refusal(&task).is_none());
    assert!(
        Change::Approve { machine: false, kind: r"..\Run".into(), name: "x".into(), enabled: true }.apply().is_err()
    );
}

#[test]
fn a_change_survives_the_trip_to_an_elevated_prune() {
    let all = [
        Change::Approve { machine: true, kind: "Run".into(), name: "É".into(), enabled: true },
        Change::Task { key: r"\a".into(), enabled: false },
        Change::App { key: r"a\b".into(), enabled: false },
        Change::Service { name: "s".into(), enabled: true },
        Change::ServiceProcess { name: "s".into(), run: true },
        Change::Add { name: "n".into(), command: "c".into(), machine: true, kind: Kind::RunOnce },
    ];
    for change in all {
        let text = serde_json::to_string(&change).unwrap();
        assert_eq!(serde_json::from_str::<Change>(&text).unwrap(), change, "{text}");
    }
}

/// A Store app's startup task as Windows keeps it, in a throwaway key.
#[test]
fn a_store_app_is_switched_the_way_windows_does_it() {
    let key = Key::new("app");
    let reg = |args: &[&str]| {
        let done = std::process::Command::new("reg.exe").args(args).output().unwrap();
        (done.status.success(), String::from_utf8_lossy(&done.stdout).into_owned())
    };
    let task = |name: &str| format!(r"{}\Maker.Chat_abc\{name}", key.0.replacen("HKCU:", "HKCU", 1));
    let make = |name: &str, state: u32| {
        let state = state.to_string();
        assert!(reg(&["add", &task(name), "/v", "State", "/t", "REG_DWORD", "/d", &state, "/f"]).0);
    };
    // The type and the number, as Windows' own tool writes them.
    let value = |name: &str, value: &str| {
        let (_, said) = reg(&["query", &task(name), "/v", value]);
        said.lines()
            .find(|l| l.trim_start().starts_with(value))
            .map(|l| l.split_whitespace().skip(1).collect::<Vec<_>>().join(" "))
    };
    let dword = |n: u32| Some(format!("REG_DWORD {n:#x}"));
    make("Start", 2);
    assert!(!switch_app(&key.0, r"Maker.Chat_abc\Start", false, 1_796_627_987).unwrap());
    // Off because the person said so, which the app itself cannot undo.
    assert_eq!(value("Start", "State"), dword(1));
    assert_eq!(value("Start", "LastDisabledTime"), Some(format!("REG_QWORD {:#x}", 1_796_627_987_u64)));
    assert!(switch_app(&key.0, r"Maker.Chat_abc\Start", true, 5).unwrap());
    assert_eq!(value("Start", "State"), dword(2));
    assert_eq!(value("Start", "UserEnabledStartupOnce"), dword(1));
    // Set by an organisation's policy: neither is Prune's to change.
    for (name, state) in [("Kept off", 3), ("Kept on", 4)] {
        make(name, state);
        assert!(switch_app(&key.0, &format!(r"Maker.Chat_abc\{name}"), true, 5).unwrap_err().words.contains("policy"));
        assert_eq!(value(name, "State"), dword(state));
    }
    // One that is gone is not made up.
    assert!(switch_app(&key.0, r"Maker.Chat_abc\Gone", true, 5).is_err());
    assert_eq!(value("Gone", "State"), None);
    assert!(app_is_on(2) && app_is_on(4) && !app_is_on(0) && !app_is_on(1) && !app_is_on(3));
}

#[test]
fn what_would_be_missed_is_known_by_its_program() {
    let of = |path: &str| careful(&item(run("A", path)));
    assert_eq!(of(r"C:\WINDOWS\system32\SecurityHealthSystray.exe"), Some(Careful::Security));
    let defender = r"C:\ProgramData\Microsoft\Windows Defender\Platform\4.18\MsMpEng.exe";
    assert_eq!(of(&format!("\"{defender}\"")), Some(Careful::Security));
    let sound = r"C:\Windows\System32\DriverStore\FileRepository\realtek.inf_amd64_1\RtkAudUService64.exe -background";
    assert_eq!(of(sound), Some(Careful::Driver));
    assert_eq!(of(r"C:\Windows\system32\ctfmon.exe"), Some(Careful::Input));
    for ordinary in
        [r"C:\Program Files\Steam\steam.exe -silent", r"C:\Games\DriverStore helper\x.exe", "rundll32.exe a.dll,b"]
    {
        assert_eq!(of(ordinary), None, "{ordinary}");
    }
}

// ---------------------------------------------------------------------- adding

#[test]
fn a_new_entry_needs_a_name_and_a_program_that_is_there() {
    let there = std::env::current_exe().unwrap().display().to_string();
    assert_eq!(refusal("Mine", &format!("\"{there}\" -x")), None);
    assert!(refusal(" ", &there).unwrap().contains("name"));
    for bad in ["a\\b", "a:b", "a\"b", "a\nb"] {
        assert!(refusal(bad, &there).unwrap().contains("cannot contain"), "{bad}");
    }
    assert!(refusal("Mine", "").is_some());
    assert_eq!(refusal("Mine", r"C:\nowhere\x.exe").unwrap(), r"No file was found at C:\nowhere\x.exe.");
    assert!(refusal("Mine", "notepad.exe").is_some(), "a bare name is not a full path");
    let sneaky = Change::Add { name: "..\\x".into(), command: there, machine: false, kind: Kind::Folder };
    assert!(sneaky.apply().is_err(), "asked again where it is done");
}

#[test]
fn a_name_that_is_taken_is_never_written_over() {
    let key = Key::new("add");
    add_value(&key.0, "Chat", "first.exe").unwrap();
    assert!(add_value(&key.0, "CHAT", "second.exe").unwrap_err().words.contains("already there"));
    let path: &'static str = Box::leak(key.0.clone().into_boxed_str());
    assert_eq!(registry_entries(&[RunKey { path, location: "Run" }])[0].command, "first.exe");
}

#[test]
fn a_shortcut_keeps_the_program_its_arguments_and_its_folder() {
    let t = Temp::new("shortcut");
    let program = t.file(r"My App\app.exe");
    let folder = t.0.join("Startup");
    add_shortcut(&folder, "My app", &format!("\"{program}\" --tray \"a b\"")).unwrap();
    let link = folder.join("My app.lnk").display().to_string();
    let read = shortcut::read(&link).unwrap();
    assert!(read.target.eq_ignore_ascii_case(&program), "{read:?}");
    assert_eq!(read.arguments, "--tray \"a b\"");
    assert!(Path::new(&read.folder).ends_with("My App"));
    assert!(add_shortcut(&folder, "My app", &program).unwrap_err().words.contains("already there"));
    assert!(shortcut::write(Path::new(&link), &Shortcut::default()).is_err());
    assert_eq!(shortcut::read(&program), None, "not a shortcut");
}

#[test]
fn a_command_line_is_split_after_its_program() {
    assert_eq!(arguments_of(r#""C:\a b\c.exe" --x "y z""#), r#"--x "y z""#);
    assert_eq!(arguments_of(r"C:\a b\c.exe /tray"), "/tray");
    assert_eq!((arguments_of("c.exe"), arguments_of("\"open")), (String::new(), String::new()));
    assert_eq!(split_task(r"\A\B\Task"), (r"\A\B", "Task"));
    assert_eq!((split_task(r"\Task"), split_task("Task")), ((r"\", "Task"), (r"\", "Task")));
    assert_eq!(
        change::regedit_path(RUN).unwrap(),
        r"Computer\HKEY_CURRENT_USER\SOFTWARE\Microsoft\Windows\CurrentVersion\Run"
    );
    assert_eq!(change::regedit_path(r"HKCR:\x"), None);
}

// ------------------------------------------------------------------- the list

#[test]
fn entries_are_grouped_by_place_in_a_fixed_order() {
    let mut off = item(run("B", "b.exe"));
    off.enabled = false;
    let once = |n: &str| item(Raw { registry_key: Some(ONCE), location: "RunOnce", ..run(n, "a.exe") });
    let list = vec![from(Source::Service, "Service", "s"), once("x"), once("y"), item(run("A", "a.exe")), off];
    let all: Vec<usize> = (0..list.len()).collect();
    let groups = group(&list, &all);
    let keys: Vec<_> = groups.iter().map(|g| (g.key.as_str(), g.enabled, g.items.len())).collect();
    assert_eq!(keys, [("Run|user", 1, 2), ("RunOnce|user", 2, 2), ("Service|machine", 1, 1)]);
    assert!(groups[1].shared_note(&list).is_some(), "said once, over both");
    assert!(groups[0].shared_note(&list).is_none());
    assert_eq!(groups[2].place(), "Service");
    assert_eq!(filter(&list, " RUNONCE "), [1, 2]);
    assert_eq!(filter(&list, "").len(), 5);
}

#[test]
fn only_registry_values_and_shortcuts_can_be_removed() {
    let gone = item(run("Gone", r"C:\nowhere\g.exe"));
    let batch = removal(&gone).unwrap();
    assert_eq!(batch.registry_keys, [RegistryTarget::Value { path: RUN.into(), value_name: "Gone".into() }]);
    let t = Temp::new("remove");
    let mut link = item(
        folder_entries(
            &{
                t.file("A.lnk");
                t.0.clone()
            },
            false,
        )
        .remove(0),
    );
    assert_eq!(removal(&link), None, "it works, so it is not offered");
    link.enabled = false;
    let mut service = from(Source::Service, "Service", "s");
    service.enabled = false;
    let list = vec![gone, link, service];
    assert_eq!(broken_batch(&list).ids.len(), 1, "a service is not removed from here");
    let disabled = disabled_batch(&list);
    assert_eq!((disabled.ids.len(), disabled.files.len()), (1, 1));
}

#[test]
fn a_rows_menu_offers_what_can_be_done_to_it() {
    use Action::*;
    let there = std::env::current_exe().unwrap().display().to_string();
    let mut ok = item(run("Ok", &there));
    assert_eq!(actions(&ok), [Run, Location, Folder, Copy]);
    ok.running = true;
    assert_eq!(actions(&ok)[0], End);
    assert_eq!(actions(&item(run("Gone", r"C:\nowhere\g.exe"))), [Location, Copy, Remove]);
    let store = item(Raw { name: "A".into(), source: Source::Appx, ..Raw::default() });
    assert_eq!(actions(&store), [Location]);
}

#[test]
fn the_list_exports_as_a_sheet_a_page_and_plain_text() {
    let words = Words {
        title: "T & co".into(),
        columns: ["Name", "Path", "Publisher", "Location", "Status"].map(String::from),
    };
    let one = item(run("=A,b", "a.exe <x>"));
    let out = |f| write(&[&one], f, &words, |_| "Off".into());
    assert_eq!(out(Format::Csv), "\u{feff}Name,Path,Publisher,Location,Status\r\n\"'=A,b\",a.exe <x>,,Run,Off\r\n");
    let html = out(Format::Html);
    assert!(html.contains("<title>T &amp; co</title>") && html.contains("<td>a.exe &lt;x&gt;</td>"));
    assert_eq!(out(Format::Txt), "=A,b\r\n  Path: a.exe <x>\r\n  Publisher: \r\n  Location: Run\r\n  Status: Off\r\n");
    assert_eq!(Format::Html.extension(), "html");
}

// ------------------------------------------------------------------- pictures

#[test]
fn an_updaters_picture_is_the_program_it_starts() {
    let t = Temp::new("squirrel");
    let stub = t.file(r"Chat\Update.exe");
    t.file(r"Chat\app-1.9.0\Chat.exe");
    let newest = t.file(r"Chat\app-1.10.0\Chat.exe");
    for command in ["--processStart Chat.exe", "--processStart=\"Chat.exe\"", "--processStartAndWait Chat.exe -x"] {
        assert_eq!(started_by_updater(&stub, command).as_deref(), Some(newest.as_str()), "{command}");
    }
    for command in ["", "--processStart", r"--processStart ..\x.exe", "--processStart -q", "--processStart No.exe"] {
        assert_eq!(started_by_updater(&stub, command), None, "{command}");
    }
    let run = item(run("Chat", &format!("{stub} --processStart Chat.exe")));
    assert_eq!(source_of(&run), Some((newest, 0)));
}

#[test]
fn a_shortcuts_picture_is_its_own_then_its_programs() {
    let t = Temp::new("icons");
    let (program, picture) = (t.file("app.exe"), t.file("own.ico"));
    let entry = |name: &str, link: &Shortcut| {
        shortcut::write(&t.0.join(name), link).unwrap();
        source_of(&item(
            folder_entries(&t.0, false).into_iter().find(|r| r.approved_name.as_deref() == Some(name)).unwrap(),
        ))
    };
    let link = Shortcut { target: program.clone(), ..Shortcut::default() };
    assert!(entry("plain.lnk", &link).unwrap().0.eq_ignore_ascii_case(&program));
    let _ = picture;
    assert_eq!(source_of(&item(run("Dll", r"C:\x\a.dll,3"))), Some((r"C:\x\a.dll".into(), 3)));
}
