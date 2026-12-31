//! The Deep Clean screen as the app runs it: opened from the rail, driven by the
//! app's own messages, read and pressed by a screen reader, and drawn in every
//! state. Every task the app hands back is dropped, so nothing is scanned,
//! cleaned or saved here.
use std::sync::Arc;
use std::time::{Duration, Instant};

use accesskit::{Action, Live, Node, NodeId, Role, Toggled};
use iced::{Size, keyboard};
use prune_app::access::{Command, Item, RESIDENT_SUBSCRIPTIONS as RESIDENT, lay, tree};
use prune_app::app::{App, KeyInput, Message, Startup};
use prune_app::deep_clean::fixture::{SHOTS, Shot};
use prune_app::deep_clean::page::tree_width;
use prune_app::deep_clean::state::{Listed, Mode};
use prune_app::deep_clean::{self, Msg};
use prune_app::modal::{Modal, ModalMsg};
use prune_app::render::{Options, deep_clean_app, draw_view, narrow_client_px};
use prune_app::screen::Screen;
use prune_core::clean::engine::{Event, RuleScan, ScanSummary};
use prune_core::clean::rules::load_builtin;
use prune_core::clean::ui_memory::Memory;
use prune_core::settings::{Settings, ThemeChoice};
use serde_json::{Value, json};

mod support;
#[path = "support/tree.rs"]
mod trees;
use support::pressable_every;
use trees::{assert_valid, by_id};

fn at(shot: Shot) -> App {
    deep_clean_app(shot, &Options::default())
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::DeepClean(msg));
}

/// A rule that was found and measured.
fn scan(id: &str) -> RuleScan {
    RuleScan { id: id.to_owned(), size_bytes: Some(5), present: true, accessible: true, ..RuleScan::default() }
}

fn key(app: &mut App, name: &str) {
    let _ = app.update(Message::Key(KeyInput::named(name)));
}

/// Every node of the tree as it stands, checked.
fn nodes(app: &App) -> Vec<(NodeId, Node)> {
    let update = tree(&app.access_snapshot());
    assert_valid(&update);
    update.nodes
}

fn words(node: &Node) -> String {
    let own = if node.role() == Role::Label { node.value() } else { node.label() };
    own.unwrap_or_default().to_owned()
}

fn find(app: &App, role: Role, name: &str) -> (NodeId, Node) {
    let all = nodes(app);
    let found = all.iter().find(|(_, n)| n.role() == role && words(n) == name);
    found.unwrap_or_else(|| panic!("no {role:?} \"{name}\"")).clone()
}

fn has(app: &App, role: Role, name: &str) -> bool {
    nodes(app).iter().any(|(_, n)| n.role() == role && words(n) == name)
}

fn press(app: &mut App, role: Role, name: &str) {
    let (id, node) = find(app, role, name);
    assert!(node.supports_action(Action::Click), "\"{name}\" cannot be pressed");
    let _ = app.update(Message::Access(Command::Press(id)));
}

/// What is read out by itself, joined.
fn said(app: &App) -> String {
    let all = nodes(app);
    let live = all.iter().filter(|(_, n)| n.live() == Some(Live::Polite));
    live.map(|(_, n)| words(n)).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" | ")
}

// ------------------------------------------------------------------ opening it

#[test]
fn the_rail_and_its_shortcut_open_it() {
    let mut app = App::new(Startup::default());
    let task = app.update(Message::Navigate(Screen::DeepClean));
    assert_eq!(app.screen(), Screen::DeepClean);
    assert_ne!(task.units(), 0, "its first visit reads the rules");
    let mut app = App::new(Startup::default());
    let _ = app.update(Message::Key(KeyInput::ctrl("7", "Digit7")));
    assert_eq!(app.screen(), Screen::DeepClean);
}

