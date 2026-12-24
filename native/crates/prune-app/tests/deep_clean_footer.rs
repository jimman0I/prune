//! What stands around the Deep Clean tree: the log, the footer and the question
//! it asks, the banners, and the warning before a risky tick (3.x's
//! `DeepClean.*.render.test` cases). Nothing is scanned, cleaned or deleted.
use std::collections::HashMap;
use std::sync::Arc;

use iced::advanced::layout::{Layout, Limits, Node};
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, clipboard};
use iced::{Element, Event, Point, Rectangle, Size, mouse};
use prune_app::applications::widgets::IconHandle;
use prune_app::deep_clean::log::{Line, Tone, counter, fitted, lines};
use prune_app::deep_clean::state::{Effect, Listed, Mode};
use prune_app::deep_clean::tree::Ctx;
use prune_app::deep_clean::{DeepClean, Env, Msg, banners, ends, footer, log, warning};
use prune_app::measure;
use prune_app::render::{Image, draw_view, register_fonts, write_png};
use prune_app::theme::palette;
use prune_core::clean::actions::{deepscan, wipe};
use prune_core::clean::engine::{Event as Job, ExecSummary, RuleProgress, RuleResult, RuleScan, ScanSummary};
use prune_core::clean::guards::Held;
use prune_core::clean::jobs::ElevatedClean;
use prune_core::clean::rules::parse_rules;
use prune_core::clean::top_files::TopFile;
use prune_core::clean::ui_memory::Memory;
use prune_core::i18n::{Catalog, LANGUAGES};
use prune_core::settings::{Settings, SizeUnits};
use serde_json::json;

const RULES: &str = r#"[
 {"id":"cache","category":"Brave","name":"Cache","description":"Saved copies of pages.","paths":["C:\\a\\*"]},
 {"id":"cookies","category":"Brave","name":"Cookies","description":"Signs you out of every site.","paths":["C:\\b\\*"],"risky":true},
 {"id":"silent","category":"Brave","name":"Sessions","description":" ","paths":["C:\\c\\*"],"risky":true},
 {"id":"temp","category":"Windows","name":"Temp files","description":"Left behind.","paths":["C:\\d\\*"]},
 {"id":"logs","category":"Windows","name":"Logs","description":"Old logs.","paths":["C:\\e\\*"]},
 {"id":"wipe","category":"Windows","name":"Free space","actions":[{"type":"wipe.freespace"}],"confirmEveryTime":true}]"#;
const MB: u64 = 1_048_576;

struct Screen {
    s: DeepClean,
    settings: Settings,
    catalog: Catalog,
    icons: HashMap<String, IconHandle>,
    elevated: bool,
}

fn scan(id: &str, size: Option<u64>) -> RuleScan {
    RuleScan {
        id: id.into(),
        size_bytes: size,
        file_count: size.map(|_| 1),
        present: true,
        accessible: true,
        ..RuleScan::default()
    }
}

fn result(id: &str) -> RuleResult {
    RuleResult { id: id.into(), ..RuleResult::default() }
}

