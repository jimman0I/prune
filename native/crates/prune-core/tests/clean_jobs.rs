//! Deep Clean on a worker thread, and the clean that asks Windows for
//! administrator rights (3.x `cleanWorkerHost`, `elevatedClean` and the stream
//! routes' own tests).
//!
//! Rules point into temp folders, the lifetime total goes to a temp file, and
//! no test raises a UAC prompt: the elevated run is replaced.
#![cfg(windows)]

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};

use prune_core::clean::actions::Hooks;
use prune_core::clean::actions::wipe::{Pattern, Stopped, Wiped};
use prune_core::clean::engine::RuleProgress;
use prune_core::clean::engine::{Event, RuleResult};
use prune_core::clean::guards::{CleanGuards, Held, Removal};
use prune_core::clean::jobs::{self, ElevatedClean, Env, JobHandle};
use prune_core::clean::rules::{Rule, RuleError, normalize};
use prune_core::removal::quarantine::Store;
use prune_core::stats;
use prune_core::uninstall::elevate::{ElevatedRequest, Elevation, request_hash, serve};
use serde_json::{Value, json};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("PruneTest-{}-jobs-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
    fn p(&self, rel: &str) -> String {
        self.0.join(rel).to_string_lossy().into_owned()
    }
    fn file(&self, rel: &str, bytes: usize) {
        let path = self.0.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, vec![b'x'; bytes]).unwrap();
    }
    fn store(&self) -> Store {
        Store { root: self.0.join("quarantine"), stats: self.0.join("stats.json") }
    }
    fn total(&self) -> u64 {
        stats::read_from(&self.0.join("stats.json")).freed_bytes
    }
    /// Two rules, `a` and `b`, each a folder of the same name.
    fn rules(&self) -> Vec<Rule> {
        ["a", "b"]
            .iter()
            .map(|id| {
                normalize(json!({ "id": id, "category": "Test", "name": format!("Rule {id}"), "description": "d",
                                  "paths": [self.p(id)] }))
                .unwrap()
            })
            .collect()
    }
    fn env(&self) -> Env {
        let rules = self.rules();
        Env { store: self.store(), rules: Box::new(move || Ok(rules.clone())), installed_names: Box::new(HashSet::new) }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn delete_now() -> CleanGuards {
    CleanGuards { removal: Removal::Delete, ..CleanGuards::default() }
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

/// Short names for what came through, in order.
fn words(events: &[Event]) -> Vec<String> {
    events
        .iter()
        // How far inside a rule it is has its own test.
        .filter(|e| !matches!(e, Event::Progress { progress: RuleProgress::Remove { .. }, .. }))
        .map(|e| match e {
            Event::Start { total } => format!("start {total}"),
            Event::Scanned(r) => format!("rule {}", r.id),
            Event::Cleaned { result, .. } => format!("cleaned {}", result.id),
            Event::Progress { id, .. } => format!("progress {id}"),
            Event::ScanDone(s) => format!("done {}/{} aborted={}", s.scanned, s.total, s.aborted),
            Event::CleanDone(s) => format!("done {}/{} aborted={}", s.executed, s.total, s.aborted),
            Event::Error(m) => format!("error {m}"),
        })
        .collect()
}

fn collect(start: impl FnOnce(Box<dyn FnMut(Event) + Send>) -> JobHandle) -> Vec<Event> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&seen);
    start(Box::new(move |e| into.lock().unwrap().push(e))).join();
    std::mem::take(&mut *seen.lock().unwrap())
}

// ------------------------------------------------------------------ the thread

#[test]
fn a_scan_relays_its_events_in_order_and_ends_once() {
    let sc = Scratch::new("s1");
    sc.file("a/x", 3);
    let events = collect(|sink| jobs::start_scan_in(sc.env(), CleanGuards::default(), sink));
    assert_eq!(words(&events), ["start 2", "rule a", "rule b", "done 2/2 aborted=false"]);
}

#[test]
fn a_clean_has_its_total_recorded_before_the_end_is_told() {
    let sc = Scratch::new("s2");
    sc.file("a/x", 10);
    sc.file("b/x", 20);
    let at_done = Arc::new(Mutex::new(None));
    let (seen, stats_file) = (Arc::clone(&at_done), sc.store().stats);
    jobs::start_clean_in(sc.env(), ids(&["a", "b"]), delete_now(), move |e| {
        if matches!(e, Event::CleanDone(_)) {
            *seen.lock().unwrap() = Some(stats::read_from(&stats_file).freed_bytes);
        }
    })
    .join();
    assert_eq!(*at_done.lock().unwrap(), Some(30));
    assert_eq!(sc.total(), 30);
}

#[test]
fn what_only_moved_to_quarantine_is_not_counted_as_freed() {
    let sc = Scratch::new("s3");
    sc.file("a/x", 10);
    let events = collect(|sink| jobs::start_clean_in(sc.env(), ids(&["a"]), CleanGuards::default(), sink));
    let Some(Event::CleanDone(summary)) = events.last() else { panic!("{events:?}") };
    assert_eq!((summary.freed_bytes, summary.moved_bytes), (0, 10));
    assert_eq!(sc.total(), 0);
}