#[test]
fn leaving_and_coming_back_starts_nothing_and_loses_nothing() {
    let mut app = at(Shot::Scanned);
    let ticked = app.deep_clean().selected.clone();
    let _ = app.update(Message::Navigate(Screen::Startup));
    let _ = app.update(Message::Navigate(Screen::DeepClean));
    assert!(app.deep_clean().has_scanned && !app.deep_clean().scanning);
    assert_eq!(app.deep_clean().selected, ticked);
}

#[test]
fn a_scan_goes_on_while_another_screen_is_open() {
    let mut app = at(Shot::Scanning);
    let _ = app.update(Message::Navigate(Screen::Startup));
    assert!(app.deep_clean().scanning);
    let ids: Vec<String> = app.deep_clean().rows().map(|r| r.rule.id.clone()).collect();
    for id in ids.iter().skip(34) {
        send(&mut app, Msg::Scanning(1, Event::Scanned(Box::new(scan(id)))));
    }
    let done = ScanSummary { aborted: false, total: ids.len(), scanned: ids.len() };
    send(&mut app, Msg::Scanning(1, Event::ScanDone(done)));
    assert!(app.deep_clean().has_scanned);
}

#[test]
fn at_rest_nothing_runs() {
    for shot in SHOTS {
        let app = at(shot);
        let units = app.subscription().units();
        // The spinners and dots move by themselves, inside their widgets.
        assert_eq!(units, RESIDENT, "{}", shot.name());
    }
}

// -------------------------------------------------------------- a whole clean

#[test]
fn a_clean_from_the_first_look_to_the_result() {
    let mut app = App::new(Startup::default());
    let _ = app.update(Message::Navigate(Screen::DeepClean));
    let rules = load_builtin().expect("the rules");
    send(&mut app, Msg::Listed(Arc::new(Listed { rules: Ok(rules), memory: Memory::default() })));
    assert!(app.deep_clean().scanning, "nothing is remembered, so it measures");
    drop(app);

    let mut app = at(Shot::Confirm);
    assert!(app.deep_clean().confirming);
    send(&mut app, Msg::Clean);
    assert!(app.deep_clean().cleaning);
    let app = at(Shot::CleanedToQuarantine);
    let s = app.deep_clean();
    assert!(!s.cleaning && !s.confirming && s.result.is_some());
    assert!(s.selected.is_empty(), "what was cleaned is not ticked again");
    assert_eq!(app.toasts().list().len(), 2, "what was moved, and what was locked");
}

#[test]
fn the_tree_narrows_while_a_clean_runs() {
    assert_eq!(tree_width(1096.0, 0.0), 716.0);
    assert_eq!(tree_width(1096.0, 1.0), 260.0);
    let settings = Settings::default();
    let mut app = App::new(Startup { settings, ..Startup::default() });
    let _ = app.update(Message::Navigate(Screen::DeepClean));
    let start = Instant::now();
    let _ = app.update(Message::Tick(start));
    let _ = app.update(Message::Tick(start + Duration::from_secs(5)));
    assert_eq!(app.subscription().units(), RESIDENT);
    prune_app::deep_clean::fixture::show(&mut app, Shot::Confirm);
    assert_eq!(app.subscription().units(), RESIDENT);
    send(&mut app, Msg::Clean);
    assert!(app.subscription().units() > RESIDENT, "it moves");
    let start = Instant::now();
    let _ = app.update(Message::Tick(start));
    let _ = app.update(Message::Tick(start + Duration::from_millis(500)));
    assert_eq!(app.subscription().units(), RESIDENT, "and is there");
}

// ---------------------------------------------------------------- the keyboard

#[test]
fn escape_clears_the_filter_and_then_lets_go_of_it() {
    let mut app = at(Shot::Filtered);
    assert!(app.typing());
    key(&mut app, "Escape");
    assert_eq!(app.deep_clean().query, "");
    assert!(app.typing(), "still in the field");
    key(&mut app, "Escape");
    assert!(!app.typing());
}

#[test]
fn keys_typed_in_the_filter_are_not_shortcuts() {
    let mut app = at(Shot::Filtered);
    let _ = app.update(Message::Key(KeyInput::named("?")));
    assert_eq!(app.screen(), Screen::DeepClean);
    let _ = app.update(Message::Navigate(Screen::Startup));
    assert!(!app.typing(), "the field is gone");
}