impl Screen {
    fn listed() -> Screen {
        register_fonts();
        let mut settings = Settings::default();
        settings.rest.insert("hideUnavailableRules".into(), json!(false));
        let mut s = Screen {
            s: DeepClean::default(),
            settings,
            catalog: Catalog::load("en"),
            icons: HashMap::new(),
            elevated: false,
        };
        s.send(Msg::Listed(Arc::new(Listed { rules: Ok(parse_rules(RULES).unwrap()), memory: Memory::default() })));
        s
    }
    /// Scanned with these sizes, and nothing ticked.
    fn scanned(scans: Vec<RuleScan>) -> Screen {
        let mut s = Screen::listed();
        // The scan the list itself started.
        let number = 1;
        let total = scans.len();
        s.send(Msg::Scanning(number, Job::Start { total }));
        for one in scans {
            s.send(Msg::Scanning(number, Job::Scanned(Box::new(one))));
        }
        s.send(Msg::Scanning(number, Job::ScanDone(ScanSummary { aborted: false, total, scanned: total })));
        s.send(Msg::ClearSelection);
        s
    }
    fn usual() -> Screen {
        let files = (0..5).map(|i| TopFile { path: format!(r"C:\a\file {i}.bin"), size_bytes: (9 - i) * MB }).collect();
        Screen::scanned(vec![
            RuleScan { files: Some(files), ..scan("cache", Some(64 * MB)) },
            scan("cookies", Some(MB)),
            scan("temp", Some(8 * MB)),
            RuleScan { accessible: false, ..scan("logs", Some(0)) },
            scan("wipe", None),
        ])
    }
    fn send(&mut self, msg: Msg) -> Vec<Effect> {
        let env = Env { settings: &self.settings, catalog: self.catalog, now_ms: 0 };
        self.s.update(msg, &env)
    }
    /// Asks and answers yes: the number of the clean that starts.
    fn clean(&mut self) -> u64 {
        self.send(Msg::Ask);
        let started = self.send(Msg::Clean);
        let number = started.iter().find_map(|e| match e {
            Effect::StartClean { number, .. } => Some(*number),
            _ => None,
        });
        number.unwrap_or_else(|| panic!("no clean started: {started:?}"))
    }
    fn cleaned(&mut self, results: Vec<RuleResult>) {
        let number = self.clean();
        self.send(Msg::Cleaning(number, Job::Start { total: results.len() }));
        for one in results.clone() {
            let event = Job::Cleaned { name: None, category: None, result: Box::new(one) };
            self.send(Msg::Cleaning(number, event));
        }
        self.send(Msg::Cleaning(number, Job::CleanDone(ExecSummary { results, ..ExecSummary::default() })));
    }
    fn ctx(&self) -> Ctx<'_> {
        Ctx {
            catalog: &self.catalog,
            palette: palette(true),
            settings: &self.settings,
            units: SizeUnits::default(),
            elevated: self.elevated,
            icons: &self.icons,
        }
    }
    fn outcome(&self) -> banners::Outcome {
        banners::outcome(self.s.result.as_ref().expect("a result"), &self.ctx())
    }
    fn footer(&self) -> Element<'_, Msg> {
        footer::view(&self.s, self.ctx(), 0)
    }
}

fn draw(element: Element<'_, Msg>, width: u32, height: u32) -> Image {
    draw_view(element, palette(true), true, Size::new(width, height), 1.0, &[], None)
}

fn laid_out(element: &mut Element<'_, Msg>, size: Size) -> (Tree, Node) {
    let renderer = iced_tiny_skia::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
    let mut state = Tree::new(element.as_widget());
    let node = element.as_widget_mut().layout(&mut state, &renderer, &Limits::new(Size::ZERO, size));
    (state, node)
}

/// Everything any press inside `size` says, by pressing every 6 px.
fn pressable(mut element: Element<'_, Msg>, size: Size) -> String {
    let renderer = iced_tiny_skia::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
    let (mut state, node) = laid_out(&mut element, size);
    let mut out = Vec::new();
    for y in (3..node.size().height as u32).step_by(6) {
        for x in (3..size.width as u32).step_by(6) {
            let at = Point::new(x as f32, y as f32);
            for event in [
                mouse::Event::CursorMoved { position: at },
                mouse::Event::ButtonPressed(mouse::Button::Left),
                mouse::Event::ButtonReleased(mouse::Button::Left),
            ] {
                element.as_widget_mut().update(
                    &mut state,
                    &Event::Mouse(event),
                    Layout::new(&node),
                    mouse::Cursor::Available(at),
                    &renderer,
                    &mut clipboard::Null,
                    &mut Shell::new(&mut out),
                    &Rectangle::with_size(size),
                );
            }
        }
    }
    let mut said: Vec<String> = out.iter().map(|m| format!("{m:?}")).collect();
    said.sort();
    said.dedup();
    said.join(" ")
}

/* -------------------------------------------------------------- the footer */

#[test]
fn clean_stays_disabled_until_something_ticked_is_measured() {
    let mut s = Screen::listed();
    s.send(Msg::ClearSelection);
    s.send(Msg::Toggle("cache".into()));
    assert!(!s.s.can_clean());
    let size = Size::new(1400.0, 400.0);
    assert!(!pressable(s.footer(), size).contains("Ask"));
    // Measured, but not what is ticked.
    let mut s = Screen::scanned(vec![scan("cache", Some(MB)), scan("wipe", None)]);
    assert!(!pressable(s.footer(), size).contains("Ask"));
    s.send(Msg::Toggle("cache".into()));
    assert!(pressable(s.footer(), size).contains("Ask"));
}

