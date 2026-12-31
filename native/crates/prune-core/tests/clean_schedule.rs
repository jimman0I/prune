//! The scheduled clean (3.x `schedule`, `scheduleRunner`, `scheduledCleanReport`
//! and `scheduledCleanTask` tests).
//!
//! Everything is in temp folders. No test creates, changes or removes a real
//! task: the two that reach Task Scheduler only read, or ask it to validate.
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use prune_core::clean::guards::{CleanGuards, Removal};
use prune_core::clean::report::{self, Ingested, Row, build_run};
use prune_core::clean::schedule::FixedZone;
use prune_core::clean::schedule::{
    Civil, Frequency, LocalZone, MAX_REPORTED_MISSES, Schedule, Zone, due_run, next_run, schedule_of,
};
use prune_core::clean::scheduled_task::{
    EnableError, Reconciled, ScheduledTask, TASK_ARGUMENTS, TaskInfo, TaskStore, Trigger, Unsupported, build_task_xml,
    is_build_output, is_in_sync, read_task_xml, task_schedule,
};
use prune_core::clean::scheduler::{Check, Found, Scheduler, Work, save_beside_the_runner, set_last_run};
use prune_core::settings::{self, Settings};
use serde_json::{Value, json};

const UTC: FixedZone = FixedZone { offset_minutes: 0 };

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Tree {
        let dir = std::env::temp_dir().join(format!("PruneTest-{}-sched-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Tree(dir)
    }
    fn p(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn at(month: u32, day: u32, hour: u32, minute: u32) -> i64 {
    UTC.utc_ms(Civil::new(2026, month, day, hour, minute))
}

const DAILY: Schedule = Schedule { frequency: Frequency::Daily, hour: 2, minute: 0 };
/// 2026-09-06 is a Sunday.
const WEEKLY: Schedule = Schedule { frequency: Frequency::Weekly(0), hour: 2, minute: 0 };

// ------------------------------------------------------------------- schedule

#[test]
fn the_next_run_is_today_until_its_minute_and_then_tomorrow() {
    assert_eq!(next_run(&DAILY, at(9, 5, 1, 0), &UTC), at(9, 5, 2, 0));
    assert_eq!(next_run(&DAILY, at(9, 5, 3, 0), &UTC), at(9, 6, 2, 0));
    // The exact minute counts as run, or a run would fire for ever.
    assert_eq!(next_run(&DAILY, at(9, 5, 2, 0), &UTC), at(9, 6, 2, 0));
}

#[test]
fn a_weekly_run_finds_its_weekday() {
    assert_eq!(next_run(&WEEKLY, at(9, 5, 12, 0), &UTC), at(9, 6, 2, 0));
    assert_eq!(next_run(&WEEKLY, at(9, 6, 1, 0), &UTC), at(9, 6, 2, 0));
    assert_eq!(next_run(&WEEKLY, at(9, 6, 3, 0), &UTC), at(9, 13, 2, 0));
}

#[test]
fn off_or_nonsense_is_no_schedule() {
    let daily = json!({ "enabled": true, "frequency": "daily", "hour": 2, "minute": 0 });
    assert_eq!(schedule_of(Some(&daily)), Some(DAILY));
    assert_eq!(schedule_of(None), None);
    for (key, value) in [
        ("enabled", json!(false)),
        ("hour", json!(27)),
        ("minute", json!(-1)),
        ("hour", json!(2.5)),
        ("hour", json!("2")),
        ("frequency", json!("hourly")),
    ] {
        let mut bad = daily.clone();
        bad[key] = value;
        assert_eq!(schedule_of(Some(&bad)), None, "{bad}");
    }
}

#[test]
fn a_weekly_schedule_without_a_weekday_is_invalid() {
    let mut weekly = json!({ "enabled": true, "frequency": "weekly", "hour": 2, "minute": 0, "weekday": 0 });
    assert_eq!(schedule_of(Some(&weekly)), Some(WEEKLY));
    for bad in [json!(null), json!(7), json!("sunday")] {
        weekly["weekday"] = bad;
        assert_eq!(schedule_of(Some(&weekly)), None);
    }
}

#[test]
fn never_run_is_due_only_for_todays_window() {
    let early = due_run(Some(&DAILY), None, at(9, 5, 1, 0), &UTC);
    assert_eq!((early.due, early.missed), (false, 0));
    assert!(due_run(Some(&DAILY), None, at(9, 5, 3, 0), &UTC).due);
}

#[test]
fn once_per_window() {
    let last = Some(at(9, 5, 2, 0));
    assert!(!due_run(Some(&DAILY), last, at(9, 5, 6, 0), &UTC).due);
    assert!(due_run(Some(&DAILY), last, at(9, 6, 2, 30), &UTC).due);
}

#[test]
fn a_machine_that_was_off_reports_what_it_missed() {
    let due = due_run(Some(&DAILY), Some(at(9, 1, 2, 0)), at(9, 5, 3, 0), &UTC);
    assert_eq!((due.due, due.missed), (true, 3));
    assert_eq!(due_run(Some(&DAILY), Some(0), at(9, 5, 3, 0), &UTC).missed, MAX_REPORTED_MISSES);
}

#[test]
fn a_clock_moved_backwards_or_no_schedule_is_never_due() {
    let future = due_run(Some(&DAILY), Some(at(12, 1, 0, 0)), at(9, 5, 3, 0), &UTC);
    assert_eq!((future.due, future.missed), (false, 0));
    let off = due_run(None, None, at(9, 5, 3, 0), &UTC);
    assert_eq!((off.due, off.next_run), (false, None));
}

#[test]
fn dates_survive_the_round_trip_and_the_local_zone_agrees_with_itself() {
    for civil in [Civil::new(2000, 2, 29, 0, 0), Civil::new(2026, 12, 31, 23, 59), Civil::new(1970, 1, 1, 0, 0)] {
        assert_eq!(Civil::from_naive_ms(civil.naive_ms()), civil);
    }
    // Noon is never skipped or repeated by a clock change.
    for month in 1..=12 {
        let civil = Civil::new(2026, month, 15, 12, 34);
        assert_eq!(LocalZone.civil(LocalZone.utc_ms(civil)), civil);
    }
}

// ------------------------------------------------------------------ scheduler

#[derive(Default)]
struct Seen {
    measured: Vec<Removal>,
    cleaned: Vec<(Vec<String>, Removal)>,
}

struct Fake {
    found: Vec<Found>,
    fails: bool,
    /// Runs while the clean is in progress, as a person changing settings would.
    meanwhile: Option<Box<dyn Fn() + Send + Sync>>,
    seen: Arc<Mutex<Seen>>,
}

impl Work for Fake {
    fn measure(&self, guards: &CleanGuards) -> Result<Vec<Found>, String> {
        self.seen.lock().unwrap().measured.push(guards.removal);
        if self.fails { Err("the disk went away".into()) } else { Ok(self.found.clone()) }
    }
    fn clean(&self, ids: &[String], guards: &CleanGuards) -> Result<(u64, u64), String> {
        self.seen.lock().unwrap().cleaned.push((ids.to_vec(), guards.removal));
        if let Some(meanwhile) = &self.meanwhile {
            meanwhile();
        }
        Ok((0, 10))
    }
}

fn found(id: &str, recommended: bool, present: bool, size: Option<u64>) -> Found {
    Found { id: id.into(), recommended, confirm_every_time: false, present, size_bytes: size }
}

fn automation(task: &str) -> Value {
    json!({ "enabled": true, "frequency": "daily", "hour": 2, "minute": 0, "weekday": 0, "task": task,
            "lastRunAt": null, "lastResult": null })
}

struct Rig {
    t: Tree,
    seen: Arc<Mutex<Seen>>,
    asked: Arc<AtomicUsize>,
}

impl Rig {
    fn new(name: &str, automation: Value) -> Rig {
        let t = Tree::new(name);
        let saved = json!({ "deepCleanRemoval": "delete", "automation": automation });
        std::fs::write(t.p("settings.json"), saved.to_string()).unwrap();
        Rig { t, seen: Arc::default(), asked: Arc::default() }
    }

    fn fake(&self) -> Fake {
        Fake {
            found: vec![
                found("cache", true, true, Some(10)),
                found("empty", true, true, Some(0)),
                found("unmeasured", true, true, None),
                found("absent", true, false, Some(5)),
                found("unticked", false, true, Some(7)),
                Found { confirm_every_time: true, ..found("wipe", true, true, Some(1)) },
            ],
            fails: false,
            meanwhile: None,
            seen: self.seen.clone(),
        }
    }

    fn scheduler(&self, work: Fake, task_exists: bool) -> Scheduler {
        let asked = self.asked.clone();
        Scheduler::new(
            self.t.p("settings.json"),
            self.t.p("stats.json"),
            self.t.p("report.json"),
            Box::new(UTC),
            Box::new(work),
            Box::new(move || {
                asked.fetch_add(1, Ordering::SeqCst);
                task_exists
            }),
        )
    }

    fn saved(&self) -> Value {
        serde_json::from_str(&std::fs::read_to_string(self.t.p("settings.json")).unwrap()).unwrap()
    }
}

#[test]
fn a_scheduled_clean_quarantines_even_when_settings_say_delete() {
    let rig = Rig::new("clean", automation("clean"));
    let scheduler = rig.scheduler(rig.fake(), false);
    let Check::Ran { result, .. } = scheduler.check(at(9, 5, 3, 0)) else { panic!("it was due") };
    let seen = rig.seen.lock().unwrap();
    assert_eq!(seen.measured, [Removal::Quarantine]);
    assert_eq!(seen.cleaned, [(vec!["cache".to_owned()], Removal::Quarantine)]);
    assert_eq!(
        (&result["ok"], &result["movedBytes"], &result["freedBytes"], &result["summary"]),
        (&json!(true), &json!(10), &json!(0), &json!("Cleaned 1 rule."))
    );
    let saved = rig.saved();
    assert_eq!(saved["automation"]["lastRunAt"], json!(at(9, 5, 3, 0)));
    assert_eq!(saved["automation"]["lastResult"], result);
    assert_eq!(saved["deepCleanRemoval"], json!("delete"));
    // The same window does not run twice.
    drop(seen);
    assert!(matches!(scheduler.check(at(9, 5, 4, 0)), Check::Idle(_)));
}

#[test]
fn the_safe_clean_runs_only_the_temporary_file_rules() {
    let rig = Rig::new("safe", automation("safe"));
    let mut work = rig.fake();
    work.found.push(found("user_temp", true, true, Some(3)));
    work.found.push(found("chrome_cache", true, true, Some(3)));
    let Check::Ran { result, .. } = rig.scheduler(work, false).check(at(9, 5, 3, 0)) else { panic!("it was due") };
    assert_eq!(rig.seen.lock().unwrap().cleaned, [(vec!["user_temp".to_owned()], Removal::Quarantine)]);
    assert_eq!((&result["task"], &result["movedBytes"]), (&json!("safe"), &json!(10)));
}

/// Every one of them is a rule there is, and one a clean would tick by itself.
#[test]
fn the_temporary_file_rules_are_recommended_ones() {
    let rules = prune_core::clean::rules::load_builtin().unwrap();
    for id in prune_core::clean::scheduler::SAFE_RULES {
        let rule = rules.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("no rule {id}"));
        assert!(rule.recommended && !rule.confirm_every_time, "{id}");
    }
}

#[test]
fn the_scheduled_clean_never_runs_a_rule_the_scan_proved_empty() {
    let rig = Rig::new("empty", automation("clean"));
    let mut work = rig.fake();
    work.found.retain(|f| f.id != "cache");
    let Check::Ran { result, .. } = rig.scheduler(work, false).check(at(9, 5, 3, 0)) else { panic!() };
    assert!(rig.seen.lock().unwrap().cleaned.is_empty());
    assert_eq!(result["summary"], json!("Nothing to clean."));
}

#[test]
fn a_scan_measures_and_reports_and_keeps_running_in_the_app() {
    let rig = Rig::new("scan", automation("scan"));
    let Check::Ran { result, .. } = rig.scheduler(rig.fake(), true).check(at(9, 5, 3, 0)) else { panic!() };
    assert_eq!((&result["task"], &result["foundBytes"]), (&json!("scan"), &json!(23)));
    assert!(rig.seen.lock().unwrap().cleaned.is_empty());
    assert_eq!(rig.asked.load(Ordering::SeqCst), 0);
}

#[test]
fn a_scheduled_run_never_searches_the_whole_profile() {
    use prune_core::clean::rules::{load_builtin, parse_rules};
    use prune_core::clean::scheduler::without_deep_scans;
    let all = load_builtin().unwrap();
    let measured = without_deep_scans(all.clone());
    let left_out: Vec<_> =
        all.iter().filter(|r| !measured.iter().any(|m| m.id == r.id)).map(|r| (r.id.as_str(), r.recommended)).collect();
    assert_eq!(left_out.len(), 5, "{left_out:?}");
    assert!(left_out.iter().all(|(id, _)| id.starts_with("deepscan_")));
    // The other three can each be the only copy of something.
    let harmless: Vec<_> = left_out.iter().filter(|(_, recommended)| *recommended).map(|(id, _)| *id).collect();
    assert_eq!(harmless, ["deepscan_ds_store", "deepscan_thumbs_db"]);
    // A rule that does more than search is still measured for the rest.
    let mixed = parse_rules(
        r#"[{"id":"m","category":"c","name":"n","actions":[
            {"type":"deepscan","patterns":["x$"]},{"type":"delete","paths":["C:\\nowhere"]}]}]"#,
    )
    .unwrap();
    assert_eq!(without_deep_scans(mixed)[0].actions.len(), 1);
}