#[test]
fn the_question_has_the_keyboard() {
    let mut app = at(Shot::Warning);
    let asked = app.deep_clean().warning().expect("a question").rule.id.clone();
    let _ = app.update(Message::Key(KeyInput::ctrl("1", "Digit1")));
    assert_eq!(app.screen(), Screen::DeepClean, "nothing behind it answers");
    key(&mut app, "Escape");
    assert!(app.deep_clean().warning().is_none());
    assert!(!app.deep_clean().selected.contains(&asked), "Escape is no");
}

// ------------------------------------------------------------ the screen reader

#[test]
fn every_state_reads_as_a_valid_tree() {
    for shot in SHOTS {
        let app = at(shot);
        let all = nodes(&app);
        let dialog = all.iter().any(|(_, n)| n.role() == Role::Dialog);
        assert_eq!(dialog, shot == Shot::Warning, "{}", shot.name());
        if !dialog {
            // Simple mode calls the screen what it does.
            let short = matches!(shot, Shot::Short | Shot::ShortConfirm);
            let heading = if short { "Free up space" } else { "Deep Clean" };
            assert!(has(&app, Role::Heading, heading), "{}", shot.name());
        }
        for (id, node) in &all {
            let control = matches!(node.role(), Role::Button | Role::CheckBox | Role::RadioButton);
            assert!(!control || !words(node).is_empty(), "{}: a nameless control {id:?}", shot.name());
            assert!(!control || node.is_disabled() != node.supports_action(Action::Click), "{}", words(node));
        }
    }
}

#[test]
fn a_rule_is_read_with_its_size_and_what_it_is() {
    let app = at(Shot::Scanned);
    let (_, brave) = find(&app, Role::Group, "Brave");
    let update = tree(&app.access_snapshot());
    let all = by_id(&update);
    let inside: Vec<_> = brave.children().iter().map(|id| all[id]).collect();
    assert_eq!(inside[0].role(), Role::Button, "the heading that folds it");
    assert_eq!(inside[0].is_expanded(), Some(true));
    assert_eq!(inside[1].toggled(), Some(Toggled::Mixed), "some of it is ticked");
    assert_eq!(words(inside[2]), "Cache");
    assert_eq!(inside[2].toggled(), Some(Toggled::True));
    let about = inside[2].description().expect("more about it");
    assert!(about.starts_with("Recommended. 1.8 GB") && about.contains("Rebuilt as you browse"), "{about}");
    let history = inside.iter().find(|n| words(n) == "Browsing history").expect("history");
    assert!(history.description().is_some_and(|d| d.contains("Loses data")));
}

#[test]
fn a_folded_category_is_read_as_folded_and_without_its_rules() {
    let mut app = at(Shot::Scanned);
    let before = nodes(&app).len();
    press(&mut app, Role::Button, "Brave");
    let (_, heading) = find(&app, Role::Button, "Brave");
    assert_eq!(heading.is_expanded(), Some(false));
    assert!(nodes(&app).len() < before);
    press(&mut app, Role::Button, "Brave");
    assert_eq!(nodes(&app).len(), before);
}

#[test]
fn the_filter_leaves_only_what_matches() {
    let app = at(Shot::Filtered);
    let (_, field) = find(&app, Role::SearchInput, "Filter cleaners\u{2026}");
    assert_eq!(field.value(), Some("cache"));
    let rules = |app: &App| nodes(app).iter().filter(|(_, n)| n.role() == Role::CheckBox).count();
    assert!(rules(&app) < rules(&at(Shot::Scanned)));
}

