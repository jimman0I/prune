//! The Deep Clean screen as message sequences (3.x's `DeepClean.*.render.test`
//! cases, without drawing). Made-up rules; nothing is read, scanned or deleted.
use std::collections::BTreeSet;
use std::sync::Arc;

use prune_app::app::{App, Message, Startup};
use prune_app::deep_clean::state::{CleanResult, Listed, Mode, Row, Tick, VERSION};
use prune_app::deep_clean::{DeepClean, Effect, Env, Msg, Saver, words};
use prune_app::toast::ToastAction;
use prune_core::clean::engine::{Event, ExecSummary, RuleProgress, RuleResult, RuleScan, ScanSummary};
use prune_core::clean::guards::Held;
use prune_core::clean::jobs::ElevatedClean;
use prune_core::clean::rules::{Rule, parse_rules};
use prune_core::clean::top_files::TopFile;
use prune_core::clean::ui_memory::{Memory, fingerprint};
use prune_core::i18n::Catalog;
use prune_core::settings::{Settings, SizeUnits};
use serde_json::{Value, json};

const NOW: u64 = 1_700_000_000_000;

fn rules() -> Vec<Rule> {
    parse_rules(
        r#"[{"id":"cache","category":"Browser","name":"Cache","paths":["C:\\a\\*"],"recommended":true},
            {"id":"cookies","category":"Browser","name":"Cookies","paths":["C:\\b\\*"],"risky":true},
            {"id":"history","category":"Browser","name":"History","paths":["C:\\c\\*"],"risky":true},
            {"id":"temp","category":"System","name":"Temp files","paths":["C:\\d\\*"],"recommended":true},
            {"id":"logs","category":"System","name":"Logs","paths":["C:\\e\\*"]},
            {"id":"wipe","category":"System","name":"Free space","actions":[{"type":"wipe.freespace"}],"confirmEveryTime":true}]"#,
    )
    .unwrap()
}

struct Screen {
    s: DeepClean,
    settings: Settings,
    now: u64,
    scan: u64,
    clean: u64,
    said: Vec<Effect>,
}

impl Screen {
    /// The rules are listed and the automatic scan has started.
    fn listed(settings: Settings, memory: Memory) -> Screen {
        let mut screen = Screen { s: DeepClean::default(), settings, now: NOW, scan: 0, clean: 0, said: vec![] };
        assert_eq!(screen.s.opened(), [Effect::Load]);
        screen.send(Msg::Listed(Arc::new(Listed { rules: Ok(rules()), memory })));
        screen
    }
    fn new() -> Screen {
        Screen::listed(Settings::default(), Memory::default())
    }
    /// ... and has found something under every rule but the wipe.
    fn scanned() -> Screen {
        let mut screen = Screen::new();
        screen.finish_scan(&found());
        screen
    }
    fn send(&mut self, msg: Msg) -> Vec<Effect> {
        let env = Env { settings: &self.settings, catalog: Catalog::load("en"), now_ms: self.now };
        let effects = self.s.update(msg, &env);
        for e in &effects {
            match e {
                Effect::StartScan(n) => self.scan = *n,
                Effect::StartClean { number, .. } | Effect::CleanElevated { number, .. } => self.clean = *number,
                Effect::Set(key, value) => self.settings.set_rest(key, value.clone()),
                _ => {}
            }
        }
        self.said.extend(effects.clone());
        effects
    }
    fn finish_scan(&mut self, rows: &[RuleScan]) -> Vec<Effect> {
        let n = self.scan;
        self.send(Msg::Scanning(n, Event::Start { total: rows.len() }));
        for row in rows {
            self.send(Msg::Scanning(n, Event::Scanned(Box::new(row.clone()))));
        }
        let done = ScanSummary { aborted: false, total: rows.len(), scanned: rows.len() };
        self.send(Msg::Scanning(n, Event::ScanDone(done)))
    }
    fn cleaned(&mut self, result: RuleResult) {
        let event = Event::Cleaned { name: None, category: None, result: Box::new(result) };
        self.send(Msg::Cleaning(self.clean, event));
    }
    fn finish_clean(&mut self, results: &[RuleResult], aborted: bool) -> Vec<Effect> {
        for r in results {
            self.cleaned(r.clone());
        }
        let done = ExecSummary { aborted, results: results.to_vec(), ..ExecSummary::default() };
        self.send(Msg::Cleaning(self.clean, Event::CleanDone(done)))
    }
    fn start_clean(&mut self) -> Vec<Effect> {
        self.send(Msg::Ask);
        self.send(Msg::Clean)
    }
    fn only(&mut self, ids: &[&str]) {
        self.s.selected = set(ids);
    }
    fn env(&self) -> Env<'_> {
        Env { settings: &self.settings, catalog: Catalog::load("en"), now_ms: self.now }
    }
    fn row(&self, id: &str) -> &Row {
        self.s.rows().find(|r| r.rule.id == id).unwrap()
    }
    fn size(&self, id: &str) -> Option<u64> {
        self.row(id).size()
    }
    fn shown(&self) -> Vec<String> {
        let env = self.env();
        self.s.shown(&env).iter().flat_map(|g| &g.rows).map(|r| r.rule.id.clone()).collect()
    }
}

fn set(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|s| (*s).to_owned()).collect()
}

fn with(pairs: &[(&str, Value)]) -> Settings {
    let mut s = Settings::default();
    for (k, v) in pairs {
        s.set_rest(k, v.clone());
    }
    s
}

fn size(id: &str, bytes: u64) -> RuleScan {
    let files = Some(vec![TopFile { path: format!(r"C:\{id}\big"), size_bytes: bytes }]);
    RuleScan {
        id: id.into(),
        size_bytes: Some(bytes),
        file_count: Some(1),
        present: true,
        accessible: true,
        files,
        files_listed: true,
        ..RuleScan::default()
    }
}