#[test]
fn it_stands_down_while_the_windows_task_owns_the_schedule() {
    let rig = Rig::new("deferred", automation("clean"));
    let scheduler = rig.scheduler(rig.fake(), true);
    assert!(matches!(scheduler.check(at(9, 5, 1, 0)), Check::Idle(_)));
    assert_eq!(rig.asked.load(Ordering::SeqCst), 0, "only asked when a run is due");
    assert!(matches!(scheduler.check(at(9, 5, 3, 0)), Check::Deferred(_)));
    assert!(rig.seen.lock().unwrap().measured.is_empty());
    assert_eq!(rig.saved()["automation"]["lastRunAt"], json!(null));
}

#[test]
fn a_run_that_fails_is_recorded_and_not_retried_every_minute() {
    let rig = Rig::new("fails", automation("clean"));
    let work = Fake { fails: true, ..rig.fake() };
    let scheduler = rig.scheduler(work, false);
    let Check::Ran { result, .. } = scheduler.check(at(9, 5, 3, 0)) else { panic!() };
    assert_eq!((&result["ok"], &result["error"]), (&json!(false), &json!("the disk went away")));
    assert!(matches!(scheduler.check(at(9, 5, 3, 1)), Check::Idle(_)));
}

#[test]
fn a_setting_changed_while_it_runs_survives() {
    let rig = Rig::new("meanwhile", automation("clean"));
    let file = rig.t.p("settings.json");
    let work = Fake {
        meanwhile: Some(Box::new(move || {
            let mut saved: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
            saved["automation"]["hour"] = json!(5);
            saved["skipRecentHours"] = json!(3);
            std::fs::write(&file, saved.to_string()).unwrap();
        })),
        ..rig.fake()
    };
    rig.scheduler(work, false).check(at(9, 5, 3, 0));
    let saved = rig.saved();
    assert_eq!((&saved["automation"]["hour"], &saved["skipRecentHours"]), (&json!(5), &json!(3)));
    assert_eq!(saved["automation"]["lastRunAt"], json!(at(9, 5, 3, 0)));
}