#[test]
fn a_reader_can_write_in_the_filter() {
    let mut app = at(Shot::Scanned);
    let (id, field) = find(&app, Role::SearchInput, "Filter cleaners\u{2026}");
    assert!(field.supports_action(Action::SetValue));
    let _ = app.update(Message::Access(Command::Press(id)));
    assert_eq!(app.deep_clean().query, "", "a press on it writes nothing");
    let _ = app.update(Message::Access(Command::Write(id, "steam".into())));
    assert_eq!(app.deep_clean().query, "steam");
    let (button, _) = find(&app, Role::Button, "Clean");
    let _ = app.update(Message::Access(Command::Write(button, "x".into())));
    assert!(!app.deep_clean().confirming, "a button cannot be written in");
}

#[test]
fn a_reader_can_do_a_whole_clean() {
    let mut app = at(Shot::Scanned);
    let first = app.deep_clean().selected.clone();
    press(&mut app, Role::Button, "Clear selection");
    assert!(app.deep_clean().selected.is_empty());
    assert!(find(&app, Role::Button, "Clean").1.is_disabled());
    press(&mut app, Role::Button, "Select everything");
    assert!(app.deep_clean().selected.len() >= first.len());
    press(&mut app, Role::Button, "Clean");
    assert!(app.deep_clean().confirming);
    let (_, keep) = find(&app, Role::RadioButton, "Quarantine");
    assert_eq!(keep.toggled(), Some(Toggled::True));
    press(&mut app, Role::RadioButton, "Delete now");
    assert_eq!(app.deep_clean().mode(app.settings()), Mode::Delete);
    press(&mut app, Role::RadioButton, "Quarantine");
    press(&mut app, Role::Button, "Move to Quarantine");
    assert!(app.deep_clean().cleaning);
    assert!(find(&app, Role::Button, "Junk files").1.is_disabled());
    press(&mut app, Role::Button, "Stop");
    assert!(app.deep_clean().stopping);
}

#[test]
fn what_happens_is_said_once_and_not_rule_by_rule() {
    let mut app = at(Shot::Scanning);
    let running = said(&app);
    assert!(running.contains("133"), "{running}");
    let row = app.deep_clean().rows().nth(40).expect("a rule").rule.id.clone();
    send(&mut app, Msg::Scanning(1, Event::Scanned(Box::new(scan(&row)))));
    assert_eq!(said(&app), running, "one more rule is not news");
    assert_ne!(said(&at(Shot::Scanned)), running);

    let done = said(&at(Shot::CleanedToQuarantine));
    assert!(done.contains("Moved 4.4 GB to Quarantine."), "{done}");
    let ask = said(&at(Shot::Confirm));
    assert!(ask.contains("Move 50 items (4.4 GB) to Quarantine?"), "{ask}");
}

#[test]
fn the_live_words_keep_their_places() {
    // A reader hears a change in a node it knows. (A toast is news by itself:
    // it is read as it comes, and is no part of the page.)
    let live = |shot| {
        let mut app = at(shot);
        for id in app.toasts().list().iter().map(|t| t.id.clone()).collect::<Vec<_>>() {
            let _ = app.update(Message::Toast(prune_app::toast::Msg::Dismiss(id)));
        }
        let all = nodes(&app);
        let mut ids: Vec<NodeId> =
            all.iter().filter(|(_, n)| n.live() == Some(Live::Polite)).map(|(id, _)| *id).collect();
        ids.sort_by_key(|id| id.0);
        ids
    };
    let first = live(Shot::Rules);
    for shot in [Shot::Scanning, Shot::Scanned, Shot::Confirm, Shot::Cleaning, Shot::CleanedDeleted] {
        assert_eq!(live(shot), first, "{}", shot.name());
    }
}

#[test]
fn an_open_question_is_all_there_is_to_read() {
    let mut app = at(Shot::Warning);
    let row = app.deep_clean().warning().expect("a question").rule.id.clone();
    let all = nodes(&app);
    assert!(all.iter().all(|(_, n)| n.role() != Role::Navigation && n.role() != Role::Heading));
    let (id, dialog) = find(&app, Role::Dialog, "Enable Brave \u{2014} Browsing history");
    assert!(dialog.is_modal());
    assert_eq!(tree(&app.access_snapshot()).focus, id);
    let _ = app.update(Message::Access(Command::Nav(0)));
    assert_eq!(app.screen(), Screen::DeepClean, "the rail is behind it");
    press(&mut app, Role::CheckBox, "Remember my choice for Brave \u{2014} Browsing history");
    press(&mut app, Role::Button, "Enable anyway");
    assert!(app.deep_clean().selected.contains(&row));
    let known = &app.settings().rest["acknowledgedCleanWarnings"];
    assert_eq!(known, &json!([row]), "and it is remembered");
}