fn found() -> Vec<RuleScan> {
    vec![
        size("cache", 100),
        size("cookies", 20),
        size("history", 30),
        size("temp", 50),
        size("logs", 7),
        RuleScan { size_bytes: None, file_count: None, files: None, files_listed: false, ..size("wipe", 0) },
    ]
}

fn moved(id: &str, bytes: u64) -> RuleResult {
    RuleResult {
        id: id.into(),
        moved_bytes: bytes,
        quarantine_batch: Some(format!(r"C:\q\{id}")),
        ..RuleResult::default()
    }
}

fn remembered(settings: &Settings) -> Memory {
    let mut screen = Screen::listed(settings.clone(), Memory::default());
    let effects = screen.finish_scan(&found());
    effects.into_iter().find_map(|e| if let Effect::Remember(m) = e { Some(m) } else { None }).unwrap()
}

// ------------------------------------------------------------ opening

#[test]
fn the_tree_is_on_screen_before_any_scan() {
    let screen = Screen::new();
    assert_eq!(screen.shown(), ["cache", "cookies", "history", "temp", "logs", "wipe"]);
    assert!(screen.s.rows().all(|r| r.size().is_none()), "a dash, never 0 B");
    assert!(screen.s.scanning);
    assert_eq!(screen.s.total().measured, 0);
}

#[test]
fn the_first_ticks_are_the_recommended_rules_or_the_saved_ones() {
    assert_eq!(Screen::new().s.selected, set(&["cache", "temp"]));
    let saved = with(&[("deepCleanSelection", json!(["logs", "wipe"]))]);
    assert_eq!(Screen::listed(saved, Memory::default()).s.selected, set(&["logs"]), "the wipe is never restored");
}

#[test]
fn a_rule_list_that_cannot_be_read_says_so() {
    let mut screen = Screen { s: DeepClean::default(), ..Screen::new() };
    screen.send(Msg::Listed(Arc::new(Listed { rules: Err("no".into()), memory: Memory::default() })));
    assert_eq!(screen.s.load_error.as_deref(), Some("no"));
    assert!(!screen.s.scanning);
}

#[test]
fn leaving_and_coming_back_stops_nothing_and_starts_nothing_twice() {
    let mut screen = Screen::new();
    assert_eq!(screen.s.opened(), [], "a scan is still running");
    screen.finish_scan(&found());
    assert_eq!(screen.s.opened(), [Effect::Load]);
    let again = Listed { rules: Ok(rules()), memory: Memory::default() };
    assert_eq!(screen.send(Msg::Listed(Arc::new(again))), []);
    assert_eq!(screen.size("cache"), Some(100), "the sizes are kept");
}

#[test]
fn a_rule_added_in_settings_puts_the_rows_back_to_unmeasured() {
    let mut screen = Screen::scanned();
    let mut more = rules();
    more.push(Rule { id: "mine".into(), category: "Custom".into(), ..more[0].clone() });
    screen.send(Msg::Listed(Arc::new(Listed { rules: Ok(more), memory: Memory::default() })));
    assert!(screen.shown().contains(&"mine".to_owned()));
    assert!(!screen.s.has_scanned && screen.size("cache").is_none());
    assert!(!screen.s.scanning, "it waits for a Preview");
}

// ----------------------------------------------------- the remembered scan

#[test]
fn a_remembered_scan_is_shown_at_once_and_nothing_is_scanned() {
    let screen = Screen::listed(Settings::default(), remembered(&Settings::default()));
    assert!(!screen.s.scanning && screen.s.has_scanned && screen.s.restored);
    assert_eq!((screen.size("cache"), screen.s.scanned_at), (Some(100), Some(NOW)));
    assert!(screen.row("cache").from_cache && screen.row("cache").files.is_none());
    assert!(screen.row("cache").measured.as_ref().unwrap().files_listed, "the row offers a rescan for its files");
    assert!(screen.s.can_clean() && screen.s.selected_from_cache());
}

/// Opens the screen again, as coming back to it does.
fn come_back(screen: &mut Screen) {
    assert_eq!(screen.s.opened(), [Effect::Load]);
    screen.send(Msg::Listed(Arc::new(Listed { rules: Ok(rules()), memory: Memory::default() })));
}

#[test]
fn a_scan_from_yesterday_is_shown_and_measured_again_when_the_screen_opens() {
    const DAY: u64 = 24 * 60 * 60 * 1000;
    let memory = remembered(&Settings::default());
    let start = |now| Screen { s: DeepClean::default(), now, ..Screen::new() };
    let list = |screen: &mut Screen| {
        screen.send(Msg::Listed(Arc::new(Listed { rules: Ok(rules()), memory: memory.clone() })));
    };

    let mut next_day = start(NOW + DAY);
    next_day.s.opened();
    list(&mut next_day);
    assert!(next_day.s.scanning, "\"nothing needs cleaning right now\" must be about now");
    assert_eq!(next_day.size("cache"), Some(100), "the old size stays until the new one is known");

    let mut same_day = start(NOW + DAY - 1);
    same_day.s.opened();
    list(&mut same_day);
    assert!(!same_day.s.scanning);

    // The Dashboard reads it first and starts nothing; opening the screen does.
    let mut from_dashboard = start(NOW + DAY);
    assert_eq!(from_dashboard.s.preload(), [Effect::Load]);
    list(&mut from_dashboard);
    assert!(!from_dashboard.s.scanning && from_dashboard.s.has_scanned);
    come_back(&mut from_dashboard);
    assert!(from_dashboard.s.scanning);
}

#[test]
fn a_window_left_open_for_days_measures_again_when_the_screen_opens() {
    let mut screen = Screen::scanned();
    screen.now += 60 * 60 * 1000;
    come_back(&mut screen);
    assert!(!screen.s.scanning, "an hour is not old");
    screen.now += 24 * 60 * 60 * 1000;
    come_back(&mut screen);
    assert!(screen.s.scanning);
}