#[test]
fn the_status_counts_missed_runs_from_the_tasks_own_last_run() {
    let mut saved = automation("clean");
    saved["lastRunAt"] = json!(at(9, 1, 2, 0));
    let rig = Rig::new("status", saved);
    let alone = rig.scheduler(rig.fake(), false).status(at(9, 5, 3, 0));
    assert_eq!((alone.due, alone.missed, alone.delegated_to_task), (true, 3, false));
    let ran = at(9, 2, 2, 0) as u64;
    report::append_run_in(&rig.t.p("report.json"), &build_run(ran, ran, Removal::Quarantine, &[])).unwrap();
    let task = rig.scheduler(rig.fake(), true).status(at(9, 5, 3, 0));
    assert_eq!((task.due, task.missed, task.delegated_to_task), (false, 2, true));
    assert_eq!(task.last_run_at, Some(ran as i64));
}

#[test]
fn the_runner_checks_at_once_and_stops_without_waiting_out_the_minute() {
    let mut daily = automation("scan");
    daily["hour"] = json!(0);
    let rig = Rig::new("start", daily);
    let scheduler = Arc::new(rig.scheduler(rig.fake(), false));
    let (tell, told) = std::sync::mpsc::channel();
    let began = std::time::Instant::now();
    let running = prune_core::clean::scheduler::start(scheduler, move |check| {
        let _ = tell.send(check);
    });
    let check = told.recv_timeout(std::time::Duration::from_secs(10));
    drop(running);
    // In the first minute of a UTC day today's window has not passed yet.
    if let Ok(check) = check {
        assert!(matches!(check, Check::Ran { .. }));
    }
    assert!(began.elapsed() < std::time::Duration::from_secs(30));
}

