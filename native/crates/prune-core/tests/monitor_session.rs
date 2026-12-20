//! The monitor's state machine, with everything outside it faked
//! (`installMonitor.test.js`): no installer runs and the machine is not read.
#![cfg(windows)]

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use prune_core::monitor::files::{Added, FileDiff, FileSnapshot};
use prune_core::monitor::session::{Deps, Launched, Monitor, State, Status, validate_installer};
use prune_core::monitor::snapshot::{SystemState, UninstallEntry};
use prune_core::monitor::traces::Trace;

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn installer(tag: &str, ext: &str) -> (Dir, String) {
    static N: AtomicU64 = AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!(
        "PruneTest-mons-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&p).unwrap();
    let file = p.join(format!("AcmeStudio_setup.{ext}"));
    fs::write(&file, b"MZ").unwrap();
    (Dir(p), file.display().to_string())
}

/// What the fakes saw and what they will answer.
struct World {
    clock: Arc<AtomicU64>,
    launched: Arc<Mutex<Vec<String>>>,
    exit: Arc<Mutex<Option<Sender<Launched>>>>,
    saved: Arc<Mutex<Vec<Trace>>>,
    states: Arc<AtomicUsize>,
    fail_snapshot: bool,
    fail_save: bool,
    truncated: bool,
    new_entries: Vec<UninstallEntry>,
}

impl World {
    fn new() -> World {
        World {
            clock: Arc::new(AtomicU64::new(1_000)),
            launched: Arc::default(),
            exit: Arc::default(),
            saved: Arc::default(),
            states: Arc::default(),
            fail_snapshot: false,
            fail_save: false,
            truncated: false,
            new_entries: vec![UninstallEntry {
                key: r"HKEY_LOCAL_MACHINE\U\Acme".into(),
                ps_key: r"HKLM:\U\Acme".into(),
                name: "Acme Studio".into(),
                ..Default::default()
            }],
        }
    }

    fn monitor(&self) -> Monitor {
        let (states, clock) = (self.states.clone(), self.clock.clone());
        let (new_entries, truncated) = (self.new_entries.clone(), self.truncated);
        let (launched, exit, saved) = (self.launched.clone(), self.exit.clone(), self.saved.clone());
        let (fail_snapshot, fail_save) = (self.fail_snapshot, self.fail_save);
        let clock2 = clock.clone();
        Monitor::new(Deps {
            capture_state: Arc::new(move || {
                // The first picture is before; later ones are after, with the new entries.
                let n = states.fetch_add(1, Ordering::SeqCst);
                if fail_snapshot && n == 0 {
                    panic!("no registry");
                }
                SystemState { uninstall: if n == 0 { vec![] } else { new_entries.clone() }, ..SystemState::default() }
            }),
            capture_files: Arc::new(FileSnapshot::default),
            diff_files: Arc::new(move |_| FileDiff {
                added: vec![Added { path: r"C:\Program Files\Acme".into(), is_directory: true, size_bytes: Some(10) }],
                modified: 2,
                truncated,
                ..FileDiff::default()
            }),
            launch: Arc::new(move |path| {
                launched.lock().unwrap().push(path.to_owned());
                let (tx, rx): (Sender<Launched>, Receiver<Launched>) = channel();
                *exit.lock().unwrap() = Some(tx);
                rx
            }),
            save: Arc::new(move |t| {
                if fail_save {
                    return Err(std::io::Error::other("disk full"));
                }
                saved.lock().unwrap().push(t.clone());
                Ok(())
            }),
            now: Arc::new(move || clock2.load(Ordering::SeqCst)),
            settle: Duration::ZERO,
            auto_finish: Duration::from_millis(20_000),
            ttl: Duration::from_secs(60),
        })
        .tap(|_| {
            let _ = &clock;
        })
    }

    /// The installer ends, after `ran` milliseconds, cleanly or not.
    fn exits(&self, ran: u64, code: i32, error: Option<&str>) {
        self.clock.fetch_add(ran, Ordering::SeqCst);
        let tx = self.exit.lock().unwrap().take().expect("an installer is running");
        tx.send(Launched { code, error: error.map(str::to_owned) }).unwrap();
    }
}

trait Tap: Sized {
    fn tap(self, f: impl FnOnce(&Self)) -> Self {
        f(&self);
        self
    }
}
impl Tap for Monitor {}

fn wait_for(m: &Monitor, want: State) -> Status {
    let started = Instant::now();
    loop {
        let s = m.status();
        if s.state == Some(want) {
            return s;
        }
        assert!(started.elapsed() < Duration::from_secs(5), "never reached {want:?}; at {:?} {:?}", s.state, s.error);
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn accepts_an_existing_exe_or_msi_by_absolute_path_and_refuses_anything_else() {
    let (_d, exe) = installer("v1", "exe");
    let (_d2, msi) = installer("v2", "msi");
    let (_d3, txt) = installer("v3", "txt");
    assert_eq!(validate_installer(&exe), None);
    assert_eq!(validate_installer(&msi), None);
    assert_eq!(validate_installer(&txt), Some("Only .exe and .msi installers can be monitored."));
    assert_eq!(validate_installer("setup.exe"), Some("Choose an installer by its full path."));
    assert_eq!(validate_installer(r"C:\nowhere\PruneTest-no-such.exe"), Some("That file does not exist."));
    assert_eq!(
        validate_installer(&std::env::temp_dir().display().to_string()),
        Some("Only .exe and .msi installers can be monitored.")
    );
}

#[test]
fn takes_the_before_picture_then_launches_the_installer_and_waits_for_it() {
    let (_d, path) = installer("a", "exe");
    let w = World::new();
    let m = w.monitor();
    assert_eq!(m.status().state, None);
    m.start(&path).unwrap();
    let s = m.status();
    assert_eq!(s.state, Some(State::Installing));
    assert_eq!(s.installer_path.as_deref(), Some(path.as_str()));
    assert_eq!(w.launched.lock().unwrap().as_slice(), std::slice::from_ref(&path));
    assert_eq!(w.states.load(Ordering::SeqCst), 1, "only the before picture so far");
}

#[test]
fn an_installer_that_ran_a_while_and_exited_cleanly_finishes_by_itself_and_saves_a_trace() {
    let (_d, path) = installer("b", "exe");
    let w = World::new();
    let m = w.monitor();
    m.start(&path).unwrap();
    w.exits(25_000, 0, None);
    let s = wait_for(&m, State::Done);
    let info = s.trace.unwrap();
    assert_eq!(info.program_name.as_deref(), Some("Acme Studio"));
    assert_eq!((info.file_count, info.registry_count), (1, 1));
    let saved = w.saved.lock().unwrap();
    assert_eq!(saved.len(), 1);
    let t = &saved[0];
    assert_eq!(t.installer, path);
    assert_eq!(t.modified_file_count, 2);
    assert_eq!(t.program.as_ref().unwrap().registry_key.as_deref(), Some(r"HKLM:\U\Acme"));
    assert_eq!(t.duration_ms, 25_000);
    assert!(!t.partial);
}

#[test]
fn a_launcher_that_exits_quickly_waits_for_done_installing() {
    let (_d, path) = installer("c", "exe");
    let w = World::new();
    let m = w.monitor();
    m.start(&path).unwrap();
    w.exits(3_000, 0, None);
    wait_for(&m, State::Exited);
    assert!(w.saved.lock().unwrap().is_empty(), "too early to trust");
    m.finish();
    assert_eq!(m.status().state, Some(State::Done));
    assert_eq!(w.saved.lock().unwrap().len(), 1);
}

#[test]
fn can_be_finished_while_the_installer_is_still_running() {
    let (_d, path) = installer("d", "exe");
    let w = World::new();
    let m = w.monitor();
    m.start(&path).unwrap();
    m.finish();
    assert_eq!(m.status().state, Some(State::Done));
    // The installer ending afterwards changes nothing.
    w.exits(1_000, 0, None);
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(m.status().state, Some(State::Done));
    assert_eq!(w.saved.lock().unwrap().len(), 1);
}

#[test]
fn records_nothing_and_says_why_when_the_installer_could_not_be_started() {
    let (_d, path) = installer("e", "exe");
    let w = World::new();
    let m = w.monitor();
    m.start(&path).unwrap();
    w.exits(10, 3, Some("The operation was canceled by the user."));
    let s = wait_for(&m, State::Failed);
    assert_eq!(s.error.as_deref(), Some("The operation was canceled by the user."));
    assert!(w.saved.lock().unwrap().is_empty());
}

#[test]
fn records_nothing_when_cancelled_and_can_start_again() {
    let (_d, path) = installer("f", "exe");
    let w = World::new();
    let m = w.monitor();
    m.start(&path).unwrap();
    m.cancel();
    assert_eq!(m.status().state, None);
    assert!(w.saved.lock().unwrap().is_empty());
    m.start(&path).unwrap();
    assert_eq!(m.status().state, Some(State::Installing));
}

#[test]
fn keeps_a_trace_with_no_program_when_the_installer_added_no_entry() {
    let (_d, path) = installer("g", "exe");
    let mut w = World::new();
    w.new_entries.clear();
    let m = w.monitor();
    m.start(&path).unwrap();
    m.finish();
    let s = m.status();
    assert_eq!(s.state, Some(State::Done));
    assert_eq!(s.trace.unwrap().program_name, None);
    assert!(w.saved.lock().unwrap()[0].program.is_none());
}

#[test]
fn marks_the_trace_partial_when_a_snapshot_ran_out_of_budget() {
    let (_d, path) = installer("h", "exe");
    let mut w = World::new();
    w.truncated = true;
    let m = w.monitor();
    m.start(&path).unwrap();
    m.finish();
    assert!(m.status().trace.unwrap().partial);
}

#[test]
fn allows_one_monitored_install_at_a_time() {
    let (_d, path) = installer("i", "exe");
    let w = World::new();
    let m = w.monitor();
    m.start(&path).unwrap();
    assert_eq!(m.start(&path).unwrap_err(), "A monitored install is already in progress.");
    assert_eq!(w.launched.lock().unwrap().len(), 1);
}

#[test]
fn refuses_an_installer_it_cannot_run_before_snapshotting_anything() {
    let w = World::new();
    let m = w.monitor();
    assert!(m.start(r"C:\nowhere\PruneTest-no-such.exe").is_err());
    assert_eq!(w.states.load(Ordering::SeqCst), 0);
    assert_eq!(m.status().state, None);
}

#[test]
fn an_analysis_that_fails_leaves_no_trace_and_says_so() {
    let (_d, path) = installer("j", "exe");
    let mut w = World::new();
    w.fail_save = true;
    let m = w.monitor();
    m.start(&path).unwrap();
    m.finish();
    let s = m.status();
    assert_eq!(s.state, Some(State::Failed));
    assert_eq!(s.error.as_deref(), Some("The install could not be compared: disk full"));
    assert!(w.saved.lock().unwrap().is_empty());
}
