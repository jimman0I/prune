//! The Deep Clean tree, laid out, drawn and clicked with made-up rules (3.x's
//! `DeepCleanTree.*.render.test` cases). Nothing is read, scanned or deleted.
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use iced::advanced::layout::{Layout, Limits, Node};
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, clipboard};
use iced::{Element, Event, Point, Rectangle, Size, mouse, window};
use prune_app::deep_clean::motion::{ARRIVAL, PASS, arrived, segment, wash_left, wash_over};
use prune_app::deep_clean::sections::pinned_by;
use prune_app::deep_clean::state::Listed;
use prune_app::deep_clean::tree::{self, Ctx, Figure, Files, HEADING, RULE, share};
use prune_app::deep_clean::{DeepClean, Env, Msg, words};
use prune_app::render::{Image, draw_view, register_fonts, write_png};
use prune_app::theme::palette;
use prune_core::clean::engine::{Event as Job, RuleScan, ScanSummary};
use prune_core::clean::rules::parse_rules;
use prune_core::clean::top_files::TopFile;
use prune_core::clean::ui_memory::Memory;
use prune_core::i18n::{Catalog, LANGUAGES};
use prune_core::settings::{Settings, SizeUnits};
use serde_json::json;

mod support;
use support::pressable;

const RULES: &str = r#"[
 {"id":"cache","category":"Brave","name":"Cache","description":"Saved copies of pages.","paths":["C:\\a\\*"],"recommended":true},
 {"id":"cookies","category":"Brave","name":"Cookies","description":"Signs you out of every site you use, and forgets what each of them remembered about you. The next visit to any of them starts as a stranger, with the language, the basket and every other choice gone, until it is made again.","paths":["C:\\b\\*"],"risky":true},
 {"id":"temp","category":"Windows","name":"Temp files","description":"Left behind by programs.","paths":["C:\\d\\*"],"recommended":true},
 {"id":"logs","category":"Windows","name":"Logs","description":"Old logs.","paths":["C:\\e\\*"]},
 {"id":"gone","category":"Windows","name":"Old tool","description":"Not here.","paths":["C:\\f\\*"]},
 {"id":"wipe","category":"Windows","name":"Free space","actions":[{"type":"wipe.freespace"}],"confirmEveryTime":true}]"#;

fn settings() -> Settings {
    let mut s = Settings::default();
    s.rest.insert("hideUnavailableRules".into(), json!(false));
    s
}

struct Screen {
    s: DeepClean,
    settings: Settings,
    catalog: Catalog,
    icons: HashMap<String, prune_app::applications::widgets::IconHandle>,
    width: f32,
    height: f32,
}