// --------------------------------------------------------------------- report

fn rows(list: &[(u64, u64, u64, Option<&str>)]) -> Vec<Row> {
    list.iter()
        .enumerate()
        .map(|(i, (freed, moved, skipped, error))| Row {
            id: format!("r{i}"),
            freed_bytes: *freed,
            moved_bytes: *moved,
            skipped_count: *skipped,
            error: error.map(str::to_owned),
        })
        .collect()
}

#[test]
fn a_run_is_described_by_what_it_did() {
    let run = build_run(
        1000,
        5000,
        Removal::Quarantine,
        &rows(&[(0, 300, 2, None), (50, 0, 0, None), (0, 0, 0, None), (0, 0, 0, Some("locked"))]),
    );
    assert_eq!((run.id, run.at, run.started_at, run.mode.as_str(), run.ok), (5000, 5000, 1000, "quarantine", false));
    assert_eq!((run.rules_run, run.rules_cleaned, run.rules_failed), (4, 2, 1));
    assert_eq!((run.moved_bytes, run.freed_bytes, run.skipped_count), (300, 50, 2));
    assert_eq!((run.errors[0].id.as_str(), run.errors[0].error.as_str()), ("r3", "locked"));
    let fine = build_run(1, 2, Removal::Delete, &rows(&[(0, 0, 0, None)]));
    assert_eq!((fine.ok, fine.mode.as_str(), fine.errors.len()), (true, "delete", 0));
}