#[test]
fn a_remembered_scan_under_other_exclusions_or_another_version_is_not_used() {
    let memory = remembered(&Settings::default());
    let other = with(&[("excludeFolders", json!(["C:\\keep"]))]);
    assert!(Screen::listed(other, memory.clone()).s.scanning);
    let mut old = memory;
    old.scan.as_mut().unwrap().fingerprint = fingerprint(&rules(), &Settings::default(), "0.0.1");
    assert_ne!(VERSION, "0.0.1");
    assert!(Screen::listed(Settings::default(), old).s.scanning);
}

#[test]
fn a_scan_is_remembered_under_the_settings_it_started_with() {
    let mut screen = Screen::new();
    screen.settings.set_rest("excludeFolders", json!(["C:\\keep"]));
    let effects = screen.finish_scan(&found());
    let Some(Effect::Remember(memory)) = effects.first() else { panic!("{effects:?}") };
    assert!(Screen::listed(screen.settings.clone(), memory.clone()).s.scanning, "it measured without the exclusion");
}

#[test]
fn a_scan_that_was_cut_short_is_not_remembered() {
    let mut screen = Screen::new();
    let n = screen.scan;
    screen.send(Msg::Scanning(n, Event::Start { total: 6 }));
    screen.send(Msg::Scanning(n, Event::Scanned(Box::new(size("cache", 1)))));
    let done = ScanSummary { aborted: false, total: 6, scanned: 1 };
    screen.send(Msg::Scanning(n, Event::ScanDone(done)));
    assert!(!screen.said.iter().any(|e| matches!(e, Effect::Remember(_))));
    assert!(!screen.s.has_scanned);
}

#[test]
fn folded_categories_are_remembered_and_a_filter_opens_everything() {
    let mut screen = Screen::scanned();
    let effects = screen.send(Msg::Fold("Browser".into()));
    let Effect::Remember(memory) = &effects[0] else { panic!("{effects:?}") };
    assert!(memory.scan.is_some(), "the scan beside it is not lost");
    let mut back = Screen::listed(Settings::default(), memory.clone());
    assert_eq!(back.s.folded, set(&["Browser"]));
    back.send(Msg::Filter("cache".into()));
    assert_eq!(back.send(Msg::Fold("Browser".into())), []);
    assert_eq!(back.s.folded, set(&["Browser"]));
}

// ------------------------------------------------------------- scanning

#[test]
fn a_late_event_from_an_earlier_scan_is_dropped() {
    let mut screen = Screen::new();
    let old = screen.scan;
    assert_eq!(screen.send(Msg::StopScan), [Effect::StopScan]);
    assert!(!screen.s.scanning, "Stop is immediate");
    screen.send(Msg::Scanning(old, Event::Scanned(Box::new(size("cache", 9)))));
    assert_eq!(screen.size("cache"), None);
    screen.send(Msg::Preview);
    assert_ne!(screen.scan, old);
    screen.send(Msg::Scanning(old, Event::Scanned(Box::new(size("cache", 9)))));
    assert_eq!((screen.size("cache"), screen.s.scan.done), (None, 0));
}

#[test]
fn the_row_being_measured_and_a_long_search_are_known() {
    let mut screen = Screen::new();
    let n = screen.scan;
    let progress = RuleProgress::Walk(Default::default());
    screen.send(Msg::Scanning(n, Event::Progress { id: "logs".into(), progress }));
    assert_eq!(screen.s.scan.progress.as_ref().unwrap().0, "logs");
    screen.send(Msg::Scanning(n, Event::Scanned(Box::new(size("logs", 7)))));
    assert_eq!((screen.s.scan.current.as_deref(), screen.s.scan.progress.is_none()), (Some("logs"), true));
    assert!(screen.s.scan.log[0].files.is_none(), "the log keeps no file lists");
}

#[test]
fn after_a_scan_what_is_not_here_is_unticked_and_a_chosen_risky_rule_stays() {
    let mut screen = Screen::new();
    screen.only(&["cookies", "temp"]);
    let mut rows = found();
    rows[3].present = false;
    screen.finish_scan(&rows);
    assert_eq!(screen.s.selected, set(&["cookies"]));
    // Nothing left: the recommended ones that are here.
    screen.only(&["temp"]);
    screen.send(Msg::Preview);
    screen.finish_scan(&rows);
    assert_eq!(screen.s.selected, set(&["cache"]));
}

#[test]
fn a_failed_scan_says_why() {
    let mut screen = Screen::new();
    let n = screen.scan;
    screen.send(Msg::Scanning(n, Event::Error("disk on fire".into())));
    assert_eq!(screen.s.scan_error.as_deref(), Some("disk on fire"));
    screen.send(Msg::Preview);
    assert_eq!(screen.s.scan_error, None);
}

#[test]
fn a_rescan_measures_again_and_the_numbers_stop_being_from_the_cache() {
    let mut screen = Screen::listed(Settings::default(), remembered(&Settings::default()));
    screen.now += 5000;
    screen.send(Msg::Preview);
    assert_eq!(screen.size("cache"), Some(100), "the old size stays until the new one lands");
    let mut rows = found();
    rows[0] = size("cache", 70);
    screen.finish_scan(&rows);
    assert_eq!((screen.size("cache"), screen.s.scanned_at), (Some(70), Some(NOW + 5000)));
    assert!(!screen.s.selected_from_cache() && !screen.s.restored && screen.row("cache").files.is_some());
}

// -------------------------------------------------------------- ticking

#[test]
fn every_change_of_the_ticks_is_saved_without_the_wipe() {
    let mut screen = Screen::scanned();
    let effects = screen.send(Msg::Toggle("logs".into()));
    assert_eq!(effects, [Effect::Set("deepCleanSelection", json!(["cache", "logs", "temp"]))]);
    screen.send(Msg::Toggle("wipe".into()));
    assert_eq!(screen.send(Msg::WarningYes(true)), [], "neither the tick nor \"stop asking\" is kept");
    assert!(screen.s.selected.contains("wipe"));
}