#[test]
fn totals_add_up_across_cleans() {
    let sc = Scratch::new("s4");
    for _ in 0..2 {
        sc.file("a/x", 7);
        collect(|sink| jobs::start_clean_in(sc.env(), ids(&["a"]), delete_now(), sink));
    }
    assert_eq!(sc.total(), 14);
}

#[test]
fn stop_ends_the_job_with_a_done_and_counts_the_rules_that_finished() {
    let sc = Scratch::new("s5");
    sc.file("a/x", 10);
    sc.file("b/x", 20);
    // The sink holds the job after the first rule until Stop has been pressed.
    let (first_done, wait_first) = mpsc::channel();
    let (go, wait_go) = mpsc::channel::<()>();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&seen);
    let job = jobs::start_clean_in(sc.env(), ids(&["a", "b"]), delete_now(), move |e| {
        let first = matches!(&e, Event::Cleaned { result, .. } if result.id == "a");
        into.lock().unwrap().push(e);
        if first {
            first_done.send(()).unwrap();
            wait_go.recv().unwrap();
        }
    });
    wait_first.recv().unwrap();
    job.stop();
    go.send(()).unwrap();
    job.join();
    assert_eq!(words(&seen.lock().unwrap()), ["start 2", "cleaned a", "done 1/2 aborted=true"]);
    assert_eq!(sc.total(), 10);
}

#[test]
fn rules_that_cannot_be_loaded_are_one_error_event() {
    let sc = Scratch::new("s6");
    let env = Env {
        rules: Box::new(|| Err(RuleError { id: None, message: "the rule file is not JSON".into() })),
        ..sc.env()
    };
    let events = collect(|sink| jobs::start_scan_in(env, CleanGuards::default(), sink));
    assert_eq!(events.len(), 1);
    assert!(matches!(&events[0], Event::Error(m) if m.contains("not JSON")), "{events:?}");
}

#[test]
fn a_panic_in_a_job_is_an_error_event() {
    let sc = Scratch::new("s7");
    let env = Env { rules: Box::new(|| panic!("the rules blew up")), ..sc.env() };
    let events = collect(|sink| jobs::start_clean_in(env, ids(&["a"]), delete_now(), sink));
    assert_eq!(words(&events), ["error the rules blew up"]);
}

#[test]
fn a_screen_that_throws_ends_the_job_and_what_was_freed_still_counts() {
    let sc = Scratch::new("s8");
    sc.file("a/x", 10);
    sc.file("b/x", 20);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&seen);
    jobs::start_clean_in(sc.env(), ids(&["a", "b"]), delete_now(), move |e| {
        let throw = matches!(e, Event::Cleaned { .. });
        into.lock().unwrap().push(e);
        assert!(!throw, "the screen threw");
    })
    .join();
    let events = seen.lock().unwrap();
    assert!(matches!(events.last(), Some(Event::Error(m)) if m.contains("the screen threw")), "{events:?}");
    assert_eq!(sc.total(), 10);
    assert!(PathBuf::from(sc.p(r"b\x")).exists(), "nothing runs after the failure");
}

#[test]
fn a_scan_reads_the_installed_programs_once_and_gates_on_them() {
    let sc = Scratch::new("s9");
    sc.file("game/x", 5);
    let rules: Vec<Rule> = ["one", "two"]
        .iter()
        .map(|id| {
            normalize(json!({ "id": id, "category": "c", "name": "n", "description": "d",
                              "paths": [sc.p("game")], "requiresProgram": "Steam" }))
            .unwrap()
        })
        .collect();
    let reads = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&reads);
    let env = Env {
        store: sc.store(),
        rules: Box::new(move || Ok(rules.clone())),
        installed_names: Box::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
            HashSet::from(["steam".to_owned()])
        }),
    };
    let events = collect(|sink| jobs::start_scan_in(env, CleanGuards::default(), sink));
    let sizes: Vec<_> =
        events.iter().filter_map(|e| if let Event::Scanned(r) = e { Some(r.size_bytes) } else { None }).collect();
    assert_eq!(sizes, [Some(5), Some(5)]);
    assert_eq!(reads.load(Ordering::SeqCst), 1);
}

// --------------------------------------------------------------- as administrator

fn answer(freed: u64, moved: u64) -> Value {
    json!({ "freedBytes": freed, "movedBytes": moved, "results": [{ "id": "a", "freedBytes": freed }] })
}

#[test]
fn the_elevated_clean_sends_the_ids_and_the_guards_and_counts_what_came_back() {
    let sc = Scratch::new("e1");
    let guards = CleanGuards {
        removal: Removal::Delete,
        exclude_folders: vec![r"C:\Keep".into()],
        skip_recent_hours: 1.5,
        overwrite_passes: 3,
        ..CleanGuards::default()
    };
    let sent = RefCell::new(None);
    let outcome = jobs::clean_elevated_with(&ids(&["a"]), &guards, &sc.store().stats, |request| {
        *sent.borrow_mut() = Some(request.clone());
        Ok(answer(42, 8))
    });
    let ElevatedClean::Done { freed_bytes, moved_bytes, results } = outcome else { panic!("{outcome:?}") };
    assert_eq!((freed_bytes, moved_bytes, results.len()), (42, 8, 1));
    assert_eq!(sc.total(), 42);
    let Some(ElevatedRequest::Clean { rule_ids, guards: given }) = sent.into_inner() else { panic!("not a clean") };
    assert_eq!((rule_ids, *given), (ids(&["a"]), guards));
}