#[test]
fn the_error_list_is_short_and_each_message_bounded() {
    let long = "x".repeat(1000);
    let many: Vec<_> = (0..40).map(|_| (0, 0, 0, Some(long.as_str()))).collect();
    let run = build_run(1, 2, Removal::Delete, &rows(&many));
    assert_eq!((run.rules_failed, run.errors.len(), run.errors[0].error.len()), (40, 10, 300));
}

fn freed(id: u64, bytes: u64, moved: u64) -> report::Run {
    build_run(id.saturating_sub(1), id, Removal::Delete, &rows(&[(bytes, moved, 0, None)]))
}

#[test]
fn runs_are_kept_oldest_first_and_only_the_latest_thirty() {
    let t = Tree::new("report");
    let file = t.p("deeper").join("report.json");
    assert!(report::read_runs_in(&file).is_empty());
    for id in 1..=35 {
        report::append_run_in(&file, &freed(id, 1, 0)).unwrap();
    }
    let ids: Vec<u64> = report::read_runs_in(&file).iter().map(|r| r.id).collect();
    assert_eq!((ids.len(), ids[0], ids[29]), (30, 6, 35));
    assert_eq!(std::fs::read_dir(t.p("deeper")).unwrap().count(), 1, "no temp file left");
    assert_eq!(report::latest_run_in(&file).map(|r| r.id), Some(35));
}

#[test]
fn a_damaged_or_foreign_report_is_no_runs() {
    let t = Tree::new("damaged");
    let file = t.p("report.json");
    for text in ["{ nope", "[]", r#"{"runs":5}"#, r#"{"runs":[null,5,{"id":0},{"hello":1}]}"#] {
        std::fs::write(&file, text).unwrap();
        assert!(report::read_runs_in(&file).is_empty(), "{text}");
    }
    report::append_run_in(&file, &freed(7, 1, 0)).unwrap();
    assert_eq!(report::read_runs_in(&file).len(), 1);
}

#[test]
fn report_ingest_counts_each_run_once() {
    let t = Tree::new("ingest");
    let (file, counter) = (t.p("report.json"), t.p("counted.json"));
    let mut recorded = Vec::new();
    let ingest = |recorded: &mut Vec<u64>| report::ingest_in(&file, &counter, &mut |b| recorded.push(b));
    assert_eq!(ingest(&mut recorded), Ingested::default());
    assert!(!counter.exists());
    report::append_run_in(&file, &freed(10, 100, 5000)).unwrap();
    report::append_run_in(&file, &freed(20, 40, 0)).unwrap();
    let before = std::fs::read_to_string(&file).unwrap();
    assert_eq!(ingest(&mut recorded), Ingested { counted_bytes: 140, runs: 2 });
    assert_eq!(ingest(&mut recorded), Ingested::default());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), before, "the report belongs to the command line");
    report::append_run_in(&file, &freed(30, 7, 0)).unwrap();
    ingest(&mut recorded);
    // A run that only moved files counts as seen and adds nothing.
    report::append_run_in(&file, &freed(40, 0, 9999)).unwrap();
    assert_eq!(ingest(&mut recorded), Ingested { counted_bytes: 0, runs: 1 });
    assert_eq!(recorded, [140, 7]);
}