#[test]
fn a_risky_rule_is_asked_about_before_it_is_ticked() {
    let mut screen = Screen::scanned();
    screen.send(Msg::Toggle("cookies".into()));
    assert_eq!(screen.s.warning().unwrap().rule.id, "cookies");
    assert!(!screen.s.selected.contains("cookies"));
    screen.send(Msg::WarningNo);
    assert!(screen.s.warning().is_none() && !screen.s.selected.contains("cookies"));
    screen.send(Msg::Toggle("cookies".into()));
    screen.send(Msg::WarningYes(false));
    assert!(screen.s.selected.contains("cookies"));
    assert_eq!(screen.settings.rest.get("acknowledgedCleanWarnings").and_then(Value::as_array).map_or(0, Vec::len), 0);
    // Unticking cannot lose anything.
    screen.send(Msg::Toggle("cookies".into()));
    assert!(screen.s.warning().is_none() && !screen.s.selected.contains("cookies"));
}

#[test]
fn a_remembered_yes_is_for_that_one_rule() {
    let mut screen = Screen::scanned();
    screen.send(Msg::Toggle("cookies".into()));
    screen.send(Msg::WarningYes(true));
    assert_eq!(screen.settings.rest["acknowledgedCleanWarnings"], json!(["cookies"]));
    screen.send(Msg::Toggle("cookies".into()));
    screen.send(Msg::Toggle("cookies".into()));
    assert!(screen.s.warning().is_none() && screen.s.selected.contains("cookies"));
    screen.send(Msg::Toggle("history".into()));
    assert_eq!(screen.s.warning().unwrap().rule.id, "history");
}

#[test]
fn the_wipe_is_asked_about_every_time() {
    let mut screen = Screen::scanned();
    for _ in 0..2 {
        screen.send(Msg::Toggle("wipe".into()));
        assert_eq!(screen.s.warning().unwrap().rule.id, "wipe");
        screen.send(Msg::WarningYes(true));
        screen.send(Msg::Toggle("wipe".into()));
        assert!(!screen.s.selected.contains("wipe"));
    }
}

#[test]
fn select_everything_leaves_out_what_loses_data_the_wipe_and_what_cannot_be_read() {
    let mut screen = Screen::new();
    let mut rows = found();
    rows[4].accessible = false;
    screen.finish_scan(&rows);
    screen.send(Msg::SelectEverything);
    assert_eq!(screen.s.selected, set(&["cache", "temp"]));
    screen.settings.set_rest("acknowledgedCleanWarnings", json!(["history", "wipe"]));
    screen.send(Msg::SelectEverything);
    assert_eq!(screen.s.selected, set(&["cache", "history", "temp"]));
    screen.send(Msg::ClearSelection);
    assert!(screen.s.selected.is_empty() && !screen.s.can_clean());
}

#[test]
fn recommended_ticks_what_simple_mode_would_clean_and_nothing_else() {
    let mut screen = Screen::scanned();
    screen.send(Msg::ClearSelection);
    screen.send(Msg::Toggle("logs".into()));
    screen.send(Msg::SelectRecommended);
    assert_eq!(screen.s.selected, set(&["cache", "temp"]));
    assert!(screen.s.warnings.is_empty(), "nothing it ticks has to be asked about");
    screen.start_clean();
    let before = screen.s.selected.clone();
    assert_eq!(screen.send(Msg::SelectRecommended), []);
    assert_eq!(screen.s.selected, before, "what is being cleaned stays as it is");
}

#[test]
fn a_category_ticks_its_ordinary_rules_and_asks_about_the_others_in_turn() {
    let mut screen = Screen::scanned();
    screen.send(Msg::ClearSelection);
    screen.send(Msg::ToggleCategory("Browser".into()));
    assert_eq!(screen.s.selected, set(&["cache"]));
    assert_eq!(screen.s.warnings, ["cookies", "history"]);
    screen.send(Msg::WarningNo);
    screen.send(Msg::WarningYes(false));
    assert_eq!(screen.s.selected, set(&["cache", "history"]));
    // Partly ticked: the next press clears it.
    screen.send(Msg::ToggleCategory("Browser".into()));
    assert!(screen.s.selected.is_empty());
    screen.send(Msg::ToggleCategory("System".into()));
    assert_eq!((screen.s.selected.clone(), screen.s.warnings.len()), (set(&["logs", "temp"]), 0));
}

#[test]
fn with_a_filter_a_category_acts_on_what_is_shown() {
    let mut screen = Screen::scanned();
    screen.send(Msg::ClearSelection);
    screen.send(Msg::Filter("  TEMP ".into()));
    assert_eq!(screen.shown(), ["temp"]);
    {
        let env = screen.env();
        let groups = screen.s.shown(&env);
        assert_eq!((groups[0].of, screen.s.tick(&groups[0].rows)), (3, Tick::None));
    }
    screen.send(Msg::ToggleCategory("System".into()));
    assert_eq!(screen.s.selected, set(&["temp"]));
    screen.send(Msg::Filter("system".into()));
    assert_eq!(screen.shown(), ["temp", "logs", "wipe"], "a category's own name shows all of it");
    screen.send(Msg::Filter("zzz".into()));
    assert!(screen.shown().is_empty() && screen.s.selected.len() == 1);
}

#[test]
fn rules_that_do_not_apply_can_be_hidden_and_are_counted() {
    let mut screen = Screen::new();
    let mut rows = found();
    rows[4].present = false;
    screen.finish_scan(&rows);
    for (hide, count) in [(true, 1), (false, 0)] {
        screen.settings.set_rest("hideUnavailableRules", json!(hide));
        assert_eq!(screen.s.hidden(&screen.env()), count);
        assert_eq!(screen.shown().contains(&"logs".to_owned()), !hide);
    }
}

// ------------------------------------------------------------- cleaning