impl Screen {
    fn listed() -> Screen {
        register_fonts();
        let mut s = Screen {
            s: DeepClean::default(),
            settings: settings(),
            catalog: Catalog::load("en"),
            icons: HashMap::new(),
            width: 760.0,
            height: 560.0,
        };
        let rules = parse_rules(RULES).unwrap();
        s.s.opened();
        s.send(Msg::Listed(Arc::new(Listed { rules: Ok(rules), memory: Memory::default() })));
        s
    }
    fn scanned() -> Screen {
        let mut s = Screen::listed();
        s.send(Msg::Scanning(1, Job::Start { total: 6 }));
        let row = |id: &str, size: Option<u64>| RuleScan {
            id: id.into(),
            size_bytes: size,
            file_count: size.map(|_| 1),
            present: true,
            accessible: true,
            ..RuleScan::default()
        };
        let files = (0..3).map(|i| TopFile { path: format!(r"C:\a\file {i}.bin"), size_bytes: 1000 - i }).collect();
        for scan in [
            RuleScan { files: Some(files), file_count: Some(1234), ..row("cache", Some(268_435_456)) },
            row("cookies", Some(1_048_576)),
            row("temp", Some(0)),
            RuleScan { accessible: false, ..row("logs", Some(0)) },
            RuleScan { present: false, ..row("gone", Some(0)) },
            row("wipe", None),
        ] {
            s.send(Msg::Scanning(1, Job::Scanned(Box::new(scan))));
        }
        s.send(Msg::Scanning(1, Job::ScanDone(ScanSummary { aborted: false, total: 6, scanned: 6 })));
        s
    }
    fn send(&mut self, msg: Msg) {
        let env = Env { settings: &self.settings, catalog: self.catalog, now_ms: 0 };
        self.s.update(msg, &env);
    }
    fn ctx(&self) -> Ctx<'_> {
        Ctx {
            catalog: &self.catalog,
            palette: palette(true),
            settings: &self.settings,
            units: SizeUnits::default(),
            elevated: false,
            icons: &self.icons,
        }
    }
    fn figure(&self, id: &str) -> Figure {
        tree::figure(self.s.rows().find(|r| r.rule.id == id).unwrap(), &self.ctx())
    }
    fn draw(&self) -> Image {
        self.draw_after(&[], None)
    }
    fn draw_after(&self, events: &[Event], pointer: Option<Point>) -> Image {
        let size = Size::new(self.width as u32, self.height as u32);
        draw_view(tree::view(&self.s, self.ctx()), palette(true), true, size, 1.0, events, pointer)
    }
    /// What a press and release at `at` says.
    fn click(&self, at: Point) -> Vec<Msg> {
        self.click_after_scroll(at, 0.0)
    }
    fn click_after_scroll(&self, at: Point, scroll: f32) -> Vec<Msg> {
        let renderer = iced_tiny_skia::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let mut element: Element<'_, Msg> = tree::view(&self.s, self.ctx());
        let mut state = Tree::new(element.as_widget());
        let size = Size::new(self.width, self.height);
        let node: Node = element.as_widget_mut().layout(&mut state, &renderer, &Limits::new(Size::ZERO, size));
        let mut out = Vec::new();
        let wheel = mouse::Event::WheelScrolled { delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -scroll } };
        for event in [
            wheel,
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
        out
    }
}

/// The filter row, 32.75 px of box and 16 of padding; the buttons under it, 30 px
/// and 10 of padding; a hairline; and the border.
const LIST_TOP: f32 = 1.0 + 48.75 + 40.0 + 1.0;

/// The y of the middle of line `n` when nothing wraps: a heading, then rules.
fn rule_y(headings: usize, rules: usize) -> f32 {
    LIST_TOP + HEADING * headings as f32 + RULE * rules as f32 + RULE / 2.0
}

fn said(msgs: &[Msg]) -> String {
    format!("{msgs:?}")
}

/* ------------------------------------------------------------ what it says */

#[test]
fn a_size_not_known_is_a_dash_and_never_zero() {
    let s = Screen::listed();
    assert_eq!(s.figure("cache"), Figure::Unknown);
    assert_eq!(s.figure("cache").words(), "\u{2014}");
}

#[test]
fn not_here_empty_and_refused_are_three_answers() {
    let s = Screen::scanned();
    assert_eq!(s.figure("temp"), Figure::Size { text: "0 B".into(), empty: true });
    assert_eq!(s.figure("logs"), Figure::Refused("needs admin".into()));
    assert_eq!(s.figure("gone"), Figure::NotInstalled("not installed".into()));
    assert!(matches!(s.figure("cache"), Figure::Size { empty: false, .. }));
    assert_eq!(s.figure("wipe"), Figure::Unknown);
    // As administrator it is Windows itself that refuses, so "needs admin" would be false.
    let row = s.s.rows().find(|r| r.rule.id == "logs").unwrap();
    assert_eq!(tree::figure(row, &Ctx { elevated: true, ..s.ctx() }), Figure::Refused("protected".into()));
}