#[test]
fn a_press_that_comes_late_does_nothing() {
    let mut app = at(Shot::Confirm);
    let (id, _) = find(&app, Role::Button, "Move to Quarantine");
    send(&mut app, Msg::CancelAsk);
    let _ = app.update(Message::Access(Command::Press(id)));
    assert!(!app.deep_clean().cleaning);
}

#[test]
fn the_tools_open_as_dialogs_that_can_be_read_and_closed() {
    let mut app = at(Shot::Scanned);
    press(&mut app, Role::Button, "Shred files\u{2026}");
    assert!(matches!(app.modal(), Some(Modal::Shred(_))));
    let dialogs = |app: &App| nodes(app).iter().filter(|(_, n)| n.role() == Role::Dialog).count();
    assert_eq!(dialogs(&app), 1);
    press(&mut app, Role::Button, "Cancel");
    assert!(app.modal().is_none());
    press(&mut app, Role::Button, "Junk files");
    assert!(matches!(app.modal(), Some(Modal::Junk(_))));
    assert_eq!(dialogs(&app), 1);
    assert!(has(&app, Role::Button, "Scan"));
    let _ = app.update(Message::Modal(ModalMsg::Junk(deep_clean::junk_dialog::Msg::Close)));
    assert_eq!(dialogs(&app), 0);
}

#[test]
fn ids_belong_to_things_and_not_to_places() {
    let one = lay(vec![Item::button("A", Some(1)), Item::button("B", Some(2))], "x");
    let two = lay(vec![Item::text("new"), Item::button("B", Some(2))], "x");
    assert_eq!(one.top[1], two.top[1]);
    let twice = lay(vec![Item::button("A", Some(1)), Item::button("A", Some(2))], "x");
    assert_ne!(twice.top[0], twice.top[1]);
    assert_eq!(twice.presses[&twice.top[1]], 2);
    let elsewhere = lay(vec![Item::button("A", Some(1))], "y");
    assert_ne!(one.top[0], elsewhere.top[0]);
}

// ------------------------------------------------------------------ the schedule

#[test]
fn a_run_of_the_schedule_is_noted_and_kept() {
    let mut app = App::new(Startup::default());
    let _ = app.set_automation(json!({ "enabled": true, "lastRunAt": 5 }));
    let _ = app.update(Message::ScheduleRan(json!({ "at": 9, "freedBytes": 1 })));
    let saved = &app.settings().rest["automation"];
    assert_eq!((&saved["lastRunAt"], &saved["lastResult"]["freedBytes"]), (&json!(9), &json!(1)));
    let _ = app.update(Message::ScheduleRan(json!({ "at": 7 })));
    assert_eq!(app.settings().rest["automation"]["lastRunAt"], json!(9), "an older one changes nothing");
}

/// A schedule that is on, as Settings saves one.
fn on() -> Value {
    json!({ "enabled": true, "frequency": "daily", "hour": 3, "minute": 0 })
}

#[test]
fn it_is_checked_for_only_while_there_is_one() {
    let mut app = App::new(Startup::default());
    assert!(prune_app::schedule::is_on(Some(&on())), "the shape Settings saves");
    assert!(!app.checks_schedule());
    let _ = app.set_automation(on());
    assert!(app.checks_schedule());
    let _ = app.set_automation(json!({ "enabled": false }));
    assert!(!app.checks_schedule());
}