#[test]
fn clean_stays_disabled_until_something_ticked_is_measured() {
    let mut screen = Screen::new();
    assert!(!screen.s.can_clean(), "scanning");
    let mut rows = found();
    rows[4].size_bytes = None;
    screen.finish_scan(&rows);
    assert!(screen.s.can_clean());
    screen.only(&["logs"]);
    assert!(!screen.s.can_clean(), "nothing ticked has a size");
    assert_eq!((screen.send(Msg::Ask), screen.s.confirming), (vec![], false));
    screen.only(&["wipe"]);
    assert!(screen.s.can_clean(), "the wipe never has one");
}

#[test]
fn nothing_is_cleaned_on_the_first_press_or_after_cancel() {
    let mut screen = Screen::scanned();
    assert_eq!(screen.send(Msg::Clean), []);
    assert_eq!(screen.send(Msg::Ask), []);
    assert_eq!((screen.s.total().bytes, screen.s.confirming), (150, true));
    screen.send(Msg::CancelAsk);
    assert_eq!(screen.send(Msg::Clean), []);
    assert!(!screen.s.cleaning);
}

#[test]
fn only_what_is_ticked_is_cleaned_and_the_tree_becomes_its_receipt() {
    let mut screen = Screen::scanned();
    let effects = screen.start_clean();
    let ids = vec!["cache".to_owned(), "temp".to_owned()];
    assert_eq!(effects, [Effect::StartClean { number: screen.clean, ids, removal: None }]);
    assert_eq!(screen.shown(), ["cache", "temp"]);
    screen.cleaned(moved("cache", 100));
    assert_eq!((screen.s.clean.current.as_deref(), screen.s.clean.done), (Some("cache"), 1));
    // Nothing can change what is being cleaned, or start a second one.
    for msg in [Msg::Toggle("cache".into()), Msg::ClearSelection, Msg::SelectEverything, Msg::Clean, Msg::Preview] {
        assert_eq!(screen.send(msg), []);
    }
    assert_eq!(screen.send(Msg::ToggleCategory("System".into())), []);
    assert_eq!(screen.s.selected, set(&["cache", "temp"]));
    assert!(screen.s.opened().is_empty(), "coming back to the screen leaves it running");
}

#[test]
fn a_clean_settles_its_rows_clears_the_ticks_and_does_not_scan_again() {
    let mut screen = Screen::scanned();
    screen.start_clean();
    let left = Held { path: r"C:\d\open.log".into(), reason: "in use".into() };
    let effects =
        screen.finish_clean(&[moved("cache", 100), RuleResult { skipped: vec![left], ..moved("temp", 20) }], false);
    assert_eq!((screen.size("cache"), screen.size("temp"), screen.size("logs")), (Some(0), Some(30), Some(7)));
    assert!(!screen.s.cleaning && !screen.s.scanning && !screen.s.confirming && screen.s.selected.is_empty());
    assert_eq!(screen.s.result.as_ref().unwrap().moved_bytes, 120);
    assert!(effects.iter().any(|e| matches!(e, Effect::Remember(m)
        if m.scan.as_ref().unwrap().rules["cache"].size_bytes == Some(0))));
    assert_eq!(screen.settings.rest["deepCleanSelection"], json!([]));
    assert_eq!(screen.s.scanned_at, Some(NOW), "the rows it left were measured when they were");
}

#[test]
fn the_recycle_bins_row_is_empty_once_emptied_unless_the_same_clean_filled_it() {
    for (filled, expected) in [(false, Some(0)), (true, None)] {
        let mut screen = Screen {
            s: DeepClean::default(),
            settings: Settings::default(),
            now: NOW,
            scan: 0,
            clean: 0,
            said: vec![],
        };
        screen.s.opened();
        let rules = parse_rules(
            r#"[{"id":"cache","category":"Browser","name":"Cache","paths":["C:\\a\\*"],"recommended":true},
                {"id":"bin","category":"System","name":"Bin","actions":[{"type":"recyclebin.empty"}],"recommended":true}]"#,
        );
        screen.send(Msg::Listed(Arc::new(Listed { rules: Ok(rules.unwrap()), memory: Memory::default() })));
        screen.finish_scan(&[size("cache", 100), size("bin", 3000)]);
        screen.start_clean();
        let emptied = RuleResult { id: "bin".into(), freed_bytes: 3000, ..RuleResult::default() };
        let cache = RuleResult { recycled: filled, quarantine_batch: None, ..moved("cache", 100) };
        screen.finish_clean(&[emptied, cache], false);
        assert_eq!(screen.size("bin"), expected);
        assert_eq!(screen.size("cache"), Some(0));
    }
}

#[test]
fn a_stopped_clean_finishes_its_rule_keeps_the_ticks_and_settles_what_was_done() {
    let mut screen = Screen::scanned();
    screen.start_clean();
    assert_eq!(screen.send(Msg::StopClean), [Effect::StopClean]);
    assert!(screen.s.cleaning && screen.s.stopping, "the rule in progress finishes");
    assert_eq!(screen.send(Msg::StopClean), []);
    let effects = screen.finish_clean(&[moved("cache", 100)], true);
    assert_eq!((screen.size("cache"), screen.size("temp")), (Some(0), Some(50)));
    assert_eq!(screen.s.selected, set(&["cache", "temp"]));
    assert!(screen.s.result.as_ref().unwrap().stopped && !screen.s.stopping && !screen.s.confirming);
    assert!(effects.iter().any(|e| matches!(e, Effect::SayCleaned { result, .. } if result.stopped)));
}

#[test]
fn a_clean_that_fails_says_why_and_still_shows_what_it_had_done() {
    let mut screen = Screen::scanned();
    screen.start_clean();
    screen.cleaned(moved("cache", 100));
    screen.send(Msg::Cleaning(screen.clean, Event::Error("lost it".into())));
    assert_eq!(screen.s.clean_error.as_deref(), Some("lost it"));
    assert_eq!((screen.size("cache"), screen.s.cleaning, screen.s.confirming), (Some(0), false, false));
}

// -------------------------------------------------------- what happens to files