#[test]
fn a_search_cut_short_is_a_floor_and_a_cleaned_row_asks_for_a_scan() {
    let s = Screen::scanned();
    let mut row = s.s.rows().find(|r| r.rule.id == "cache").unwrap().clone();
    row.measured.as_mut().unwrap().incomplete = Some("time".into());
    assert!(tree::figure(&row, &s.ctx()).words().contains("at least"));
    let m = row.measured.as_mut().unwrap();
    m.rescan_needed = true;
    m.size_bytes = None;
    assert!(matches!(tree::figure(&row, &s.ctx()), Figure::Rescan(_)));
}

#[test]
fn badges_mark_what_loses_data_and_what_is_slow_before_any_scan() {
    let s = Screen::listed();
    let tags = |id: &str| tree::tags(s.s.rows().find(|r| r.rule.id == id).unwrap(), &s.ctx());
    assert_eq!(tags("cookies"), ["Loses data"]);
    assert_eq!(tags("wipe"), ["Takes a long time"]);
    assert!(tags("cache").is_empty());
}

#[test]
fn files_are_offered_only_where_there_are_some() {
    let s = Screen::scanned();
    let row = |id: &str| s.s.rows().find(|r| r.rule.id == id).unwrap().clone();
    assert_eq!(tree::files_of(&row("cache")), Files::Listed);
    assert_eq!(tree::files_of(&row("cookies")), Files::None);
    let mut kept = row("cache");
    kept.files = None;
    assert_eq!(tree::files_of(&kept), Files::None);
    kept.from_cache = true;
    kept.measured.as_mut().unwrap().files_listed = true;
    assert_eq!(tree::files_of(&kept), Files::AfterRescan);
    kept.measured.as_mut().unwrap().size_bytes = Some(0);
    assert_eq!(tree::files_of(&kept), Files::None);
}

#[test]
fn the_header_counts_every_tick_and_adds_up_only_what_was_measured() {
    let mut s = Screen::listed();
    s.send(Msg::ClearSelection);
    assert_eq!(tree::summary(&s.s, &s.ctx()), "0 of 6 selected");
    s.send(Msg::Toggle("cache".into()));
    assert_eq!(tree::summary(&s.s, &s.ctx()), "1 of 6 selected");
    let mut s = Screen::scanned();
    s.send(Msg::ClearSelection);
    s.send(Msg::Toggle("cache".into()));
    // Hidden by a filter, still ticked, still counted.
    s.send(Msg::Filter("logs".into()));
    assert!(tree::summary(&s.s, &s.ctx()).starts_with("1 of 6 selected \u{b7} 2"));
}

/* -------------------------------------------------------------- the layout */

#[test]
fn a_line_gives_up_the_description_then_the_shared_line_never_the_name() {
    let wide = share(740.0, 60.0, 0.0, 50.0, false);
    assert_eq!((wide.name, wide.stacked), (60.0, false));
    assert!(wide.description.unwrap() > 400.0);
    let narrow = share(248.0, 60.0, 0.0, 50.0, false);
    assert_eq!((narrow.description, narrow.stacked), (None, false));
    let tight = share(248.0, 60.0, 0.0, 180.0, false);
    assert!(tight.stacked && tight.name >= 60.0, "{tight:?}");
}

#[test]
fn a_heading_stays_in_sight_until_its_own_section_ends() {
    assert_eq!(pinned_by(100.0, 30.0, 400.0, 0.0), 0.0, "not reached yet");
    assert_eq!(pinned_by(100.0, 30.0, 400.0, 100.0), 0.0);
    assert_eq!(pinned_by(100.0, 30.0, 400.0, 250.0), 150.0);
    assert_eq!(pinned_by(100.0, 30.0, 400.0, 390.0), 270.0, "pushed out by the next one");
    assert_eq!(pinned_by(100.0, 30.0, 130.0, 500.0), 0.0, "a folded section");
}

/* --------------------------------------------------------------- the mouse */