#[test]
fn a_total_nobody_measured_says_so() {
    let mut s = Screen::listed();
    s.send(Msg::ClearSelection);
    assert_eq!(footer::total(&s.s, &s.ctx()).1, "not measured yet");
    let mut s = Screen::usual();
    s.send(Msg::Toggle("cache".into()));
    let (lead, amount, missing) = footer::total(&s.s, &s.ctx());
    assert_eq!((lead.as_str(), missing), ("Total space to free:", None));
    assert!(amount.starts_with("6"), "{amount}");
}

#[test]
fn stop_stands_where_preview_was_while_a_scan_runs() {
    let mut s = Screen::listed();
    let size = Size::new(1400.0, 400.0);
    let rest = pressable(s.footer(), size);
    if s.s.scanning {
        assert!(rest.contains("StopScan") && !rest.contains("Preview"), "{rest}");
        s.send(Msg::StopScan);
    }
    let rest = pressable(s.footer(), size);
    assert!(rest.contains("Preview") && !rest.contains("StopScan"), "{rest}");
    s.send(Msg::Preview);
    let running = pressable(s.footer(), size);
    assert!(running.contains("StopScan") && !running.contains("Preview"), "{running}");
}

#[test]
fn the_hint_goes_once_a_scan_has_run() {
    let mut s = Screen::listed();
    s.send(Msg::StopScan);
    assert_eq!(footer::preview_first(&s.s, &s.ctx()).as_deref(), Some("Preview first to see what will be freed."));
    assert_eq!(footer::measured_when(&s.s, &s.ctx(), 0), None);
    let s = Screen::usual();
    assert_eq!(footer::preview_first(&s.s, &s.ctx()), None);
    assert_eq!(footer::measured_when(&s.s, &s.ctx(), 300_000).as_deref(), Some("Last measured: 5 minutes ago"));
}

#[test]
fn it_says_what_clean_does_with_the_files() {
    let mut s = Screen::usual();
    for (mode, words) in [
        (Mode::Quarantine, "Moves to Quarantine."),
        (Mode::Recycle, "Moves to the Recycle Bin."),
        (Mode::Delete, "Deletes immediately."),
    ] {
        assert_eq!(footer::mode_words(mode, &s.ctx()), words);
    }
    s.send(Msg::Toggle("cache".into()));
    assert!(pressable(s.footer(), Size::new(1400.0, 400.0)).contains("ClearSelection"));
}

/* ------------------------------------------------------------ the question */

#[test]
fn the_question_says_how_many_how_much_and_what_happens() {
    let mut s = Screen::usual();
    s.send(Msg::Toggle("cache".into()));
    assert!(s.send(Msg::Ask).iter().all(|e| !matches!(e, Effect::StartClean { .. })), "the first click cleans nothing");
    assert!(s.s.confirming);
    let q = footer::question(&s.s, &s.ctx());
    assert!(q.prompt.starts_with("Move 1 item (6") && q.prompt.ends_with("to Quarantine?"), "{}", q.prompt);
    assert_eq!((q.yes.as_str(), q.mode), ("Move to Quarantine", Mode::Quarantine));
    // Nothing is lost, so no file is named.
    assert!(q.notes.is_empty(), "{:?}", q.notes);
    let words = pressable(s.footer(), Size::new(1400.0, 400.0));
    for one in ["CancelAsk", "Clean", "DeleteNow(true)", "DeleteNow(false)"] {
        assert!(words.contains(one), "{one} in {words}");
    }
    s.send(Msg::CancelAsk);
    assert!(!s.s.confirming && s.s.selected.contains("cache"));
}