#[test]
fn the_removal_choice_is_for_this_run_and_sent_only_when_it_differs() {
    let saved_delete = with(&[("deepCleanRemoval", json!("delete"))]);
    let recycle = with(&[("autoQuarantine", json!(false))]);
    for (settings, choose, mode, removal) in [
        (Settings::default(), None, Mode::Quarantine, None),
        (Settings::default(), Some(true), Mode::Delete, Some("delete")),
        (saved_delete.clone(), None, Mode::Delete, Some("delete")),
        (saved_delete, Some(false), Mode::Quarantine, Some("quarantine")),
        (recycle.clone(), None, Mode::Recycle, None),
        (recycle, Some(true), Mode::Delete, Some("delete")),
    ] {
        let mut screen = Screen::listed(settings, Memory::default());
        screen.finish_scan(&found());
        screen.send(Msg::Ask);
        if let Some(delete) = choose {
            screen.send(Msg::DeleteNow(delete));
        }
        assert_eq!(screen.s.mode(&screen.settings), mode);
        let effects = screen.send(Msg::Clean);
        assert!(matches!(&effects[0], Effect::StartClean { removal: r, .. } if *r == removal), "{effects:?}");
        screen.send(Msg::DeleteNow(false));
        assert_eq!(screen.s.mode(&screen.settings), mode, "no choice once it runs");
    }
}

#[test]
fn the_choice_does_not_carry_over_to_the_next_clean() {
    let mut screen = Screen::scanned();
    screen.send(Msg::Ask);
    screen.send(Msg::DeleteNow(true));
    screen.send(Msg::CancelAsk);
    assert_eq!(screen.s.mode(&screen.settings), Mode::Quarantine);
    screen.send(Msg::Ask);
    assert_eq!(screen.s.mode(&screen.settings), Mode::Quarantine);
}

#[test]
fn the_biggest_ticked_files_are_known_for_the_irreversible_prompt() {
    let screen = Screen::scanned();
    let paths: Vec<&str> = screen.s.biggest(3).iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, [r"C:\cache\big", r"C:\temp\big"]);
}

// ----------------------------------------------------------------- undo

fn undo_of(effects: &[Effect]) -> Vec<String> {
    effects
        .iter()
        .find_map(|e| if let Effect::SayCleaned { undo, .. } = e { Some(undo.clone()) } else { None })
        .unwrap()
}

#[test]
fn undo_puts_the_rows_that_came_back_as_they_were() {
    let mut screen = Screen::scanned();
    screen.start_clean();
    let undo = undo_of(&screen.finish_clean(&[moved("cache", 100), moved("temp", 50)], false));
    assert_eq!(undo, [r"C:\q\cache", r"C:\q\temp"]);
    // Only one of the two could be brought back.
    let effects = screen.send(Msg::Restored(vec![r"C:\q\cache".into()]));
    assert_eq!((screen.size("cache"), screen.size("temp")), (Some(100), Some(0)));
    assert!(screen.row("cache").files.is_some());
    assert!(
        matches!(&effects[0], Effect::Remember(m) if m.scan.as_ref().unwrap().rules["cache"].size_bytes == Some(100))
    );
}

#[test]
fn undo_never_overwrites_a_newer_scan() {
    let mut screen = Screen::scanned();
    screen.start_clean();
    screen.finish_clean(&[moved("cache", 100)], false);
    screen.now += 1000;
    screen.send(Msg::Preview);
    let mut rows = found();
    rows[0] = size("cache", 3);
    screen.finish_scan(&rows);
    screen.send(Msg::Restored(vec![r"C:\q\cache".into()]));
    assert_eq!(screen.size("cache"), Some(3));
}

#[test]
fn delete_now_offers_no_undo_even_beside_a_backup_batch() {
    let mut screen = Screen::scanned();
    screen.send(Msg::Ask);
    screen.send(Msg::DeleteNow(true));
    screen.send(Msg::Clean);
    let done = RuleResult { moved_bytes: 0, freed_bytes: 100, ..moved("cache", 0) };
    assert!(undo_of(&screen.finish_clean(&[done], false)).is_empty());
}

// -------------------------------------------------------- as administrator

fn protected() -> Screen {
    let mut screen = Screen::new();
    let mut rows = found();
    rows[4] = RuleScan { accessible: false, size_bytes: Some(0), ..size("logs", 0) };
    screen.finish_scan(&rows);
    screen
}

#[test]
fn the_elevated_clean_is_for_exactly_the_rules_windows_refused() {
    let mut screen = protected();
    let effects = screen.send(Msg::CleanElevated);
    assert_eq!(effects, [Effect::CleanElevated { number: screen.clean, ids: vec!["logs".into()] }]);
    assert!(!screen.s.can_clean() && screen.send(Msg::CleanElevated).is_empty(), "one at a time");
    let done = ElevatedClean::Done { freed_bytes: 0, moved_bytes: 40, results: vec![moved("logs", 40)] };
    screen.send(Msg::ElevatedDone(screen.clean, done));
    assert!(screen.s.unreadable().is_empty() && !screen.s.elevating);
    assert!(screen.row("logs").measured.as_ref().unwrap().rescan_needed);
    assert_eq!(screen.s.selected, set(&["cache", "temp"]), "the ticks were not what was cleaned");
}

#[test]
fn a_declined_uac_leaves_the_screen_as_it_was() {
    let mut screen = protected();
    screen.send(Msg::CleanElevated);
    assert_eq!(screen.send(Msg::ElevatedDone(screen.clean, ElevatedClean::Cancelled)), []);
    assert_eq!((screen.s.unreadable(), screen.s.elevated_error.clone()), (vec!["logs".to_owned()], None));
    screen.send(Msg::CleanElevated);
    let effects = screen.send(Msg::ElevatedDone(screen.clean, ElevatedClean::Failed("broke".into())));
    assert_eq!(effects, [Effect::SayFailed("broke".into())]);
    assert_eq!(screen.s.elevated_error.as_deref(), Some("broke"));
}