#[test]
fn what_to_tick_is_chosen_with_buttons_above_the_list() {
    let mut s = Screen::scanned();
    let size = Size::new(s.width, s.height);
    s.send(Msg::ClearSelection);
    let none = pressable(tree::view(&s.s, s.ctx()), size);
    assert!(none.contains("SelectRecommended") && none.contains("SelectEverything"), "{none}");
    assert!(!none.contains("ClearSelection"), "nothing is ticked: {none}");
    s.send(Msg::SelectRecommended);
    assert!(pressable(tree::view(&s.s, s.ctx()), size).contains("ClearSelection"));
    // The first one is the one to take, and its whole height answers.
    for y in [LIST_TOP - 1.0 - 10.0 - 28.0, LIST_TOP - 1.0 - 10.0 - 2.0] {
        assert_eq!(said(&s.click(Point::new(40.0, y))), "[SelectRecommended]", "{y}");
    }
}

/// In fourteen languages the word for Clear was the word on the Clean button.
#[test]
fn unticking_everything_is_never_called_what_clean_is() {
    let mut s = Screen::scanned();
    for lang in LANGUAGES {
        s.catalog = Catalog::load(lang);
        let words = tree::choices(&s.s, &s.ctx()).map(|(word, _)| word);
        let clean = s.catalog.t("deepClean.clean", &[]);
        assert!(!words.contains(&clean), "{}: {words:?}", lang);
        assert!(words[0] != words[1] && words[1] != words[2], "{}: {words:?}", lang);
    }
}