#[test]
fn a_window_that_saves_nothing_runs_no_schedule() {
    let mut settings = Settings::default();
    settings.set_rest("automation", on());
    let mut app = App::new(Startup { settings: settings.clone(), ..Startup::default() });
    let _ = app.update(Message::FirstFramePresented);
    assert!(!app.checks_schedule());
    // The path is never written: the task that would is dropped.
    let settings_path = Some(std::env::temp_dir().join("prune-never-written.json"));
    let mut app = App::new(Startup { settings, settings_path, ..Startup::default() });
    let _ = app.update(Message::FirstFramePresented);
    assert!(app.checks_schedule());
}

// ------------------------------------------------------------------- the picture

const LANGS: [&str; 6] = ["en", "el", "ar", "ja", "th", "de"];

#[test]
fn nothing_is_drawn_past_the_page_in_the_narrowest_window() {
    let size = narrow_client_px(1.0);
    for lang in LANGS {
        for shot in [Shot::Rules, Shot::NeedsAdmin, Shot::ConfirmDelete, Shot::Cleaning] {
            let o = Options { lang: lang.into(), theme: ThemeChoice::Dark, ..Options::default() };
            let app = deep_clean_app(shot, &o);
            let img = draw_view(app.view(), app.palette(), true, size, 1.0, &[], None);
            let pixel = |x: u32, y: u32| {
                let i = ((y * size.width + x) * 4) as usize;
                img.rgba[i..i + 3].iter().map(|c| i32::from(*c)).sum::<i32>()
            };
            // Between the page's edge and the scroll bar; under the title bar.
            for y in 60..size.height {
                for x in size.width - 44..size.width - 14 {
                    let jump = (pixel(x, y) - pixel(x + 1, y)).abs();
                    assert!(jump < 60, "{lang} {}: something at {x},{y}", shot.name());
                }
            }
        }
    }
}

#[test]
fn what_each_state_needs_can_be_pressed_in_the_narrowest_window() {
    let size = narrow_client_px(1.0);
    let size = Size::new(size.width as f32, size.height as f32);
    let needs = [
        (Shot::Rules, vec!["Preview"]),
        (Shot::Scanning, vec!["StopScan"]),
        (Shot::Scanned, vec!["Preview", "Ask", "OpenJunk", "OpenShred"]),
        (Shot::Confirm, vec!["CancelAsk", "DeleteNow(true)", "DeepClean(Clean)"]),
        (Shot::Cleaning, vec!["StopClean"]),
        (Shot::Warning, vec!["WarningNo", "WarningYes(false)", "WarningRemember(true)"]),
    ];
    for lang in ["en", "el", "th"] {
        for (shot, wanted) in &needs {
            let app = deep_clean_app(*shot, &Options { lang: lang.into(), ..Options::default() });
            let said = pressable_every(app.view(), size, 14);
            for one in wanted {
                assert!(said.contains(one), "{lang} {}: no {one} in {said}", shot.name());
            }
        }
    }
}

#[test]
fn a_key_is_what_the_keyboard_sends() {
    // The names used above are the ones a real event becomes.
    let event = keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(keyboard::key::Named::Escape),
        modified_key: keyboard::Key::Named(keyboard::key::Named::Escape),
        physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Escape),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
        text: None,
        repeat: false,
    };
    assert_eq!(KeyInput::from_event(&event).map(|k| k.key), Some("Escape".to_owned()));
}

/// The freed figure runs up to its total; it never reads as nothing while it
/// does, or the sentence would change from "Moved" to "Freed".
#[test]
fn a_cleans_figures_count_up_to_their_totals() {
    use prune_app::deep_clean::banners::partway;
    use prune_app::deep_clean::state::CleanResult;
    let done = CleanResult { freed_bytes: 1000, moved_bytes: 0, ..CleanResult::default() };
    let at = |part| partway(&done, part).freed_bytes;
    assert_eq!((at(0.0), at(0.5), at(1.0), at(1.5)), (1, 500, 1000, 1000));
    assert_eq!(partway(&done, 0.5).moved_bytes, 0, "nothing stays nothing");
}
