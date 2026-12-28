//! Running a program's own uninstaller: `uninstall.test.js`,
//! `uninstall.spawn.test.js` and the `/uninstall` route's tests
//! (`routes/uninstall.test.js`, `.chromium`, `.preUninstall`). Nothing here
//! runs a real uninstaller: the spawner is handed in, and the real ones
//! run `cmd.exe` on a throwaway script.
#![cfg(windows)]

use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::time::Duration;

use prune_core::programs::model::Program;
use prune_core::settings::Settings;
use prune_core::uninstall::foreground::{descendants, pick_window};
use prune_core::uninstall::model::{PreStep, UninstallEvent as E};
use prune_core::uninstall::options::{UninstallOptions, from_settings};
use prune_core::uninstall::pre::PreOutcome;
use prune_core::uninstall::run::{
    RunHooks, Settle, Target, UninstallSystem, cmd_spawn, quote_program, run_uninstaller_with, uninstall_program_with,
    wizard_expected,
};
use prune_core::uninstall::wizard::{Handover, WizardEvent};
use serde_json::json;

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn dir() -> Dir {
    static N: AtomicU64 = AtomicU64::new(0);
    let p =
        std::env::temp_dir().join(format!("PruneTest {:x}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    Dir(p)
}
/// Runs `cmd.exe /c exit <code>` whatever command it is handed.
fn exits(code: i32) -> impl Fn(&str) -> io::Result<Child> {
    move |_| {
        Command::new(prune_core::system::system_program("cmd.exe").unwrap())
            .args(["/d", "/c", &format!("exit {code}")])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
    }
}
fn target(u: &str) -> Target {
    Target { uninstall_string: Some(u.into()), quiet_uninstall_string: None, running: None }
}
fn collect() -> (Mutex<Vec<E>>,) {
    (Mutex::new(Vec::new()),)
}
fn no_fg(_: u32) {}
fn no_wizard(_: u32, _: Sender<WizardEvent>) {
    panic!("started the wizard automation")
}

// --------------------------------------------------------- the runner

#[test]
fn refuses_at_once_when_there_is_no_uninstall_string() {
    let spawned = |_: &str| -> io::Result<Child> { panic!("spawned") };
    let hooks = RunHooks { spawn: &spawned, foreground: &no_fg, wizard: &no_wizard };
    let t = Target { uninstall_string: None, ..target("") };
    let err = run_uninstaller_with(&t, false, &|_| {}, &hooks).unwrap_err();
    assert!(err.contains("no registered uninstall command"), "{err}");
}

#[test]
fn says_running_with_the_resolved_command_then_exited_with_the_code() {
    let (events,) = collect();
    let seen = RefCell::new(String::new());
    let spawn = |c: &str| {
        *seen.borrow_mut() = c.to_owned();
        exits(0)(c)
    };
    let fg = Mutex::new(Vec::new());
    let foreground = |pid: u32| fg.lock().unwrap().push(pid);
    let code = run_uninstaller_with(
        &target("MsiExec.exe /X{GUID}"),
        false,
        &|e| events.lock().unwrap().push(e),
        &RunHooks { spawn: &spawn, foreground: &foreground, wizard: &no_wizard },
    )
    .unwrap();
    assert_eq!(code, Some(0));
    assert_eq!(*seen.borrow(), "MsiExec.exe /X{GUID} /qn /norestart");
    let events = events.into_inner().unwrap();
    assert_eq!(events[0], E::Running { command: "MsiExec.exe /X{GUID} /qn /norestart".into() });
    assert_eq!(events[1], E::Exited { code: Some(0), stderr: None });
    assert_eq!(fg.lock().unwrap().len(), 1, "hunts for the window once it has a PID");
}

#[test]
fn captures_stderr_and_passes_the_exit_code_through() {
    let (events,) = collect();
    let spawn = |_: &str| {
        Command::new(prune_core::system::system_program("cmd.exe").unwrap())
            .args(["/d", "/c", "echo a warning 1>&2 & exit 1603"])
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
    };
    let code = run_uninstaller_with(
        &target("MsiExec.exe /X{GUID}"),
        false,
        &|e| events.lock().unwrap().push(e),
        &RunHooks { spawn: &spawn, foreground: &no_fg, wizard: &no_wizard },
    )
    .unwrap();
    assert_eq!(code, Some(1603));
    assert_eq!(events.into_inner().unwrap()[1], E::Exited { code: Some(1603), stderr: Some("a warning".into()) });
}

#[test]
fn reports_a_launch_failure() {
    let spawn = |_: &str| -> io::Result<Child> { Err(io::Error::new(io::ErrorKind::NotFound, "ENOENT")) };
    let err = run_uninstaller_with(
        &target("bad command"),
        false,
        &|_| {},
        &RunHooks { spawn: &spawn, foreground: &no_fg, wizard: &no_wizard },
    )
    .unwrap_err();
    assert!(err.starts_with("Failed to launch uninstaller: ") && err.contains("ENOENT"), "{err}");
}

#[test]
fn the_wizard_is_answered_only_for_what_cannot_be_made_silent_and_only_when_asked() {
    assert!(wizard_expected(&target(r#""C:/nowhere/custom-uninstaller.exe""#), true));
    assert!(!wizard_expected(&target(r#""C:/nowhere/custom-uninstaller.exe""#), false));
    assert!(!wizard_expected(&target("MsiExec.exe /X{GUID}"), true));
    let quiet = Target {
        quiet_uninstall_string: Some(r#""C:/nowhere/u.exe" /quiet"#.into()),
        ..target(r#""C:/nowhere/u.exe""#)
    };
    assert!(!wizard_expected(&quiet, true));
}

#[test]
fn answers_the_wizard_of_an_uninstaller_it_cannot_make_silent_when_asked_to() {
    let (events,) = collect();
    let started = Mutex::new(Vec::new());
    let wizard = |pid: u32, tx: Sender<WizardEvent>| {
        started.lock().unwrap().push(pid);
        tx.send(WizardEvent::Answered { act: "invoke".into(), label: "Next".into(), window: "Setup".into() }).unwrap();
        tx.send(WizardEvent::Handover { reason: Handover::Personal, window: "Setup".into() }).unwrap();
    };
    let fg = |_: u32| panic!("the observer brings its own window forward");
    let spawn = exits(0);
    let t = target(r#""C:/nowhere/custom-uninstaller.exe""#);
    run_uninstaller_with(
        &t,
        true,
        &|e| events.lock().unwrap().push(e),
        &RunHooks { spawn: &spawn, foreground: &fg, wizard: &wizard },
    )
    .unwrap();
    assert_eq!(started.lock().unwrap().len(), 1);
    let events = events.into_inner().unwrap();
    assert!(events.contains(&E::Wizard(WizardEvent::Answered {
        act: "invoke".into(),
        label: "Next".into(),
        window: "Setup".into()
    })));
    assert!(events.contains(&E::Wizard(WizardEvent::Handover { reason: Handover::Personal, window: "Setup".into() })));
    assert!(matches!(events.last(), Some(E::Exited { .. })));
}

#[test]
fn leaves_the_wizard_alone_for_a_command_that_is_already_silent() {
    let spawn = exits(0);
    let fg = Mutex::new(0);
    let foreground = |_: u32| *fg.lock().unwrap() += 1;
    for t in [
        target("MsiExec.exe /X{GUID}"),
        Target {
            quiet_uninstall_string: Some(r#""C:/nowhere/u.exe" /quiet"#.into()),
            ..target(r#""C:/nowhere/u.exe""#)
        },
    ] {
        run_uninstaller_with(
            &t,
            true,
            &|_| {},
            &RunHooks { spawn: &spawn, foreground: &foreground, wizard: &no_wizard },
        )
        .unwrap();
    }
    assert_eq!(*fg.lock().unwrap(), 2);
}

// --------------------------------------------------- the real cmd.exe

fn script(d: &Dir) -> (PathBuf, PathBuf) {
    let marker = d.0.join("args.txt");
    let script = d.0.join("u.cmd");
    fs::write(&script, format!("@echo %*> \"{}\"\r\n", marker.display())).unwrap();
    (script, marker)
}

#[test]
fn starts_an_uninstaller_whose_quoted_path_contains_a_space_and_passes_its_flags() {
    let d = dir();
    let (script, marker) = script(&d);
    let (events,) = collect();
    let t = target(&format!("\"{}\" --uninstall-product=valorant --uninstall-patchline=live", script.display()));
    let code = run_uninstaller_with(
        &t,
        false,
        &|e| events.lock().unwrap().push(e),
        &RunHooks { spawn: &cmd_spawn, foreground: &no_fg, wizard: &no_wizard },
    )
    .unwrap();
    assert_eq!(code, Some(0));
    assert!(events.into_inner().unwrap().contains(&E::Exited { code: Some(0), stderr: None }));
    assert!(fs::read_to_string(&marker).unwrap().contains("--uninstall-product=valorant --uninstall-patchline=live"));
}

#[test]
fn passes_a_quoted_argument_that_itself_contains_a_space_and_an_ampersand() {
    let d = dir();
    let (script, marker) = script(&d);
    let t = target(&format!(r#""{}" "C:\Some Folder\a & b.txt""#, script.display()));
    assert_eq!(
        run_uninstaller_with(
            &t,
            false,
            &|_| {},
            &RunHooks { spawn: &cmd_spawn, foreground: &no_fg, wizard: &no_wizard }
        )
        .unwrap(),
        Some(0)
    );
    assert!(fs::read_to_string(&marker).unwrap().contains(r#""C:\Some Folder\a & b.txt""#));
}

#[test]
fn reports_the_real_path_in_its_error_when_the_uninstaller_is_missing() {
    let d = dir();
    let missing = d.0.join("missing uninstaller.exe");
    let (events,) = collect();
    let t = target(&format!("\"{}\" /S", missing.display()));
    let code = run_uninstaller_with(
        &t,
        false,
        &|e| events.lock().unwrap().push(e),
        &RunHooks { spawn: &cmd_spawn, foreground: &no_fg, wizard: &no_wizard },
    )
    .unwrap();
    assert_ne!(code, Some(0));
    let stderr = events.into_inner().unwrap().into_iter().find_map(|e| match e {
        E::Exited { stderr, .. } => stderr,
        _ => None,
    });
    let stderr = stderr.unwrap_or_default();
    assert!(stderr.contains(&missing.display().to_string()), "{stderr}");
    assert!(!stderr.contains("\\\""), "{stderr}");
}

// ------------------------------------------------------ the window hunt

#[test]
fn follows_the_whole_process_tree_including_a_relaunched_child() {
    let tree = descendants(&[(1, 0), (10, 1), (11, 10), (12, 99), (13, 11)], 1);
    let mut got: Vec<u32> = tree.into_iter().collect();
    got.sort();
    assert_eq!(got, vec![1, 10, 11, 13]);
    assert!(descendants(&[(5, 0)], 1).is_empty(), "a tree that is gone is empty");
}

#[test]
fn picks_a_visible_titled_window_of_the_tree_only() {
    let tree = descendants(&[(1, 0), (10, 1)], 1);
    // (window, visible, title length, owner)
    let windows = [(100, true, 5, 99), (101, false, 5, 10), (102, true, 0, 10), (103, true, 7, 10)];
    assert_eq!(pick_window(&windows, &tree), Some(103));
    assert_eq!(pick_window(&windows[..3], &tree), None);
}

#[test]
fn stops_hunting_at_once_when_the_tree_is_gone() {
    let mut child = exits(0)("").unwrap();
    let pid = child.id();
    child.wait().unwrap();
    let start = std::time::Instant::now();
    prune_core::uninstall::foreground::bring_to_front(pid, std::time::Duration::from_secs(10));
    assert!(start.elapsed() < std::time::Duration::from_secs(2));
}

// ------------------------------------------------------- the whole run

struct World {
    before: Vec<Program>,
    after: Vec<Program>,
    calls: Mutex<u32>,
    running_asked: Mutex<Vec<String>>,
    running: Option<bool>,
    pre_stop: Option<String>,
    spawned: Mutex<Vec<String>>,
}
fn world(programs: Vec<Program>) -> World {
    World {
        after: programs.clone(),
        before: programs,
        calls: Mutex::new(0),
        running_asked: Mutex::new(vec![]),
        running: None,
        pre_stop: None,
        spawned: Mutex::new(vec![]),
    }
}
fn program(id: &str, u: Option<&str>) -> Program {
    Program {
        id: id.into(),
        name: id.into(),
        uninstall_string: u.map(Into::into),
        registry_key: Some(format!(r"HKLM\Software\Microsoft\Windows\CurrentVersion\Uninstall\{id}")),
        ..Program::default()
    }
}
fn run(w: &World, id: &str, opts: &UninstallOptions, exit: i32) -> (Result<(), String>, Vec<E>) {
    let list = || {
        let mut n = w.calls.lock().unwrap();
        *n += 1;
        if *n % 2 == 1 { w.before.clone() } else { w.after.clone() }
    };
    let running = |folder: &str| {
        w.running_asked.lock().unwrap().push(folder.to_owned());
        w.running
    };
    let pre = |name: &str, _: &UninstallOptions, on: &dyn Fn(E)| {
        assert_eq!(name, w.before.iter().find(|p| p.id == id).unwrap().name);
        on(E::PreUninstall(PreStep::RegistryBackup));
        match &w.pre_stop {
            Some(reason) => PreOutcome { proceed: false, reason: Some(reason.clone()) },
            None => PreOutcome { proceed: true, reason: None },
        }
    };
    let spawn = |c: &str| {
        w.spawned.lock().unwrap().push(c.to_owned());
        exits(exit)(c)
    };
    let events = Mutex::new(Vec::new());
    let sys = UninstallSystem {
        list: &list,
        is_running_under: &running,
        pre: &pre,
        hooks: RunHooks { spawn: &spawn, foreground: &no_fg, wizard: &no_wizard },
        settle: Settle::NONE,
    };
    let r = uninstall_program_with(id, opts, &|e| events.lock().unwrap().push(e), &sys);
    (r, events.into_inner().unwrap())
}
fn defaults() -> UninstallOptions {
    from_settings(&Settings::default())
}

#[test]
fn runs_the_command_the_registry_holds_reading_it_fresh_each_time() {
    let w = world(vec![program("Thing", Some(r#""C:\Program Files\Thing\uninst.exe" /S"#))]);
    let (r, _) = run(&w, "Thing", &defaults(), 0);
    r.unwrap();
    let (r, _) = run(&w, "Thing", &defaults(), 0);
    r.unwrap();
    assert_eq!(*w.spawned.lock().unwrap(), vec![r#""C:\Program Files\Thing\uninst.exe" /S"#; 2]);
    assert_eq!(*w.calls.lock().unwrap(), 4, "before and after, every time");
}

#[test]
fn refuses_before_anything_starts() {
    let w = world(vec![program("No Uninstaller", None)]);
    assert_eq!(run(&w, "", &defaults(), 0).0.unwrap_err(), "programId is required.");
    let (r, events) = run(&w, "Gone", &defaults(), 0);
    assert_eq!(r.unwrap_err(), "\"Gone\" is no longer in the uninstall registry.");
    assert!(events.is_empty());
    assert_eq!(
        run(&w, "No Uninstaller", &defaults(), 0).0.unwrap_err(),
        "No Uninstaller has no registered uninstall command."
    );
    assert!(w.spawned.lock().unwrap().is_empty());
}

#[test]
fn reports_progress_in_order_and_a_non_zero_exit_without_calling_it_a_failure() {
    let mut w = world(vec![program("Msi App", Some("MsiExec.exe /X{GUID}"))]);
    w.after = vec![];
    let (r, events) = run(&w, "Msi App", &defaults(), 1603);
    r.unwrap();
    assert_eq!(events[0], E::PreUninstall(PreStep::RegistryBackup));
    assert!(matches!(&events[1], E::Running { command } if command.contains("MsiExec.exe /X{GUID}")));
    assert_eq!(events[2], E::Exited { code: Some(1603), stderr: None });
    assert_eq!(events[3], E::Done { code: Some(1603), still_installed: Some(false) });
}

#[test]
fn says_still_installed_when_the_registry_still_lists_it() {
    let w = world(vec![program("Thing", Some(r#""C:\nowhere\uninst.exe""#))]);
    let (_, events) = run(&w, "Thing", &defaults(), 0);
    assert_eq!(events.last(), Some(&E::Done { code: Some(0), still_installed: Some(true) }));
}

fn settling(still_listed_for: usize, settle: Settle, exit: i32) -> (Vec<E>, usize) {
    let w = world(vec![program("Thing", Some(r#""C:\nowhere\uninst.exe""#))]);
    let reads = Mutex::new(0usize);
    // The first read is the one before the uninstall; each read after it
    // lists the entry until `still_listed_for` of them have gone by.
    let list = || {
        let mut n = reads.lock().unwrap();
        *n += 1;
        if *n == 1 || *n <= 1 + still_listed_for { w.before.clone() } else { vec![] }
    };
    let spawn = |c: &str| exits(exit)(c);
    let events = Mutex::new(Vec::new());
    let sys = UninstallSystem {
        list: &list,
        is_running_under: &|_| None,
        pre: &|_, _, _| PreOutcome { proceed: true, reason: None },
        hooks: RunHooks { spawn: &spawn, foreground: &no_fg, wizard: &no_wizard },
        settle,
    };
    uninstall_program_with("Thing", &defaults(), &|e| events.lock().unwrap().push(e), &sys).unwrap();
    let n = *reads.lock().unwrap();
    (events.into_inner().unwrap(), n)
}

#[test]
fn waits_for_an_uninstaller_that_hands_off_to_a_copy_of_itself() {
    // 7-Zip's uninstaller exits at once and its temp copy removes the entry a
    // few seconds later: still listed on the first reads, gone on the fourth.
    let settle = Settle { grace: Duration::from_secs(5), every: Duration::from_millis(10) };
    let (events, reads) = settling(3, settle, 0);
    assert_eq!(events.last(), Some(&E::Done { code: Some(0), still_installed: Some(false) }));
    assert_eq!(reads, 5, "one before, three still listed, one gone");
}

/// An uninstaller that starts a helper and exits at once, with its entry
/// already gone. The helper works on for about `seconds`, then writes `file`.
fn hands_off_to_a_helper(d: &Dir, seconds: u32, settle: Settle) -> (Vec<E>, bool, Duration) {
    let done = d.0.join("done.txt");
    let helper = d.0.join("helper.cmd");
    let ping = prune_core::system::system_program("ping.exe").unwrap();
    let script =
        format!("@\"{}\" -n {} 127.0.0.1 >nul\r\n@echo x>\"{}\"\r\n", ping.display(), seconds + 1, done.display());
    fs::write(&helper, script).unwrap();
    let w = world(vec![program("Thing", Some(r#""C:\nowhere\uninst.exe""#))]);
    let first = Mutex::new(true);
    let list = || if std::mem::take(&mut *first.lock().unwrap()) { w.before.clone() } else { vec![] };
    let spawn = |_: &str| cmd_spawn(&format!("start \"\" /b cmd.exe /d /c \"{}\"", helper.display()));
    let events = Mutex::new(Vec::new());
    let sys = UninstallSystem {
        list: &list,
        is_running_under: &|_| None,
        pre: &|_, _, _| PreOutcome { proceed: true, reason: None },
        hooks: RunHooks { spawn: &spawn, foreground: &no_fg, wizard: &no_wizard },
        settle,
    };
    let started = std::time::Instant::now();
    uninstall_program_with("Thing", &defaults(), &|e| events.lock().unwrap().push(e), &sys).unwrap();
    (events.into_inner().unwrap(), done.exists(), started.elapsed())
}

#[test]
fn is_not_done_while_a_helper_the_uninstaller_started_still_works() {
    // Firefox's and Notepad++'s: the entry goes first, the folders (and the
    // Mozilla service's own entry) up to a second later. A scan in between
    // listed folders that were about to go and missed the ones that stayed.
    let settle = Settle { grace: Duration::from_secs(20), every: Duration::from_millis(10) };
    let (events, finished, _) = hands_off_to_a_helper(&dir(), 2, settle);
    assert_eq!(events.last(), Some(&E::Done { code: Some(0), still_installed: Some(false) }));
    assert!(finished, "done was said while the helper was still working");
}

#[test]
fn a_helper_that_stays_holds_it_up_no_longer_than_the_grace() {
    let settle = Settle { grace: Duration::from_millis(300), every: Duration::from_millis(10) };
    let d = dir();
    let (events, finished, took) = hands_off_to_a_helper(&d, 5, settle);
    assert_eq!(events.last(), Some(&E::Done { code: Some(0), still_installed: Some(false) }));
    assert!(!finished && took < Duration::from_secs(4), "{took:?}");
    // The helper still runs from the folder: let it end before that goes.
    for _ in 0..200 {
        if d.0.join("done.txt").exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn stops_waiting_and_says_still_installed_when_the_entry_never_goes() {
    let settle = Settle { grace: Duration::from_millis(60), every: Duration::from_millis(10) };
    let (events, reads) = settling(usize::MAX / 2, settle, 0);
    assert_eq!(events.last(), Some(&E::Done { code: Some(0), still_installed: Some(true) }));
    assert!(reads > 2, "it looked again before giving up: {reads}");
}

#[test]
fn does_not_wait_after_a_failure_or_a_cancelled_wizard() {
    // A non-zero exit leaves the entry for good; waiting would only hold the
    // dialog (and each program of a batch) for the whole grace period.
    let settle = Settle { grace: Duration::from_secs(30), every: Duration::from_millis(10) };
    let started = std::time::Instant::now();
    let (events, reads) = settling(usize::MAX / 2, settle, 2);
    assert_eq!(events.last(), Some(&E::Done { code: Some(2), still_installed: Some(true) }));
    assert_eq!(reads, 2, "one before, one after, no waiting");
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn never_starts_the_uninstaller_when_a_step_says_stop() {
    let mut w = world(vec![program("Thing", Some(r#""C:\nowhere\uninst.exe""#))]);
    w.pre_stop = Some("The registry backup failed, so the uninstall did not run: disk full".into());
    let (r, events) = run(&w, "Thing", &defaults(), 0);
    r.unwrap();
    assert!(w.spawned.lock().unwrap().is_empty());
    assert_eq!(
        events.last(),
        Some(&E::Error("The registry backup failed, so the uninstall did not run: disk full".into()))
    );
    assert!(!events.iter().any(|e| matches!(e, E::Done { .. })));
}

#[test]
fn a_launch_failure_is_an_error_event_and_no_done() {
    let w = world(vec![program("Thing", Some(r#""C:\nowhere\uninst.exe""#))]);
    let list = || w.before.clone();
    let spawn = |_: &str| -> io::Result<Child> { Err(io::Error::other("ENOENT")) };
    let events = Mutex::new(Vec::new());
    let sys = UninstallSystem {
        list: &list,
        is_running_under: &|_| None,
        pre: &|_, _, _| PreOutcome { proceed: true, reason: None },
        hooks: RunHooks { spawn: &spawn, foreground: &no_fg, wizard: &no_wizard },
        settle: Settle::NONE,
    };
    uninstall_program_with("Thing", &defaults(), &|e| events.lock().unwrap().push(e), &sys).unwrap();
    let events = events.into_inner().unwrap();
    assert!(matches!(events.last(), Some(E::Error(m)) if m.contains("ENOENT")));
    assert!(!events.iter().any(|e| matches!(e, E::Done { .. })));
}

// ---------------------------------------- the running check for a browser

fn brave(d: &Dir) -> Program {
    let setup = d.0.join(r"BraveSoftware\Brave-Browser\Application\152.1.94.121\Installer\setup.exe");
    fs::create_dir_all(setup.parent().unwrap()).unwrap();
    fs::write(&setup, b"MZ....force-uninstall....").unwrap();
    program("Brave", Some(&format!("\"{}\" --uninstall --system-level", setup.display())))
}

#[test]
fn asks_whether_a_browser_is_running_in_its_application_folder_and_passes_the_answer_through() {
    let d = dir();
    let app = d.0.join(r"BraveSoftware\Brave-Browser\Application").display().to_string().to_lowercase();
    for (running, forced) in [(Some(false), true), (Some(true), false), (None, false)] {
        let mut w = world(vec![brave(&d)]);
        w.running = running;
        run(&w, "Brave", &defaults(), 0).0.unwrap();
        assert_eq!(*w.running_asked.lock().unwrap(), vec![app.clone()]);
        assert_eq!(w.spawned.lock().unwrap()[0].ends_with("--force-uninstall"), forced, "{running:?}");
    }
}

#[test]
fn does_not_ask_for_a_program_that_is_not_chromium_or_for_edge() {
    let edge = program(
        "Edge",
        Some(
            r#""C:\Program Files (x86)\Microsoft\Edge\Application\152.0.4191.66\Installer\setup.exe" --uninstall --msedge --channel=stable --system-level --verbose-logging"#,
        ),
    );
    let w = world(vec![program("Thing", Some(r#""C:\nowhere\uninst.exe" /S"#)), edge]);
    run(&w, "Thing", &defaults(), 0).0.unwrap();
    run(&w, "Edge", &defaults(), 0).0.unwrap();
    assert!(w.running_asked.lock().unwrap().is_empty());
}

#[test]
fn reads_answer_wizards_only_as_a_literal_true() {
    let mut s = Settings::default();
    s.set_rest("answerUninstallWizards", json!(true));
    assert!(from_settings(&s).answer_wizards);
    s.set_rest("answerUninstallWizards", json!("yes"));
    assert!(!from_settings(&s).answer_wizards);
}

/// Steam, WinRAR and Canon register their path without quotes. cmd.exe cut it
/// at the first space, so their uninstallers never started (2026-12-25).
#[test]
fn starts_an_uninstaller_whose_unquoted_path_contains_a_space() {
    let d = dir();
    let folder = d.0.join("Program Files (x86) & more");
    fs::create_dir_all(&folder).unwrap();
    let marker = d.0.join("args.txt");
    let script = folder.join("un install.cmd");
    fs::write(&script, format!("@echo %*> \"{}\"\r\n", marker.display())).unwrap();
    // What Windows would try first, and must not be run instead.
    fs::write(d.0.join("Program.cmd"), "@exit 7\r\n").unwrap();
    let code = run_uninstaller_with(
        &target(&format!(r#"{} -R "a b""#, script.display())),
        false,
        &|_| {},
        &RunHooks { spawn: &cmd_spawn, foreground: &no_fg, wizard: &no_wizard },
    );
    assert_eq!(code.unwrap(), Some(0));
    assert!(fs::read_to_string(&marker).unwrap().contains(r#"-R "a b""#));
}

#[test]
fn quotes_only_a_program_that_is_there_and_needs_it() {
    let d = dir();
    let spaced = d.0.join("with space.exe");
    fs::write(&spaced, "").unwrap();
    let spaced = spaced.display().to_string();
    let plain = format!(r"{}\System32\whoami.exe", std::env::var("SystemRoot").unwrap());
    assert_eq!(quote_program(&format!("{spaced} /S")), format!("\"{spaced}\" /S"));
    assert_eq!(quote_program(&spaced), format!("\"{spaced}\""));
    let bare = spaced.trim_end_matches(".exe");
    assert_eq!(quote_program(&format!("{bare} /S")), format!("\"{bare}\" /S"));
    for as_it_is in [
        format!("\"{spaced}\" /S"),
        format!("{plain} /S {spaced}x"),
        r"C:\No Such Folder\gone.exe /S".to_owned(),
        "MsiExec.exe /X{90120000-0000-0000-0000-0000000FF1CE}".to_owned(),
        r"rundll32.exe C:\Some Folder\x.dll,Uninstall".to_owned(),
    ] {
        assert_eq!(quote_program(&as_it_is), as_it_is);
    }
}