#[test]
fn a_declined_uac_prompt_is_cancelled_not_an_error() {
    let sc = Scratch::new("e2");
    let outcome =
        jobs::clean_elevated_with(&ids(&["a"]), &delete_now(), &sc.store().stats, |_| Err(Elevation::Cancelled));
    assert_eq!(outcome, ElevatedClean::Cancelled);
    assert_eq!(sc.total(), 0);
}

#[test]
fn a_real_failure_is_passed_on() {
    let sc = Scratch::new("e3");
    let outcome = jobs::clean_elevated_with(&ids(&["a"]), &delete_now(), &sc.store().stats, |_| {
        Err(Elevation::Failed("boom".into()))
    });
    assert_eq!(outcome, ElevatedClean::Failed("boom".into()));
}

#[test]
fn nothing_to_clean_asks_for_no_elevation() {
    let sc = Scratch::new("e4");
    let asked = Cell::new(false);
    let outcome = jobs::clean_elevated_with(&[], &delete_now(), &sc.store().stats, |_| {
        asked.set(true);
        Ok(answer(0, 0))
    });
    assert_eq!(outcome, ElevatedClean::Failed("No rules were given to clean.".into()));
    assert!(!asked.get());
}

#[test]
fn the_elevated_side_cleans_known_rules_and_answers_in_3x_shape() {
    let sc = Scratch::new("e5");
    sc.file("a/x", 9);
    let store = sc.store();
    let value = jobs::run_elevated_request(&ids(&["a"]), &delete_now(), &sc.rules(), &Hooks::new(&store)).unwrap();
    assert_eq!((value["freedBytes"].as_u64(), value["movedBytes"].as_u64()), (Some(9), Some(0)));
    assert_eq!(value["results"][0]["id"], "a");
}

#[test]
fn the_elevated_side_refuses_an_unknown_rule_id_and_touches_nothing() {
    let sc = Scratch::new("e6");
    sc.file("a/x", 9);
    let store = sc.store();
    let r = jobs::run_elevated_request(&ids(&["a", "nope"]), &delete_now(), &sc.rules(), &Hooks::new(&store));
    assert_eq!(r.unwrap_err(), "Unknown rule id \"nope\"");
    assert!(PathBuf::from(sc.p(r"a\x")).exists());
}

fn serve_request(sc: &Scratch, request: &ElevatedRequest, hash: Option<&str>) -> (i32, Option<String>) {
    let (req, resp) = (sc.0.join("request.json"), sc.0.join("response.json"));
    let text = serde_json::to_string(request).unwrap();
    std::fs::write(&req, &text).unwrap();
    let real = request_hash(text.as_bytes());
    let code = serve(&req, &resp, hash.unwrap_or(&real));
    (code, std::fs::read_to_string(resp).ok())
}

fn unknown_clean() -> ElevatedRequest {
    ElevatedRequest::Clean { rule_ids: ids(&["no_such_rule"]), guards: Box::new(CleanGuards::default()) }
}

#[test]
fn a_request_whose_hash_does_not_match_is_refused_with_nothing_done() {
    let sc = Scratch::new("e7");
    let (code, response) = serve_request(&sc, &unknown_clean(), Some(&"0".repeat(64)));
    assert_eq!((code, response), (3, None));
}

#[test]
fn the_elevated_copy_reads_the_request_and_refuses_an_id_it_does_not_know() {
    let sc = Scratch::new("e8");
    let (code, response) = serve_request(&sc, &unknown_clean(), None);
    assert_eq!(code, 1);
    assert!(response.unwrap().contains("Unknown rule id"));
}

#[test]
fn a_result_survives_the_trip_back_from_the_elevated_copy() {
    let result = RuleResult {
        id: "x".into(),
        freed_bytes: 1,
        moved_bytes: 2,
        skipped: vec![Held { path: "p".into(), reason: "r".into() }],
        registry_keys_removed: Some(3),
        vacuumed: true,
        edited: true,
        wiped: Some(Wiped {
            drive: "D:".into(),
            bytes_written: 5,
            total_bytes: 6,
            elapsed_ms: 7,
            reason: Some(Stopped::Full),
            passes: 3,
            pattern: Pattern::Random,
        }),
        scheduled_for_restart: Some(4),
        recycled: true,
        quarantine_batch: Some("b".into()),
        ran_command: true,
        error: Some("e".into()),
    };
    let back: RuleResult = serde_json::from_value(serde_json::to_value(&result).unwrap()).unwrap();
    assert_eq!(back, result);
}