// ---------------------------------------------------------------- words

fn said(results: Vec<RuleResult>) -> String {
    let result = CleanResult {
        freed_bytes: results.iter().map(|r| r.freed_bytes).sum(),
        moved_bytes: results.iter().map(|r| r.moved_bytes).sum(),
        results,
        stopped: false,
    };
    words::result_text(&Catalog::load("en"), &result, SizeUnits::Binary)
}

#[test]
fn moved_and_freed_are_never_one_number() {
    let freed = RuleResult { freed_bytes: 2048, ..RuleResult::default() };
    let both = said(vec![moved("a", 1024), freed.clone()]);
    assert!(both.contains("Freed 2") && both.contains("Moved 1") && both.contains("to Quarantine"), "{both}");
    assert!(!said(vec![moved("a", 1024)]).contains("Freed"));
    assert!(!said(vec![freed]).contains("Moved"));
    assert!(said(vec![]).starts_with("Freed 0"));
    let recycled = RuleResult { moved_bytes: 1024, recycled: true, ..RuleResult::default() };
    assert!(said(vec![recycled]).contains("Recycle Bin"));
    let waiting = RuleResult { scheduled_for_restart: Some(3), ..moved("a", 1024) };
    assert!(said(vec![waiting]).contains("restart: 3"));
}

#[test]
fn a_file_the_guards_kept_is_not_called_locked() {
    let held = |path: &str, reason: &str| Held { path: path.into(), reason: reason.into() };
    let skipped = vec![held("a", "in use"), held("b", "excluded"), held("c", ""), held("d", "Access is denied")];
    let result = CleanResult { results: vec![RuleResult { skipped, ..RuleResult::default() }], ..Default::default() };
    assert_eq!(words::locked_files(&result), ["a", "c", "d"]);
}

#[test]
fn rules_read_in_the_language_on_screen_and_are_found_in_english_too() {
    let builtin = prune_core::clean::rules::load_builtin().unwrap();
    let rule = builtin.iter().find(|r| r.id == "brave_cache").unwrap();
    let greek = Catalog::load("el");
    let name = words::rule_name(&greek, rule);
    assert_ne!(name, rule.name);
    assert!(words::rule_matches(&greek, rule, &name.to_lowercase()));
    assert!(words::rule_matches(&greek, rule, &rule.name.to_lowercase()));
    let imported = Rule { id: "no-such".into(), imported: true, user_defined: true, ..rule.clone() };
    assert_eq!(words::rule_name(&greek, &imported), rule.name);
    for r in &builtin {
        assert!(!words::rule_name(&greek, r).contains("cleaner."), "{}", r.id);
    }
}

// --------------------------------------------------------------- saving

#[test]
fn an_older_save_never_lands_on_a_newer_one() {
    let written = Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut saver = Saver::default();
    let mut save = |n: u8| {
        let written = written.clone();
        saver.save(move || written.lock().unwrap().push(n))
    };
    let (first, second) = (save(1), save(2));
    second();
    first();
    assert_eq!(*written.lock().unwrap(), [2]);
}

/// Through the real app, without running a task: nothing is scanned or written.
#[test]
fn a_finished_clean_says_so_with_an_undo_that_brings_its_rows_back() {
    let mut app = App::new(Startup::default());
    drop(app.update(Message::Navigate(prune_app::screen::Screen::DeepClean)));
    let send = |app: &mut App, msg: Msg| drop(app.update(Message::DeepClean(msg)));
    send(&mut app, Msg::Listed(Arc::new(Listed { rules: Ok(rules()), memory: Memory::default() })));
    // The app numbers its runs from 1: this is the automatic scan.
    send(&mut app, Msg::Scanning(1, Event::Start { total: 6 }));
    for row in found() {
        send(&mut app, Msg::Scanning(1, Event::Scanned(Box::new(row))));
    }
    send(&mut app, Msg::Scanning(1, Event::ScanDone(ScanSummary { aborted: false, total: 6, scanned: 6 })));
    send(&mut app, Msg::Ask);
    send(&mut app, Msg::Clean);
    let open = Held { path: r"C:\d\open.log".into(), reason: "in use".into() };
    let results = vec![moved("cache", 100), RuleResult { skipped: vec![open], ..moved("temp", 20) }];
    let done = ExecSummary { results, ..ExecSummary::default() };
    send(&mut app, Msg::Cleaning(2, Event::CleanDone(done)));

    let list = app.toasts().list();
    let done = list.iter().find(|t| t.action.is_some()).expect("a toast with a button");
    assert!(done.message.starts_with("Cleanup complete. Moved 120"), "{}", done.message);
    let dirs = vec![r"C:\q\cache".to_owned(), r"C:\q\temp".to_owned()];
    assert_eq!(done.action.as_ref().unwrap().1, ToastAction::Undo(dirs.clone()));
    let locked = list.iter().find(|t| t.action.is_none()).expect("a toast about the open file");
    assert_eq!(locked.paths, [r"C:\d\open.log"]);

    let back = prune_app::uninstall::flow::Restored { restored: dirs, ..Default::default() };
    drop(app.update(Message::Undone(back, 2)));
    let sizes: Vec<Option<u64>> = app.deep_clean().rows().take(4).map(Row::size).collect();
    assert_eq!(sizes, [Some(100), Some(20), Some(30), Some(50)]);
}

// ----------------------------------------------------- shared with the Dashboard

/// The rules are read for the Dashboard; the screen was never opened.
fn preloaded(memory: Memory) -> Screen {
    let mut screen =
        Screen { s: DeepClean::default(), settings: Settings::default(), now: NOW, scan: 0, clean: 0, said: vec![] };
    assert_eq!(screen.s.preload(), [Effect::Load]);
    screen.send(Msg::Listed(Arc::new(Listed { rules: Ok(rules()), memory })));
    screen
}