#[test]
fn two_checks_at_once_still_count_a_run_once() {
    let t = Tree::new("together");
    let (file, counter) = (t.p("report.json"), t.p("counted.json"));
    report::append_run_in(&file, &freed(10, 100, 0)).unwrap();
    let total = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                report::ingest_in(&file, &counter, &mut |b| {
                    total.fetch_add(b as usize, Ordering::SeqCst);
                });
            });
        }
    });
    assert_eq!(total.load(Ordering::SeqCst), 100);
}

// ----------------------------------------------------------------------- task

const CLI: &str = r"C:\Users\me\AppData\Local\Programs\Prune\prune-cli.exe";
const FOLDER: &str = r"C:\Users\me\AppData\Local\Programs\Prune";

fn today() -> Civil {
    Civil::new(2026, 10, 3, 12, 0)
}

fn xml_of(schedule: &Schedule) -> String {
    build_task_xml(CLI, FOLDER, Some(r"PC\me"), schedule, today())
}

#[test]
fn only_a_cleaning_schedule_is_the_tasks() {
    let clean = automation("clean");
    assert_eq!(task_schedule(Some(&clean)), Some(DAILY));
    assert_eq!(task_schedule(Some(&automation("scan"))), None);
    assert_eq!(task_schedule(None), None);
}

#[test]
fn the_task_is_for_the_current_user_limited_and_stores_no_password() {
    let xml = xml_of(&DAILY);
    assert!(xml.contains(r"<UserId>PC\me</UserId>"));
    assert!(xml.contains("<LogonType>InteractiveToken</LogonType>"));
    assert!(xml.contains("<RunLevel>LeastPrivilege</RunLevel>"));
    for never in ["HighestAvailable", "S4U", "Password", "ServiceAccount", "<WakeToRun>true"] {
        assert!(!xml.contains(never), "{never}");
    }
    assert!(!build_task_xml(CLI, FOLDER, None, &DAILY, today()).contains("<UserId>"));
}

#[test]
fn it_runs_the_command_line_with_fixed_arguments_and_catches_up() {
    let xml = xml_of(&DAILY);
    assert!(xml.contains(&format!("<Command>{CLI}</Command>")));
    assert!(xml.contains("<Arguments>clean --preset recommended --report</Arguments>"));
    assert!(xml.contains(&format!("<WorkingDirectory>{FOLDER}</WorkingDirectory>")));
    assert_eq!(xml.matches("<Exec>").count(), 1);
    for setting in [
        "<StartWhenAvailable>true</StartWhenAvailable>",
        "<MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>",
        "<ExecutionTimeLimit>PT2H</ExecutionTimeLimit>",
    ] {
        assert!(xml.contains(setting), "{setting}");
    }
}