#[test]
fn deleting_now_names_the_three_largest_files() {
    let mut s = Screen::usual();
    s.send(Msg::Toggle("cache".into()));
    s.send(Msg::Ask);
    s.send(Msg::DeleteNow(true));
    let q = footer::question(&s.s, &s.ctx());
    assert_eq!((q.yes.as_str(), q.mode), ("Delete", Mode::Delete));
    let [note] = q.notes.as_slice() else { panic!("{:?}", q.notes) };
    assert!(note.starts_with("Largest: file 0.bin (") && note.contains("file 2.bin") && !note.contains("file 3.bin"));
    assert!(!note.contains(r"C:\"), "a name, not a path: {note}");
}

#[test]
fn a_wipe_is_named_and_a_size_not_known_is_never_a_zero() {
    let mut s = Screen::usual();
    s.send(Msg::Toggle("cache".into()));
    s.s.selected.insert("wipe".into());
    let q = footer::question(&s.s, &s.ctx());
    assert!(q.prompt.contains("Move 2 items (") && q.prompt.ends_with("which can take hours."), "{}", q.prompt);
    s.s.selected.remove("cache");
    let q = footer::question(&s.s, &s.ctx());
    assert!(q.prompt.starts_with("Move 1 item (size not measured)"), "{}", q.prompt);
}

#[test]
fn cancel_becomes_stop_once_the_clean_runs_and_stop_says_it_is_stopping() {
    let mut s = Screen::usual();
    s.send(Msg::Toggle("cache".into()));
    let size = Size::new(1400.0, 400.0);
    let number = s.clean();
    let running = pressable(s.footer(), size);
    assert!(running.contains("StopClean") && !running.contains("CancelAsk"), "{running}");
    assert!(!running.contains("DeleteNow") && !running.contains("ClearSelection"), "{running}");
    assert!(s.send(Msg::StopClean).contains(&Effect::StopClean));
    assert!(s.s.stopping);
    // Nothing is left to press: the rule it is on is finished first.
    assert_eq!(pressable(s.footer(), size), "");
    // What was ticked still is, and what was done is told as stopped.
    s.send(Msg::Cleaning(number, Job::CleanDone(ExecSummary { aborted: true, ..ExecSummary::default() })));
    assert!(s.s.selected.contains("cache"));
    assert!(s.outcome().words.starts_with("Cleanup stopped. "), "{}", s.outcome().words);
}

/* ------------------------------------------------------------- the banners */

#[test]
fn moved_and_freed_are_never_one_number() {
    let mut s = Screen::usual();
    s.send(Msg::Toggle("cache".into()));
    s.cleaned(vec![
        RuleResult { freed_bytes: 1024, ..result("cache") },
        RuleResult { moved_bytes: 2048, quarantine_batch: Some(r"C:\q\1".into()), ..result("temp") },
    ]);
    let said = s.outcome();
    assert!(said.words.contains("Freed 1") && said.words.contains("Moved 2"), "{}", said.words);
    assert!(!said.words.contains('3'), "{}", said.words);
    assert!(said.to_quarantine);
    let view = banners::view(&s.s, s.ctx()).unwrap();
    assert!(pressable(view, Size::new(1000.0, 400.0)).contains("OpenQuarantine"));
}

#[test]
fn freed_space_or_the_recycle_bin_offers_no_quarantine() {
    let mut s = Screen::usual();
    s.send(Msg::Toggle("cache".into()));
    s.cleaned(vec![RuleResult { freed_bytes: 5 * 1024, ..result("cache") }]);
    // One sentence stands alone, without a full stop.
    assert!(s.outcome().words.starts_with("Freed 5") && !s.outcome().words.ends_with('.'));
    assert!(!s.outcome().to_quarantine);
    s.send(Msg::Toggle("temp".into()));
    s.cleaned(vec![RuleResult { moved_bytes: 5 * 1024, recycled: true, ..result("temp") }]);
    assert!(s.outcome().words.contains("Recycle Bin") && !s.outcome().to_quarantine);
}

#[test]
fn locked_files_are_counted_scheduled_and_the_refusal_is_said() {
    let held = |reason: &str| Held { path: r"C:\a\one".into(), reason: reason.into() };
    let mut s = Screen::usual();
    s.send(Msg::Toggle("cache".into()));
    s.cleaned(vec![RuleResult { freed_bytes: 1024, ..result("cache") }]);
    assert_eq!(s.outcome().schedule_refused, None);
    let plain = s.outcome().words;
    s.send(Msg::Toggle("temp".into()));
    s.cleaned(vec![RuleResult {
        freed_bytes: 1024,
        skipped: vec![held("locked: needs administrator to delete at restart"), held("too recent")],
        scheduled_for_restart: Some(2),
        ..result("temp")
    }]);
    let said = s.outcome();
    assert!(said.words.contains("Locked files to be deleted at the next restart: 2."), "{}", said.words);
    assert!(said.words.len() > plain.len());
    assert!(said.schedule_refused.unwrap().contains("needs administrator rights"));
}

#[test]
fn a_failure_gives_its_reason() {
    let mut s = Screen::usual();
    s.send(Msg::Preview);
    s.s.scan_error = Some("disk gone".into());
    s.s.clean_error = Some("refused".into());
    let said = banners::failures(&s.s, &s.ctx());
    assert_eq!(said, ["Couldn't scan: disk gone", "Couldn't clean: refused"]);
}

#[test]
fn the_rules_windows_refused_are_offered_to_an_administrator() {
    let mut s = Screen::usual();
    let said = banners::refused(&s.s, &s.ctx()).unwrap();
    assert!(said.can_ask && said.words.contains('1') && said.words.to_lowercase().contains("administrator"));
    let wide = Size::new(1000.0, 300.0);
    assert!(pressable(banners::view(&s.s, s.ctx()).unwrap(), wide).contains("CleanElevated"));
    let sent = s.send(Msg::CleanElevated);
    assert!(sent.iter().any(|e| matches!(e, Effect::CleanElevated { ids, .. } if ids == &["logs"])), "{sent:?}");
    // Asked once: the button is off until Windows answers.
    assert!(!pressable(banners::view(&s.s, s.ctx()).unwrap(), wide).contains("CleanElevated"));
}

#[test]
fn as_administrator_windows_itself_protects_them() {
    let mut s = Screen::usual();
    s.elevated = true;
    let said = banners::refused(&s.s, &s.ctx()).unwrap();
    assert!(!said.can_ask && said.words.to_lowercase().contains("protected"), "{}", said.words);
    assert!(!lines(&s.s, &s.ctx()).iter().any(|l| l.detail.contains("needs admin")));
    // Neither while something runs nor when nothing was refused.
    s.send(Msg::Preview);
    assert_eq!(banners::refused(&s.s, &s.ctx()), None);
    let s = Screen::scanned(vec![scan("cache", Some(MB))]);
    assert_eq!(banners::refused(&s.s, &s.ctx()), None);
    assert!(banners::view(&s.s, s.ctx()).is_none());
}

#[test]
fn a_declined_uac_leaves_the_screen_as_it_was() {
    let mut s = Screen::usual();
    let before = (s.s.selected.clone(), format!("{:?}", s.s.rows().collect::<Vec<_>>()));
    let sent = s.send(Msg::CleanElevated);
    let number = sent.iter().find_map(|e| match e {
        Effect::CleanElevated { number, .. } => Some(*number),
        _ => None,
    });
    s.send(Msg::ElevatedDone(number.unwrap(), ElevatedClean::Cancelled));
    assert_eq!(before, (s.s.selected.clone(), format!("{:?}", s.s.rows().collect::<Vec<_>>())));
    assert!(s.s.result.is_none() && banners::failures(&s.s, &s.ctx()).is_empty());
    assert!(banners::refused(&s.s, &s.ctx()).unwrap().can_ask, "it can be asked again");
}

/* ----------------------------------------------------------------- the log */

#[test]
fn the_log_tells_four_kinds_of_nothing_apart() {
    let s = Screen::scanned(vec![
        scan("cache", Some(64 * MB)),
        scan("temp", Some(0)),
        RuleScan { present: false, ..scan("cookies", Some(0)) },
        RuleScan { accessible: false, ..scan("logs", Some(0)) },
        scan("wipe", None),
    ]);
    let all = lines(&s.s, &s.ctx());
    assert_eq!(all[0].label, "Brave \u{b7} Cache", "three rules are called Cache");
    assert_eq!(all[0].tone, Tone::Size);
    let mut details: Vec<&str> = all[1..].iter().map(|l| l.detail.as_str()).collect();
    assert_eq!(all[3].tone, Tone::Warning);
    details.sort_unstable();
    details.dedup();
    assert_eq!(details.len(), 4, "{details:?}");
    assert_eq!(counter(&s.s), (5, 5));
}

#[test]
fn a_clean_says_what_happened_to_each_rules_files() {
    let s = Screen::usual();
    let c = s.ctx();
    let say = |r: RuleResult| log::cleaned("Brave \u{b7} Cache".into(), &r, &c);
    let held = vec![Held { path: "x".into(), reason: "locked".into() }];
    let moved = say(RuleResult { moved_bytes: 1024, quarantine_batch: Some("b".into()), ..result("cache") });
    let binned = say(RuleResult { moved_bytes: 1024, recycled: true, ..result("cache") });
    let deleted = say(RuleResult { freed_bytes: 1024, ..result("cache") });
    assert!(moved.label != binned.label && binned.label != deleted.label && deleted.label != moved.label);
    assert_eq!(say(result("cache")).tone, Tone::Muted);
    assert_eq!(say(RuleResult { skipped: held.clone(), ..result("cache") }).tone, Tone::Warning);
    let both = say(RuleResult { freed_bytes: 1024, skipped: held.clone(), ..result("cache") });
    assert!(both.tone == Tone::Size && both.detail.len() > deleted.detail.len());
    // Ran, and refused: not the same as nothing to do.
    let refused = say(RuleResult { vacuumed: true, skipped: held, ..result("cache") });
    let idle = say(RuleResult { vacuumed: true, ..result("cache") });
    assert_eq!((refused.tone, idle.tone), (Tone::Warning, Tone::Muted));
    let failed = say(RuleResult { error: Some("no such drive".into()), ..result("cache") });
    assert_eq!(failed, Line { label: failed.label.clone(), detail: "no such drive".into(), tone: Tone::Warning });
    let one = say(RuleResult { registry_keys_removed: Some(1), ..result("cache") });
    let two = say(RuleResult { registry_keys_removed: Some(2), ..result("cache") });
    assert!(one.detail.contains('1') && two.detail.contains('2') && one.detail.len() < two.detail.len());
}

#[test]
fn a_long_search_and_a_wipe_say_how_far_they_are() {
    let mut s = Screen::listed();
    if !s.s.scanning {
        s.send(Msg::Preview);
    }
    assert_eq!(log::progress(&s.s, &s.ctx()), None);
    assert_eq!(log::empty(&s.s, &s.ctx()), "Starting\u{2026}");
    let walk = deepscan::Progress { dirs: 3, entries: 12_345, matches: 0 };
    s.s.scan.progress = Some(("cache".into(), RuleProgress::Walk(walk)));
    assert!(log::progress(&s.s, &s.ctx()).unwrap().contains("12,345 items checked"));
    let mut wiping = wipe::Progress {
        bytes_written: MB,
        total_bytes: 2 * MB,
        elapsed_ms: 1,
        pass: 1,
        passes: 1,
        pattern: wipe::Pattern::Zeros,
    };
    s.s.scan.progress = Some(("wipe".into(), RuleProgress::Wipe(wiping)));
    let once = log::progress(&s.s, &s.ctx()).unwrap();
    (wiping.pass, wiping.passes) = (2, 3);
    s.s.scan.progress = Some(("wipe".into(), RuleProgress::Wipe(wiping)));
    let thrice = log::progress(&s.s, &s.ctx()).unwrap();
    assert!(once != thrice && thrice.contains('2') && thrice.contains('3'), "{once} / {thrice}");
}

#[test]
fn a_screen_reader_hears_the_start_and_the_end_not_every_rule() {
    let mut s = Screen::usual();
    assert_eq!(log::announcement(&s.s, &s.ctx()).as_deref(), Some("Scan finished. 5 of 5 locations measured."));
    s.send(Msg::Preview);
    let start = log::announcement(&s.s, &s.ctx());
    assert!(start.as_ref().unwrap().starts_with("Scanning"));
    let mut quiet = Screen::listed();
    quiet.send(Msg::StopScan);
    assert_eq!(log::announcement(&quiet.s, &quiet.ctx()), None);
}

#[test]
fn a_line_that_does_not_fit_keeps_its_answer() {
    register_fonts();
    let line =
        Line { label: "A very long program name \u{b7} Cache".into(), detail: "64.0 MB".into(), tone: Tone::Size };
    let (label, detail) = fitted(&line, 160.0);
    assert_eq!(detail, "64.0 MB");
    assert!(label.ends_with('\u{2026}'), "{label}");
    let failed = Line { detail: "The process cannot access the file because it is in use".into(), ..line };
    let (label, detail) = fitted(&failed, 240.0);
    assert!(detail.ends_with('\u{2026}') && label.chars().count() > 3, "{label} / {detail}");
    assert!(measure::width(&label, 11.5, true) + measure::width(&detail, 11.5, true) <= 240.0);
}

/// The log at `size`, wheeled by `up` px, then laid out again with `more` lines:
/// how far its last line ends below the panel.
fn past_the_end(s: &mut Screen, up: f32, more: usize) -> f32 {
    use iced::advanced::widget::Operation;
    use iced::advanced::widget::operation::Scrollable;
    struct Left(f32);
    impl Operation for Left {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn scrollable(
            &mut self,
            _: Option<&iced::advanced::widget::Id>,
            seen: Rectangle,
            all: Rectangle,
            at: iced::Vector,
            _: &mut dyn Scrollable,
        ) {
            self.0 = all.height - seen.height - at.y;
        }
    }
    let renderer = iced_tiny_skia::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
    let size = Size::new(360.0, 200.0);
    let limits = Limits::new(Size::ZERO, size);
    let mut view = log::view(&s.s, s.ctx());
    let (mut state, node) = laid_out(&mut view, size);
    let mut left = Left(-1.0);
    view.as_widget_mut().operate(&mut state, Layout::new(&node), &renderer, &mut left);
    assert!(left.0.abs() < 1.0, "it opens at its end: {}", left.0);
    let at = Point::new(100.0, 150.0);
    let wheel = mouse::Event::WheelScrolled { delta: mouse::ScrollDelta::Pixels { x: 0.0, y: up } };
    view.as_widget_mut().update(
        &mut state,
        &Event::Mouse(wheel),
        Layout::new(&node),
        mouse::Cursor::Available(at),
        &renderer,
        &mut clipboard::Null,
        &mut Shell::new(&mut Vec::new()),
        &Rectangle::with_size(size),
    );
    drop(view);
    for _ in 0..more {
        s.s.scan.log.push(scan("temp", Some(MB)));
    }
    let mut view = log::view(&s.s, s.ctx());
    state.diff(view.as_widget());
    let node = view.as_widget_mut().layout(&mut state, &renderer, &limits);
    view.as_widget_mut().operate(&mut state, Layout::new(&node), &renderer, &mut left);
    left.0
}

#[test]
fn the_log_follows_its_end_until_it_is_scrolled_away_from_it() {
    let long = || Screen::scanned(vec![scan("cache", Some(MB)); 40]);
    assert!(past_the_end(&mut long(), 0.0, 10).abs() < 1.0);
    // A few px is still the end; more is somebody reading.
    assert!(past_the_end(&mut long(), 10.0, 10).abs() < 1.0);
    assert!(past_the_end(&mut long(), 200.0, 10) > 300.0);
}

/* -------------------------------------------------------------- the warning */

#[test]
fn a_risky_tick_is_asked_about_by_program_and_consequence() {
    let mut s = Screen::usual();
    s.send(Msg::Toggle("cookies".into()));
    assert!(!s.s.selected.contains("cookies"), "not ticked while the question is open");
    let words = warning::words(s.s.warning().unwrap(), &s.ctx());
    assert!(words.title.contains("Brave \u{2014} Cookies"), "{}", words.title);
    assert_eq!(words.body, "Signs you out of every site.");
    s.send(Msg::WarningNo);
    assert!(s.s.warning().is_none() && !s.s.selected.contains("cookies"));
    // A rule that does not say what it loses still warns.
    s.send(Msg::Toggle("silent".into()));
    let words = warning::words(s.s.warning().unwrap(), &s.ctx());
    assert_eq!(words.body, s.catalog.t("deepClean.warning.fallbackBody", &[]));
}

#[test]
fn remember_is_saved_only_when_ticked_and_never_carried_to_the_next() {
    let mut s = Screen::usual();
    s.send(Msg::Toggle("cookies".into()));
    s.send(Msg::WarningRemember(true));
    assert!(s.s.remember);
    s.send(Msg::WarningNo);
    s.send(Msg::Toggle("silent".into()));
    assert!(!s.s.remember, "each question opens with it clear");
    let sent = s.send(Msg::WarningYes(false));
    assert!(s.s.selected.contains("silent"));
    assert!(!format!("{sent:?}").contains("cknowledged"), "{sent:?}");
    s.send(Msg::Toggle("cookies".into()));
    let sent = s.send(Msg::WarningYes(true));
    assert!(format!("{sent:?}").contains("cknowledged"), "{sent:?}");
}

#[test]
fn the_warning_can_be_answered_and_its_words_tick_the_box() {
    let mut s = Screen::usual();
    s.send(Msg::Toggle("cookies".into()));
    let said = pressable(warning::view(s.s.warning().unwrap(), false, s.ctx()), Size::new(420.0, 400.0));
    for one in ["WarningNo", "WarningYes(false)", "WarningRemember(true)"] {
        assert!(said.contains(one), "{one} in {said}");
    }
}

/* --------------------------------------------------------------- the layout */

#[test]
fn two_ends_share_a_line_until_they_cannot() {
    let (first, last) = (Size::new(300.0, 20.0), Size::new(200.0, 40.0));
    let (a, b, height) = ends::places(600.0, first, last, 16.0, 8.0);
    assert_eq!((a, b, height), (Point::new(0.0, 10.0), Point::new(400.0, 0.0), 40.0));
    let (a, b, height) = ends::places(500.0, first, last, 16.0, 8.0);
    assert_eq!((a, b, height), (Point::ORIGIN, Point::new(0.0, 28.0), 68.0));
}

#[test]
fn nothing_leaves_the_footer_in_any_language_or_width() {
    for lang in LANGUAGES {
        let mut s = Screen::usual();
        s.catalog = Catalog::load(lang);
        s.send(Msg::Toggle("cache".into()));
        for asking in [false, true] {
            if asking {
                s.send(Msg::Ask);
            }
            for width in [700.0, 1000.0, 1400.0] {
                let mut view = s.footer();
                let (_, node) = laid_out(&mut view, Size::new(width, 2000.0));
                inside(Layout::new(&node), width, &format!("{lang} at {width}, asking {asking}"));
            }
        }
    }
}

fn inside(layout: Layout<'_>, width: f32, which: &str) {
    let b = layout.bounds();
    assert!(b.x >= -0.5 && b.x + b.width <= width + 0.5, "{which}: {b:?}");
    layout.children().for_each(|child| inside(child, width, which));
}

/// `PRUNE_RENDER_DIR=... cargo test ... pictures` writes what it looks like.
#[test]
fn pictures() {
    let mut s = Screen::usual();
    s.send(Msg::Toggle("cache".into()));
    let mut shots: Vec<(String, Image)> = vec![
        ("footer".into(), draw(s.footer(), 1200, 90)),
        ("footer-narrow".into(), draw(s.footer(), 700, 160)),
        ("log".into(), draw(log::view(&s.s, s.ctx()), 370, 320)),
        ("refused".into(), draw(banners::view(&s.s, s.ctx()).unwrap(), 900, 80)),
    ];
    s.send(Msg::Toggle("cookies".into()));
    shots.push(("warning".into(), draw(warning::view(s.s.warning().unwrap(), true, s.ctx()), 420, 260)));
    s.send(Msg::WarningNo);
    s.send(Msg::Ask);
    shots.push(("asking".into(), draw(s.footer(), 1300, 100)));
    s.send(Msg::DeleteNow(true));
    shots.push(("asking-delete".into(), draw(s.footer(), 1300, 120)));
    s.send(Msg::DeleteNow(false));
    let number = s.clean();
    s.send(Msg::Cleaning(number, Job::Start { total: 3 }));
    let results = [
        RuleResult { moved_bytes: 64 * MB, quarantine_batch: Some("b".into()), ..result("cache") },
        RuleResult { skipped: vec![Held { path: "x".into(), reason: "locked".into() }], ..result("temp") },
    ];
    for one in results.clone() {
        s.send(Msg::Cleaning(number, Job::Cleaned { name: None, category: None, result: Box::new(one) }));
    }
    shots.push(("cleaning".into(), draw(s.footer(), 1200, 100)));
    shots.push(("log-cleaning".into(), draw(log::view(&s.s, s.ctx()), 520, 200)));
    let done = ExecSummary { results: results.to_vec(), ..ExecSummary::default() };
    s.send(Msg::Cleaning(number, Job::CleanDone(done)));
    shots.push(("result".into(), draw(banners::view(&s.s, s.ctx()).unwrap(), 900, 160)));
    let dir = std::env::var_os("PRUNE_RENDER_DIR").map(std::path::PathBuf::from);
    for (name, image) in &shots {
        assert!(image.rgba.chunks(4).any(|px| px != &image.rgba[..4]), "{name} is blank");
        if let Some(dir) = &dir {
            write_png(&dir.join(format!("deep-clean-{name}.png")), image).unwrap();
        }
    }
}