#[test]
fn rules_read_for_the_dashboard_start_no_scan_and_save_nothing() {
    let mut screen = preloaded(Memory::default());
    assert!(!screen.s.scanning && !screen.said.iter().any(|e| matches!(e, Effect::StartScan(_) | Effect::Set(..))));
    assert_eq!(screen.s.preload(), [], "they are there");
    // The first real visit still owes its scan, once.
    assert_eq!(screen.s.opened(), [Effect::Load]);
    screen.send(Msg::Listed(Arc::new(Listed { rules: Ok(rules()), memory: Memory::default() })));
    assert!(screen.s.scanning);
    screen.finish_scan(&found());
    assert_eq!(screen.s.opened(), [Effect::Load]);
    let again = screen.send(Msg::Listed(Arc::new(Listed { rules: Ok(rules()), memory: Memory::default() })));
    assert!(!screen.s.scanning && !again.iter().any(|e| matches!(e, Effect::StartScan(_))));
}

#[test]
fn a_scan_from_the_dashboard_is_the_one_the_screen_shows() {
    let mut screen = preloaded(Memory::default());
    screen.send(Msg::Preview);
    screen.finish_scan(&found());
    assert_eq!(screen.s.opened(), [Effect::Load]);
    screen.send(Msg::Listed(Arc::new(Listed { rules: Ok(rules()), memory: Memory::default() })));
    assert!(!screen.s.scanning && screen.s.has_scanned);
}

#[test]
fn the_plan_is_what_is_recommended_and_loses_nothing() {
    let mut screen = preloaded(Memory::default());
    assert_eq!(screen.s.plan(), Default::default(), "nothing is measured yet");
    screen.send(Msg::Preview);
    screen.finish_scan(&found());
    let plan = screen.s.plan();
    for id in &plan.ids {
        let row = screen.s.rows().find(|r| r.rule.id == *id).unwrap();
        assert!(row.rule.recommended && !row.rule.risky && !row.rule.confirm_every_time);
    }
    assert!(!plan.ids.is_empty() && plan.bytes > 0 && !plan.from_cache);
    assert!(screen.s.junk().0 >= plan.bytes && screen.s.junk().1 >= plan.ids.len());
}

#[test]
fn the_dashboards_clean_leaves_the_ticks_and_the_screens_own_result_alone() {
    let mut screen = Screen::scanned();
    screen.only(&["logs"]);
    let started = screen.send(Msg::CleanThese(vec!["cache".into(), "not a rule".into()]));
    let ids = started.iter().find_map(|e| match e {
        Effect::StartClean { ids, removal: None, .. } => Some(ids.clone()),
        _ => None,
    });
    assert_eq!(ids, Some(vec!["cache".to_owned()]));
    assert!(screen.send(Msg::CleanThese(vec!["temp".into()])).is_empty(), "one at a time");
    screen.finish_clean(&[RuleResult { id: "cache".into(), moved_bytes: 5, ..RuleResult::default() }], false);
    assert_eq!(screen.s.selected, set(&["logs"]));
    assert!(screen.s.result.is_none());
    assert_eq!(screen.s.quick_result.as_ref().unwrap().as_ref().unwrap().moved_bytes, 5);
    screen.send(Msg::SeenQuick);
    assert!(screen.s.quick_result.is_none());
    // The next one is the screen's own again.
    screen.start_clean();
    screen.finish_clean(&[RuleResult { id: "logs".into(), freed_bytes: 1, ..RuleResult::default() }], false);
    assert!(screen.s.result.is_some() && screen.s.quick_result.is_none());
}

// ------------------------------------------------------------ how far a clean is

#[test]
fn a_clean_says_how_much_is_done_by_the_files_and_how_long_is_left() {
    let mut rows = found();
    rows[0].file_count = Some(300); // cache
    rows[3].file_count = Some(100); // temp
    let mut screen = Screen::new();
    screen.finish_scan(&rows);
    screen.start_clean();
    let clean = screen.clean;
    let inside = |screen: &mut Screen, id: &str, done: u64, total: u64| {
        let progress = RuleProgress::Remove { done, total };
        screen.send(Msg::Cleaning(clean, Event::Progress { id: id.into(), progress }));
    };
    screen.send(Msg::Cleaning(clean, Event::Start { total: 2 }));
    assert_eq!((screen.s.cleaned_percent(), screen.s.time_left_ms()), (0, None), "too soon to guess");
    // Half of the big rule, ten seconds in: 150 of 400 files, the other 250 at
    // the same pace are 16.7 s, said to the next five.
    screen.now += 10_000;
    inside(&mut screen, "cache", 300, 600);
    assert_eq!((screen.s.cleaned_percent(), screen.s.time_left_ms()), (37, Some(20_000)));
    screen.cleaned(moved("cache", 100));
    assert_eq!(screen.s.cleaned_percent(), 75);
    screen.cleaned(moved("temp", 50));
    assert_eq!(screen.s.cleaned_percent(), 100);
    assert_eq!(screen.s.time_left_ms(), None, "nothing is left to wait for");
}

#[test]
fn a_new_clean_starts_from_nothing() {
    let mut screen = Screen::scanned();
    screen.start_clean();
    screen.finish_clean(&[moved("cache", 100), moved("temp", 50)], false);
    screen.finish_scan(&found());
    screen.only(&["logs"]);
    screen.start_clean();
    assert_eq!((screen.s.cleaned_percent(), screen.s.time_left_ms()), (0, None));
}

#[test]
fn no_time_is_guessed_while_a_free_space_wipe_is_still_to_run() {
    let mut screen = Screen::scanned();
    screen.only(&["cache", "wipe"]);
    screen.start_clean();
    let clean = screen.clean;
    screen.send(Msg::Cleaning(clean, Event::Start { total: 2 }));
    screen.now += 10_000;
    screen.cleaned(moved("cache", 100));
    assert!(screen.s.cleaned_percent() > 0 && screen.s.cleaned_percent() < 100);
    assert_eq!(screen.s.time_left_ms(), None, "a wipe can take hours whatever the files took");
}