#[test]
fn everything_inserted_is_escaped() {
    let xml = build_task_xml(r"C:\A&B <x>\prune-cli.exe", FOLDER, Some(r#"D\O'Brien "x""#), &DAILY, today());
    assert!(xml.contains(r"<Command>C:\A&amp;B &lt;x&gt;\prune-cli.exe</Command>"));
    assert!(xml.contains("<UserId>D\\O&apos;Brien &quot;x&quot;</UserId>"));
    assert_eq!(read_task_xml(&xml).execute, r"C:\A&B <x>\prune-cli.exe");
}

#[test]
fn a_definition_read_back_matches_the_settings_that_made_it() {
    let weekly = Schedule { frequency: Frequency::Weekly(3), hour: 23, minute: 30 };
    let xml = xml_of(&weekly);
    assert!(xml.contains("<StartBoundary>2026-10-03T23:30:00</StartBoundary>"));
    assert!(xml.contains("<DaysOfWeek><Wednesday /></DaysOfWeek>"));
    let info = read_task_xml(&xml);
    assert_eq!(
        (info.trigger, info.time, info.days_of_week, info.arguments.as_str()),
        (Trigger::Weekly, Some((23, 30)), Some(1 << 3), TASK_ARGUMENTS)
    );
    assert!(is_in_sync(&info, CLI, &weekly));
    assert!(is_in_sync(&read_task_xml(&xml_of(&DAILY)), &CLI.to_uppercase(), &DAILY));

    for other in [
        Schedule { hour: 22, ..weekly },
        Schedule { frequency: Frequency::Weekly(4), ..weekly },
        Schedule { frequency: Frequency::Daily, ..weekly },
    ] {
        assert!(!is_in_sync(&info, CLI, &other));
    }
    assert!(!is_in_sync(&info, r"C:\elsewhere\prune-cli.exe", &weekly));
    assert!(!is_in_sync(&TaskInfo { arguments: "clean --rules x".into(), ..info.clone() }, CLI, &weekly));
    assert!(!is_in_sync(&read_task_xml("not xml"), CLI, &weekly));
}

/// A stand-in Task Scheduler: one task, or none.
#[derive(Clone, Default)]
struct Store {
    task: Arc<Mutex<Option<String>>>,
    reads: Arc<AtomicUsize>,
    broken: bool,
    refuses_delete: bool,
}

impl TaskStore for Store {
    fn read(&self) -> Result<Option<TaskInfo>, String> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        if self.broken {
            return Err("Access is denied.".into());
        }
        Ok(self.task.lock().unwrap().as_deref().map(read_task_xml))
    }
    fn register(&self, xml: &str) -> Result<(), String> {
        *self.task.lock().unwrap() = Some(xml.to_owned());
        Ok(())
    }
    fn delete(&self) -> Result<(), String> {
        if self.refuses_delete || self.task.lock().unwrap().is_none() {
            return Err("It was not removed.".into());
        }
        *self.task.lock().unwrap() = None;
        Ok(())
    }
}

/// An installed-looking folder: the program and, beside it, the command line.
fn installed(name: &str) -> (Tree, PathBuf) {
    let t = Tree::new(name);
    std::fs::write(t.p("prune-cli.exe"), "stand-in").unwrap();
    let exe = t.p("Prune.exe");
    (t, exe)
}

#[test]
fn the_task_command_comes_only_from_current_exe() {
    let (t, exe) = installed("command");
    let store = Store::default();
    let task = ScheduledTask::new(store.clone(), exe, false, None);
    let status = task.enable(Some(&DAILY), today()).unwrap();
    assert_eq!((status.exists, status.in_sync), (true, Some(true)));
    let info = read_task_xml(store.task.lock().unwrap().as_deref().unwrap());
    assert_eq!(PathBuf::from(info.execute), t.p("prune-cli.exe"));
}

#[test]
fn a_development_build_or_a_missing_command_line_creates_nothing() {
    let (t, exe) = installed("unsupported");
    let store = Store::default();
    let development = ScheduledTask::new(store.clone(), exe.clone(), true, None);
    assert_eq!(development.enable(Some(&DAILY), today()), Err(EnableError::Unsupported(Unsupported::Unpackaged)));
    assert!(!development.delegates());
    std::fs::remove_file(t.p("prune-cli.exe")).unwrap();
    let missing = ScheduledTask::new(store.clone(), exe, false, None);
    assert_eq!(missing.enable(Some(&DAILY), today()), Err(EnableError::Unsupported(Unsupported::CliMissing)));
    assert_eq!(missing.status(Some(&DAILY)).unwrap().unsupported, Some(Unsupported::CliMissing));
    assert_eq!((store.reads.load(Ordering::SeqCst), store.task.lock().unwrap().is_none()), (0, true));
}

#[test]
fn enabling_needs_a_cleaning_schedule_and_replaces_rather_than_adds() {
    let (_t, exe) = installed("enable");
    let store = Store::default();
    let task = ScheduledTask::new(store.clone(), exe, false, None);
    assert_eq!(task.enable(None, today()), Err(EnableError::NeedsSchedule));
    assert!(store.task.lock().unwrap().is_none());
    task.enable(Some(&DAILY), today()).unwrap();
    task.enable(Some(&WEEKLY), today()).unwrap();
    assert_eq!(task.status(Some(&WEEKLY)).unwrap().in_sync, Some(true));
    assert_eq!(task.status(Some(&DAILY)).unwrap().in_sync, Some(false));
    assert_eq!(task.status(None).unwrap().in_sync, Some(false));
}

#[test]
fn disabling_is_fine_with_no_task_and_an_error_when_it_stays() {
    let (_t, exe) = installed("disable");
    let store = Store::default();
    let task = ScheduledTask::new(store.clone(), exe.clone(), false, None);
    assert!(!task.disable(Some(&DAILY)).unwrap().exists);
    task.enable(Some(&DAILY), today()).unwrap();
    assert!(!task.disable(Some(&DAILY)).unwrap().exists);
    task.enable(Some(&DAILY), today()).unwrap();
    let stubborn = ScheduledTask::new(Store { refuses_delete: true, ..store }, exe, false, None);
    assert!(stubborn.disable(None).is_err());
}

#[test]
fn an_existing_task_follows_the_settings_and_none_is_ever_created() {
    let (_t, exe) = installed("reconcile");
    let store = Store::default();
    let task = ScheduledTask::new(store.clone(), exe, false, None);
    assert_eq!(task.reconcile(Some(&DAILY), today()), Ok(Reconciled::Nothing));
    assert!(store.task.lock().unwrap().is_none());
    task.enable(Some(&DAILY), today()).unwrap();
    assert_eq!(task.reconcile(Some(&DAILY), today()), Ok(Reconciled::Nothing));
    assert_eq!(task.reconcile(Some(&WEEKLY), today()), Ok(Reconciled::Updated));
    assert_eq!(task.status(Some(&WEEKLY)).unwrap().in_sync, Some(true));
    assert_eq!(task.reconcile(None, today()), Ok(Reconciled::Removed));
    assert!(store.task.lock().unwrap().is_none());
}

#[test]
fn whether_the_task_exists_is_remembered_until_it_changes() {
    let (_t, exe) = installed("delegates");
    let store = Store::default();
    let task = ScheduledTask::new(store.clone(), exe.clone(), false, None);
    assert!(!task.delegates() && !task.delegates());
    assert_eq!(store.reads.load(Ordering::SeqCst), 1);
    task.enable(Some(&DAILY), today()).unwrap();
    assert!(task.delegates());
    task.disable(None).unwrap();
    assert!(!task.delegates());
    // Unreadable: the app's own schedule keeps working, and the switch says why.
    let broken = ScheduledTask::new(Store { broken: true, ..Store::default() }, exe, false, None);
    assert!(!broken.delegates());
    assert!(broken.status(None).is_err());
}

#[cfg(windows)]
#[test]
fn the_real_task_scheduler_can_be_read() {
    use prune_core::clean::scheduled_task::WindowsTasks;
    // Whether this PC has the task or not, reading it is not an error.
    WindowsTasks.read().unwrap();
}

/// Task Scheduler checks the definition and registers nothing.
#[cfg(windows)]
#[test]
fn windows_accepts_the_definitions_prune_writes() {
    use prune_core::clean::scheduled_task::WindowsTasks;
    let user = format!(r"{}\{}", std::env::var("USERDOMAIN").unwrap(), std::env::var("USERNAME").unwrap());
    let cli = r"C:\Program Files\A & B's <tools>\prune-cli.exe";
    for schedule in [DAILY, Schedule { frequency: Frequency::Weekly(6), hour: 23, minute: 59 }] {
        for user in [Some(user.as_str()), None] {
            let xml = build_task_xml(cli, r"C:\Program Files", user, &schedule, today());
            WindowsTasks.validate(&xml).unwrap();
        }
    }
    assert!(WindowsTasks.validate("<Task/>").is_err(), "a broken definition is refused");
}

#[test]
fn a_compilers_output_never_owns_the_task() {
    let t = Tree::new("build-output");
    let exe = t.p("target").join("release").join("Prune.exe");
    std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
    assert!(!is_build_output(&exe), "an ordinary folder");
    std::fs::write(t.p("target").join("CACHEDIR.TAG"), "Signature: 8a477f597d28d172789f06886806bc55").unwrap();
    assert!(is_build_output(&exe));
    assert!(is_build_output(&std::env::current_exe().unwrap()), "this test itself");
}

#[test]
fn the_window_saving_keeps_the_run_the_runner_noted() {
    let t = Tree::new("beside");
    let path = t.p("settings.json");
    let mut mine = Settings::default();
    mine.set_rest("automation", json!({ "enabled": true, "hour": 3 }));
    settings::save(&path, &mine).unwrap();
    // The runner notes a run the window has not heard of yet.
    settings::update(&path, |s| set_last_run(s, 50, &json!({ "at": 50 }))).unwrap();
    mine.set_rest("automation", json!({ "enabled": true, "hour": 4 }));
    mine.set_rest("other", json!(1));
    save_beside_the_runner(&path, &mine).unwrap();
    let saved = settings::load(&path);
    let a = &saved.rest["automation"];
    assert_eq!((&a["hour"], &a["lastRunAt"], &a["lastResult"]["at"]), (&json!(4), &json!(50), &json!(50)));
    assert_eq!(saved.rest["other"], json!(1));
    // One the window knows of that is newer than the file's stays.
    set_last_run(&mut mine, 70, &json!({ "at": 70 }));
    save_beside_the_runner(&path, &mine).unwrap();
    assert_eq!(settings::load(&path).rest["automation"]["lastRunAt"], json!(70));
}