#[test]
fn anywhere_on_a_line_ticks_it_once_and_so_does_its_box() {
    let s = Screen::listed();
    let y = rule_y(1, 0);
    for x in [60.0, 300.0, s.width - 1.0 - 10.0 - 12.0 - 7.0] {
        let msgs = s.click(Point::new(x, y));
        assert_eq!(said(&msgs), r#"[Toggle("cache")]"#, "x {x}");
    }
}

#[test]
fn a_heading_folds_by_its_name_and_ticks_by_its_box() {
    let s = Screen::listed();
    let y = LIST_TOP + HEADING / 2.0;
    assert_eq!(said(&s.click(Point::new(80.0, y))), r#"[Fold("Brave")]"#);
    assert_eq!(said(&s.click(Point::new(s.width - 1.0 - 10.0 - 12.0 - 8.0, y))), r#"[ToggleCategory("Brave")]"#);
}

#[test]
fn a_folded_section_gives_its_room_back() {
    let mut s = Screen::listed();
    s.send(Msg::Fold("Brave".into()));
    let msgs = s.click(Point::new(80.0, LIST_TOP + HEADING * 1.5));
    assert_eq!(said(&msgs), r#"[Fold("Windows")]"#);
}

#[test]
fn a_pinned_heading_takes_the_click_and_the_line_under_it_does_not() {
    let mut s = Screen::listed();
    s.height = 160.0;
    // Scrolled by one line: "Cache" is now wholly under its heading.
    let at = Point::new(80.0, LIST_TOP + HEADING / 2.0);
    assert_eq!(said(&s.click_after_scroll(at, RULE)), r#"[Fold("Brave")]"#);
    // Just below it is the second rule.
    let at = Point::new(80.0, LIST_TOP + HEADING + RULE / 2.0);
    assert_eq!(said(&s.click_after_scroll(at, RULE)), r#"[Toggle("cookies")]"#);
}

#[test]
fn opening_a_file_list_does_not_tick_the_rule() {
    let s = Screen::scanned();
    let size = match s.figure("cache") {
        Figure::Size { text, .. } => prune_app::measure::width(&text, 11.0, true).ceil(),
        other => panic!("{other:?}"),
    };
    // Left of the size, itself left of the box.
    let x = s.width - 1.0 - 10.0 - 7.0 - 24.0 - 5.0 - size - 10.0 - 12.0;
    assert_eq!(said(&s.click(Point::new(x, rule_y(1, 0)))), r#"[Files("cache")]"#);
}

#[test]
fn while_a_clean_runs_only_its_rules_are_shown_and_none_can_be_changed() {
    let mut s = Screen::scanned();
    s.send(Msg::ClearSelection);
    s.send(Msg::Toggle("cache".into()));
    s.send(Msg::Ask);
    s.send(Msg::Clean);
    assert!(s.s.cleaning);
    // No filter row; one heading and one rule.
    for y in [10.0, 16.0 + HEADING, 100.0] {
        for x in [60.0, s.width - 30.0] {
            let msgs = s.click(Point::new(x, y));
            // The heading's fold is ignored by the state while a clean runs.
            assert!(msgs.iter().all(|m| matches!(m, Msg::Fold(_))), "{msgs:?}");
        }
    }
}

/* -------------------------------------------------------------- the motion */

#[test]
fn an_arrival_is_over_in_200_ms() {
    assert_eq!(arrived(Duration::ZERO), 0.0);
    assert!(arrived(ARRIVAL / 2) > 0.9, "fast to start, long to settle");
    assert!((arrived(ARRIVAL) - 1.0).abs() < 1e-3);
    assert!((arrived(ARRIVAL * 9) - 1.0).abs() < 1e-3);
}

#[test]
fn the_wash_crosses_the_row_and_never_leaves_it() {
    assert!((wash_left(Duration::ZERO) + 0.27).abs() < 1e-3);
    assert!((wash_left(PASS.mul_f32(0.9999)) - 0.72).abs() < 1e-2);
    for ms in (0..1500).step_by(50) {
        let (from, to, a, b) = wash_over(wash_left(Duration::from_millis(ms))).expect("always partly over the row");
        assert!((0.0..=1.0).contains(&from) && (0.0..=1.0).contains(&to) && from < to);
        assert!((0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&b));
    }
}

#[test]
fn the_sliding_bar_enters_at_the_left_and_leaves_at_the_right() {
    assert_eq!(segment(Duration::ZERO), (0.0, 0.0));
    let (from, to) = segment(PASS.mul_f32(0.5));
    assert!((to - from - 0.35).abs() < 1e-3, "in full view half way through");
    let (from, to) = segment(PASS.mul_f32(0.9999));
    assert!(from > 0.98 && to == 1.0);
    let mut last = 0.0;
    for ms in (0..1500).step_by(50) {
        let (from, to) = segment(Duration::from_millis(ms));
        assert!((0.0..=1.0).contains(&from) && (0.0..=1.0).contains(&to) && from <= to && to >= last);
        last = to;
    }
}

/* ------------------------------------------------------------- the picture */

/// Rows of pixels in `x0..x1` that are not `like`'s colour.
fn columns_with_ink(img: &Image, x0: u32, x1: u32, y0: u32, y1: u32) -> bool {
    let at = |x: u32, y: u32| {
        let i = ((y * img.width + x) * 4) as usize;
        [i32::from(img.rgba[i]), i32::from(img.rgba[i + 1]), i32::from(img.rgba[i + 2])]
    };
    (y0..y1).any(|y| {
        let own = at(x0, y);
        (x0..x1).any(|x| (0..3).map(|k| (at(x, y)[k] - own[k]).abs()).sum::<i32>() > 60)
    })
}

/// Writes the pictures to look at when `PRUNE_TREE_SHOTS` names a folder.
fn keep(name: &str, img: &Image) {
    if let Some(dir) = std::env::var_os("PRUNE_TREE_SHOTS") {
        write_png(&std::path::Path::new(&dir).join(format!("{name}.png")), img).unwrap();
    }
}

#[test]
fn it_draws_in_every_script_and_nothing_reaches_the_edge() {
    for lang in ["en", "el", "ar", "ja", "th", "de"] {
        for width in [760.0, 262.0] {
            let mut s = Screen::scanned();
            s.catalog = Catalog::load(lang);
            s.width = width;
            s.send(Msg::Files("cache".into()));
            let img = s.draw();
            keep(&format!("{lang}-{width}"), &img);
            // Between the boxes and the panel's edge is only padding (and the scrollbar's strip).
            let edge = width as u32;
            assert!(
                !columns_with_ink(&img, edge - 9, edge - 2, 60, 200),
                "{lang} {width}: something is cut at the edge"
            );
        }
    }
}

#[test]
fn every_description_keeps_to_two_lines() {
    register_fonts();
    let s = Screen::scanned();
    let row = s.s.rows().find(|r| r.rule.id == "cookies").unwrap();
    let words = words::rule_description(&s.catalog, &row.rule);
    let cut = prune_app::measure::clamp(&words, 300.0, 11.0, 1.375, 2);
    assert!(cut.ends_with('\u{2026}') && cut.len() < words.len(), "{cut}");
    assert_eq!(prune_app::measure::clamp("Short.", 300.0, 11.0, 1.375, 2), "Short.");
}

fn differing(a: &Image, b: &Image, (x0, x1): (u32, u32), (y0, y1): (u32, u32)) -> usize {
    let at = |img: &Image, x: u32, y: u32| {
        let i = ((y * img.width + x) * 4) as usize;
        [img.rgba[i], img.rgba[i + 1], img.rgba[i + 2]]
    };
    (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).filter(|&(x, y)| at(a, x, y) != at(b, x, y)).count()
}

#[test]
fn a_pinned_heading_covers_the_words_that_pass_under_it() {
    let mut s = Screen::scanned();
    s.height = 200.0;
    let wheel = |y: f32| Event::Mouse(mouse::Event::WheelScrolled { delta: mouse::ScrollDelta::Pixels { x: 0.0, y } });
    let over = Some(Point::new(300.0, 140.0));
    let (still, moved) = (s.draw_after(&[], over), s.draw_after(&[wheel(-15.0)], over));
    keep("still", &still);
    keep("pinned", &moved);
    // The heading itself is drawn as it was, over the half of "Cache" below it...
    let heading = (LIST_TOP as u32 + 1, (LIST_TOP + HEADING) as u32 - 1);
    assert_eq!(differing(&still, &moved, (2, 740), heading), 0);
    // ...and the rows under it did move.
    assert!(differing(&still, &moved, (2, 740), (heading.1 + 2, 190)) > 200);
}

#[test]
fn the_row_being_read_has_the_wash_on_it_and_no_other_does() {
    let mut s = Screen::listed();
    s.send(Msg::Scanning(1, Job::Start { total: 6 }));
    let scan =
        RuleScan { id: "cookies".into(), size_bytes: Some(5), present: true, accessible: true, ..RuleScan::default() };
    s.send(Msg::Scanning(1, Job::Scanned(Box::new(scan))));
    let frames = |ms: u64| {
        let t = Instant::now();
        [t, t + Duration::from_millis(ms)].map(|at| Event::Window(window::Event::RedrawRequested(at)))
    };
    let (one, other) = (s.draw_after(&frames(500), None), s.draw_after(&frames(900), None));
    keep("wash", &one);
    if prune_app::motion::reduced_motion() {
        return; // animation effects are off here: the row keeps its tint and stands still
    }
    let line = |n: usize| ((rule_y(1, n) - 8.0) as u32, (rule_y(1, n) + 8.0) as u32);
    assert!(differing(&one, &other, (2, 740), line(1)) > 500, "it moves");
    // It fades out at both ends: along the row's top edge, clear of its words,
    // no pixel steps away from the one beside it.
    let y = (rule_y(1, 0) + RULE / 2.0) as u32 + 1;
    let green = |x: u32| i32::from(one.rgba[((y * one.width + x) * 4 + 1) as usize]);
    let steepest = (3..740).map(|x| (green(x + 1) - green(x)).abs()).max().unwrap();
    assert!(steepest <= 3, "a hard edge of {steepest} levels");
    assert_eq!(differing(&one, &other, (2, 740), line(0)), 0);
}

#[test]
fn a_file_count_is_grouped() {
    let mut s = Screen::scanned();
    let words = |s: &Screen| tree::files_heading(s.s.rows().next().unwrap(), &s.ctx());
    assert_eq!(words(&s), "Largest files first: showing 3 of 1,234");
    s.catalog = Catalog::load("de");
    assert!(words(&s).contains('3'));
}
