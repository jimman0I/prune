//! The Settings screen as the app runs it (3.x `SettingsPage.test.jsx` and the
//! tests of its parts): what each control saves, what is asked first, what an
//! answer from Windows changes. Every task the app hands back is dropped; what
//! touches Windows is tried in prune-core.
use std::sync::Arc;
use std::time::{Duration, Instant};

use accesskit::{Node, NodeId, Role};
use iced::advanced::layout::{Layout, Limits};
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, Widget, clipboard};
use iced::{Event, Size, mouse, window};
use prune_app::access::{Command, tree};
use prune_app::app::{App, Message};
use prune_app::render::{Options, draw_view, settings_app};
use prune_app::settings::blocks::{Block, Control};
use prune_app::settings::effects::import_into;
use prune_app::settings::fixture::{SHOTS, Shot, cookies};
use prune_app::settings::state::{How, Slot, automation, list, patterns};
use prune_app::settings::switch::{Switch, across};
use prune_app::settings::tabs::LANGUAGE_NAMES;
use prune_app::settings::{Effect, Msg, SettingsPage, Tab};
use prune_core::clean::junk_patterns::default_patterns;
use prune_core::clean::scheduled_task::TaskStatus;
use prune_core::integration::start_with_windows;
use prune_core::settings::{LANGUAGES, Settings, SizeUnits, ThemeChoice};
use prune_core::updates::Found;
use serde_json::{Value, json};

mod support;
#[path = "support/tree.rs"]
mod trees;
use trees::assert_valid;

fn at(shot: Shot) -> App {
    settings_app(shot, &Options::default())
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::Settings(msg));
}

fn on(tab: Tab) -> (SettingsPage, Settings) {
    let (mut page, settings) = (SettingsPage::at(tab), Settings::default());
    page.opened(&settings);
    (page, settings)
}

fn with(pairs: &[(&str, Value)]) -> Settings {
    let mut s = Settings::default();
    pairs.iter().for_each(|(k, v)| s.set_rest(k, v.clone()));
    s
}

fn written(page: &mut SettingsPage, slot: Slot, text: &str, s: &Settings) -> Vec<Effect> {
    page.update(Msg::Type(slot, text.into()), s);
    page.update(Msg::Submit(slot), s)
}

// ---------------------------------------------------------------- the settings

#[test]
fn every_switch_saves_the_other_value_of_its_own_key() {
    // Off until chosen, and on until turned off.
    for tab in [Tab::General, Tab::Uninstall, Tab::Cleanup] {
        let mut app = at(Shot::About);
        send(&mut app, Msg::Show(tab));
        let mut seen = 0;
        for msg in switches(&app) {
            let Msg::Set(key, value) = msg.clone() else { continue };
            let was = app.settings().rest.get(key).cloned();
            assert_ne!(was.as_ref(), Some(&value), "{key} says what it already is");
            send(&mut app, msg);
            assert_eq!(app.settings().rest[key], value, "{key}");
            let back = switches(&app).into_iter().find(|m| matches!(m, Msg::Set(k, _) if *k == key));
            assert_eq!(back, Some(Msg::Set(key, json!(value != true))), "{key} goes back");
            send(&mut app, back.unwrap());
            seen += 1;
        }
        assert!(seen >= 2, "{tab:?}: {seen}");
    }
}

/// What each switch on the page would send.
fn switches(app: &App) -> Vec<Msg> {
    let panels = prune_app::settings::tabs::panels(app.settings_page(), &app.settings_ctx());
    let blocks = panels.into_iter().flat_map(|p| p.0).map(|(_, b)| b);
    let switch = |b| match b {
        Block::Row(r) => match r.control {
            Some(Control::Switch { press, .. }) => press,
            _ => None,
        },
        _ => None,
    };
    blocks.filter_map(switch).collect()
}

#[test]
fn a_choice_changes_the_app_at_once() {
    let mut app = at(Shot::General);
    assert!(app.is_dark());
    send(&mut app, Msg::Theme(ThemeChoice::Light));
    assert!(!app.is_dark() && app.settings().theme_synced);
    send(&mut app, Msg::Language("de"));
    assert_eq!(app.settings().language, "de");
    assert_eq!(app.access_snapshot().heading, "Einstellungen");
    send(&mut app, Msg::Units(SizeUnits::Decimal));
    assert_eq!(app.settings().size_units, SizeUnits::Decimal);
    send(&mut app, Msg::Tray(true));
    assert!(app.minimize_to_tray() && app.settings().minimize_to_tray);
    send(&mut app, Msg::Set("lowPowerMode", json!(true)));
    assert!(prune_app::motion::reduced_motion());
    send(&mut app, Msg::Set("lowPowerMode", json!(false)));
}

#[test]
fn every_language_has_its_own_name() {
    assert_eq!(LANGUAGE_NAMES.map(|(code, _)| code), LANGUAGES);
}

#[test]
fn a_failed_save_is_said_until_one_works() {
    let (mut page, s) = on(Tab::General);
    page.update(Msg::Saved(Some("no room".into())), &s);
    assert_eq!(page.save_error.as_deref(), Some("no room"));
    page.update(Msg::Saved(None), &s);
    assert_eq!(page.save_error, None);
}

#[test]
fn a_number_is_saved_as_it_is_written_and_a_blank_is_no_limit() {
    let (mut page, s) = on(Tab::Cleanup);
    let mut write = |slot, text: &str| page.update(Msg::Type(slot, text.into()), &s);
    assert_eq!(write(Slot::Retention, "30"), [Effect::Set("quarantineRetentionDays", json!(30))]);
    assert_eq!(write(Slot::Retention, ""), [Effect::Set("quarantineRetentionDays", Value::Null)]);
    assert_eq!(write(Slot::Retention, "0"), [Effect::Set("quarantineRetentionDays", Value::Null)]);
    assert_eq!(write(Slot::MaxSize, "2.5"), [Effect::Set("quarantineMaxSizeGb", json!(2.5))]);
    assert_eq!(write(Slot::SkipRecent, ""), [Effect::Set("skipRecentHours", json!(0))]);
    assert_eq!(write(Slot::SkipRecent, "-1x2"), [Effect::Set("skipRecentHours", json!(12))]);
    assert_eq!(page.typed(Slot::SkipRecent), "12", "only what a number has in it stays");
    page.left();
    assert_eq!(page.typed(Slot::SkipRecent), "", "next time it shows what is set");
}

// ------------------------------------------------------------------- the lists

#[test]
fn an_exclusion_goes_on_the_list_it_belongs_to_and_only_once() {
    let (mut page, s) = on(Tab::Cleanup);
    for (text, key, value) in [
        (r" D:\Games ", "excludeFolders", r"D:\Games"),
        ("*.iso", "excludeExtensions", ".iso"),
        (r"HKCU\Software\Vendor", "excludeRegistryKeys", r"HKCU\Software\Vendor"),
    ] {
        assert_eq!(written(&mut page, Slot::Exclusion, text, &s), [Effect::Set(key, json!([value]))]);
        assert_eq!(page.typed(Slot::Exclusion), "");
    }
    let has = with(&[("excludeFolders", json!([r"D:\Games"]))]);
    assert!(written(&mut page, Slot::Exclusion, r"D:\Games", &has).is_empty());
    assert_eq!(
        page.update(Msg::Drop("excludeFolders", r"D:\Games".into()), &has),
        [Effect::Set("excludeFolders", json!([]))]
    );
}

#[test]
fn what_will_not_do_stays_in_the_field_with_the_reason() {
    let (mut page, s) = on(Tab::Cleanup);
    for (slot, text, key) in [
        (Slot::Exclusion, "photos", "settings.exclusions.invalidFormat"),
        (Slot::Location, r"C:\Windows", "deepCleanV3.custom.error.protected"),
        (Slot::Pattern, "*.*", "junkFiles.settings.error.everything"),
    ] {
        assert!(written(&mut page, slot, text, &s).is_empty(), "{text}");
        assert_eq!((page.troubles[&slot].key.as_str(), page.typed(slot)), (key, text));
        page.update(Msg::Type(slot, "x".into()), &s);
        assert!(!page.troubles.contains_key(&slot), "gone as soon as it is changed");
        assert!(written(&mut page, slot, "  ", &s).is_empty() && !page.troubles.contains_key(&slot));
    }
}

#[test]
fn a_location_is_a_rule_of_deep_clean_from_then_on() {
    let (mut page, _) = on(Tab::Cleanup);
    let has = with(&[("customLocations", json!([r"D:\Old"]))]);
    let added = written(&mut page, Slot::Location, r"D:\Games\Cache", &has);
    assert_eq!(added, [Effect::Set("customLocations", json!([r"D:\Old", r"D:\Games\Cache"])), Effect::RulesChanged]);
    let gone = page.update(Msg::Drop("customLocations", r"d:\old".into()), &has);
    assert_eq!(gone, [Effect::Set("customLocations", json!([])), Effect::RulesChanged]);
}

#[test]
fn junk_patterns_go_back_to_the_defaults_only_after_a_yes() {
    let (mut page, s) = on(Tab::Cleanup);
    page.update(Msg::AskReset, &s);
    assert!(!page.confirm_reset, "they are the defaults");
    let own = with(&[("junkPatterns", json!([{ "pattern": "*.crash", "enabled": true }]))]);
    assert!(page.update(Msg::ResetPatterns, &own).is_empty(), "not asked yet");
    page.update(Msg::AskReset, &own);
    page.update(Msg::KeepPatterns, &own);
    assert!(!page.confirm_reset);
    page.update(Msg::AskReset, &own);
    let [Effect::Set("junkPatterns", all)] = &page.update(Msg::ResetPatterns, &own)[..] else { panic!() };
    assert_eq!(patterns(&with(&[("junkPatterns", all.clone())])), default_patterns());
    let [Effect::Set(_, off)] = &page.update(Msg::TogglePattern("*.crash".into()), &own)[..] else { panic!() };
    assert_eq!(off, &json!([{ "pattern": "*.crash", "enabled": false }]));
    let [Effect::Set(_, more)] = &written(&mut page, Slot::Pattern, "*.part", &own)[..] else { panic!() };
    assert_eq!(more.as_array().unwrap().len(), 2);
}

#[test]
fn a_kept_cookie_stays_kept_when_its_site_is_gone() {
    let mut app = at(Shot::Cleanup);
    send(&mut app, Msg::KeepCookie("old.example".into()));
    send(&mut app, Msg::Cookies(Ok(Arc::new(cookies()))));
    let id = named(&app, Role::CheckBox, "old.example").expect("still on the list");
    let _ = app.update(Message::Access(Command::Press(id)));
    assert!(list(app.settings(), "cookieKeepList").is_empty());
    // The filter narrows what shows, not what is kept.
    send(&mut app, Msg::KeepCookie("github.com".into()));
    send(&mut app, Msg::Type(Slot::Cookie, "SHOP1".into()));
    assert!(named(&app, Role::CheckBox, "github.com").is_none());
    assert!(named(&app, Role::CheckBox, "shop12.example.net").is_some());
    assert_eq!(list(app.settings(), "cookieKeepList"), ["github.com"]);
}

// ----------------------------------------------------------------- the schedule

#[test]
fn a_schedule_keeps_what_its_last_run_wrote() {
    let (mut page, _) = on(Tab::Cleanup);
    let s = with(&[("automation", json!({ "enabled": false, "hour": 4, "lastRunAt": 70 }))]);
    let [Effect::Automation(next)] = &page.update(Msg::Schedule("enabled", json!(true)), &s)[..] else { panic!() };
    assert_eq!(next, &json!({ "enabled": true, "hour": 4, "lastRunAt": 70 }));
}

#[test]
fn turning_the_schedule_on_is_checked_for_at_once() {
    let mut app = at(Shot::Cleanup);
    send(&mut app, Msg::Schedule("enabled", json!(true)));
    assert!(app.checks_schedule());
    assert_eq!(automation(app.settings())["enabled"], true);
    send(&mut app, Msg::Schedule("enabled", json!(false)));
    assert!(!app.checks_schedule());
}

#[test]
fn a_task_of_windows_is_only_for_a_schedule_that_cleans() {
    let mut app = at(Shot::Cleanup);
    let name = "Also run when Prune is closed";
    assert!(named(&app, Role::CheckBox, name).is_none(), "nothing to run");
    send(&mut app, Msg::Schedule("enabled", json!(true)));
    let there = |app: &App| nodes(app).into_iter().find(|(_, n)| n.label() == Some(name)).expect("the switch").1;
    send(&mut app, Msg::Task(How::Read, Ok(TaskStatus::default())));
    assert!(there(&app).is_disabled(), "it only measures");
    send(&mut app, Msg::Schedule("task", json!("clean")));
    assert!(!there(&app).is_disabled());
    // One that exists can always be turned off.
    send(&mut app, Msg::Schedule("task", json!("scan")));
    send(&mut app, Msg::Task(How::Read, Ok(TaskStatus { exists: true, ..Default::default() })));
    assert!(!there(&app).is_disabled());
}

#[test]
fn the_schedule_is_looked_at_again_only_while_it_shows() {
    let (mut page, s) = on(Tab::General);
    let shown = page.update(Msg::Show(Tab::Cleanup), &s);
    let Some(Effect::TickLater(turn)) = shown.iter().find(|e| matches!(e, Effect::TickLater(_))).cloned() else {
        panic!("{shown:?}")
    };
    assert_eq!(page.update(Msg::Tick(turn), &s).last(), Some(&Effect::TickLater(turn)));
    page.left();
    assert!(page.update(Msg::Tick(turn), &s).is_empty());
    page.opened(&s);
    assert!(page.update(Msg::Tick(turn), &s).is_empty(), "the old timer ends");
    assert!(page.update(Msg::Ran(Box::default()), &s).is_empty());
}

// -------------------------------------------------------------- what Windows holds

#[test]
fn a_change_waits_for_the_one_before_and_an_old_answer_does_not_undo_it() {
    let (mut page, s) = on(Tab::General);
    let status = |enabled| start_with_windows::Status { supported: true, enabled, ..Default::default() };
    let turn = Msg::SetSignIn { enabled: true, minimized: true };
    assert_eq!(page.update(turn.clone(), &s), [Effect::SetSignIn { enabled: true, minimized: true }]);
    assert!(page.update(turn.clone(), &s).is_empty());
    page.update(Msg::SignIn(How::Read, Ok(status(false))), &s);
    assert_eq!(page.sign_in.value, None, "asked before the change");
    // The other of the two says whether this one is on.
    assert_eq!(page.update(Msg::SignIn(How::Changed, Ok(status(true))), &s), [Effect::ReadAdmin]);
    assert!(page.sign_in.value.as_ref().unwrap().enabled && !page.sign_in.busy);
    page.update(turn.clone(), &s);
    page.update(Msg::SignIn(How::Changed, Err("denied".into())), &s);
    assert!(page.sign_in.value.as_ref().unwrap().enabled, "it is as it was");
    assert_eq!(page.sign_in.save_error.as_deref(), Some("denied"));
    page.update(turn, &s);
    assert_eq!(page.sign_in.save_error, None);
}

#[test]
fn a_copy_that_was_never_installed_offers_nothing_it_cannot_do() {
    let app = at(Shot::GeneralPortable);
    for name in ["Start Prune when I sign in", "Start minimized", "right-click menu", "Always run as administrator"] {
        let is = |n: &Node| n.role() == Role::CheckBox && n.label().is_some_and(|l| l.contains(name));
        let (_, node) = nodes(&app).into_iter().find(|(_, n)| is(n)).unwrap_or_else(|| panic!("{name}"));
        assert!(node.is_disabled(), "{name}");
    }
}

// ------------------------------------------------------------------ the network

#[test]
fn nothing_is_asked_of_the_network_unless_the_setting_says_so() {
    let (mut page, s) = on(Tab::General);
    assert!(!page.opened(&s).contains(&Effect::CheckUpdate));
    let on = with(&[("updateCheck", json!(true))]);
    let turned = page.update(Msg::Set("updateCheck", json!(true)), &s);
    assert_eq!(turned, [Effect::Set("updateCheck", json!(true)), Effect::CheckUpdate]);
    assert!(!page.opened(&on).contains(&Effect::CheckUpdate), "one is on its way");
    page.update(Msg::Checked(Ok(Found { latest: [4, 1, 0], newer: true, notes: Vec::new() })), &on);
    assert!(!page.opened(&on).contains(&Effect::CheckUpdate), "once a day");
    assert_eq!(page.update(Msg::OpenDownload, &on).len(), 1);
    page.update(Msg::Checked(Ok(Found { latest: [4, 0, 0], newer: false, notes: Vec::new() })), &on);
    assert!(page.update(Msg::OpenDownload, &on).is_empty());
    page.update(Msg::Checked(Err("offline".into())), &on);
    assert!(page.opened(&on).contains(&Effect::CheckUpdate), "a failure is not kept for a day");
}

// ------------------------------------------------------------------ the disk

#[test]
fn saved_scans_are_deleted_only_when_that_is_said() {
    let mut app = at(Shot::General);
    let ask = "Delete the automatic scans";
    let asked = |app: &App| {
        nodes(app).iter().any(|(_, n)| [n.label(), n.value()].into_iter().flatten().any(|w| w.contains(ask)))
    };
    assert!(!asked(&app));
    send(&mut app, Msg::Remember(false));
    assert!(asked(&app));
    send(&mut app, Msg::KeepScans);
    assert!(!asked(&app));
    let (mut page, s) = on(Tab::General);
    assert_eq!(page.update(Msg::DeleteScans, &s), [Effect::DeleteScans]);
    assert!(page.update(Msg::DeleteScans, &s).is_empty(), "once is enough");
    assert_eq!(page.update(Msg::ScansDeleted(Ok(())), &s), [Effect::ReadScans]);
    assert!(page.scans_deleted);
}

#[test]
fn a_cleaner_file_is_kept_only_when_something_in_it_can_be_used() {
    let base = std::env::temp_dir().join(format!("prune-settings-import-{}", std::process::id()));
    let (dir, from) = (base.join("kept"), base.join("from"));
    std::fs::create_dir_all(&from).unwrap();
    let file = |name: &str, action: &str| {
        let xml = format!(
            r#"<cleaner id="{name}"><label>{name}</label><option id="a"><label>A</label><description>A</description>{action}</option></cleaner>"#
        );
        let path = from.join(format!("{name}.xml"));
        std::fs::write(&path, xml).unwrap();
        path
    };
    let good = file("sketch", r#"<action command="delete" search="walk.files" path="%LOCALAPPDATA%\Sketch\Cache"/>"#);
    let useless = file("other", r#"<action command="process" cmd="format"/>"#);
    let done = import_into(&dir, &good).unwrap();
    assert!(done.kept && done.report.actions.imported == 1, "{done:?}");
    let kept = || prune_core::clean::user_rules::list_imported_in(&dir).len();
    assert_eq!(kept(), 1);
    assert!(!import_into(&dir, &useless).unwrap().kept);
    std::fs::write(from.join("no.xml"), "words").unwrap();
    assert!(["notXml", "notCleaner"].contains(&import_into(&dir, &from.join("no.xml")).unwrap_err().0.as_str()));
    assert_eq!(kept(), 1);
    let _ = std::fs::remove_dir_all(&base);

    // A file that was chosen changes Deep Clean's list; none chosen changes nothing.
    let (mut page, s) = on(Tab::Cleanup);
    assert_eq!(page.update(Msg::PickCleaner, &s), [Effect::PickCleaner]);
    assert!(page.update(Msg::PickCleaner, &s).is_empty(), "one dialog at a time");
    assert!(page.update(Msg::Imported(None), &s).is_empty() && !page.importing);
    let both = [Effect::ReadCleaners, Effect::RulesChanged];
    assert_eq!(page.update(Msg::Imported(Some(Ok(done))), &s), both);
    page.update(Msg::Imported(Some(Err(("notXml".into(), String::new())))), &s);
    let Some(Err(why)) = &page.import else { panic!() };
    assert_eq!(why.key, "deepCleanV3.imported.error.notXml");
}

// -------------------------------------------------------------- the screen reader

fn nodes(app: &App) -> Vec<(NodeId, Node)> {
    let update = tree(&app.access_snapshot());
    assert_valid(&update);
    update.nodes
}

fn named(app: &App, role: Role, name: &str) -> Option<NodeId> {
    let is = |n: &Node| n.role() == role && [n.label(), n.value()].into_iter().flatten().any(|l| l.contains(name));
    nodes(app).iter().find(|(_, n)| is(n)).map(|(id, _)| *id)
}

#[test]
fn a_reader_can_change_what_a_mouse_can() {
    let mut app = at(Shot::General);
    let press = |app: &mut App, role, name: &str| {
        let id = named(app, role, name).unwrap_or_else(|| panic!("{name}"));
        let _ = app.update(Message::Access(Command::Press(id)));
    };
    press(&mut app, Role::CheckBox, "Minimize to tray");
    assert!(app.settings().minimize_to_tray);
    // A long list unfolds, and folds when something is chosen.
    assert!(named(&app, Role::RadioButton, "Français").is_none());
    press(&mut app, Role::Button, "Language");
    press(&mut app, Role::RadioButton, "Français");
    assert_eq!(app.settings().language, "fr");
    assert!(named(&app, Role::RadioButton, "Italiano").is_none());
    send(&mut app, Msg::Language("en"));
    press(&mut app, Role::RadioButton, "Cleanup");
    assert_eq!(app.settings_page().tab, Tab::Cleanup);
    let field = named(&app, Role::SearchInput, "Location to add").expect("the field");
    let _ = app.update(Message::Access(Command::Write(field, r"D:\Games\Cache".into())));
    assert_eq!(app.settings_page().typed(Slot::Location), r"D:\Games\Cache");
}

#[test]
fn every_state_is_a_sound_tree_with_no_message_code_in_it() {
    for lang in ["en", "ar", "ja"] {
        for shot in SHOTS {
            let app = settings_app(shot, &Options { lang: lang.into(), ..Options::default() });
            let all = nodes(&app);
            assert!(all.len() > 5, "{lang} {}", shot.name());
            for (_, n) in all {
                for words in [n.label(), n.value()].into_iter().flatten() {
                    let code = words.contains('{') || words.starts_with("settings.") || words.contains("V3.");
                    let code = code || words.contains("V1.") || words.contains("V5.") || words.contains("junkFiles.");
                    assert!(!code, "{lang} {}: {words}", shot.name());
                }
            }
        }
    }
}

// ---------------------------------------------------------------- the picture

#[test]
fn every_state_draws_in_the_smallest_window() {
    for shot in SHOTS {
        let app = at(shot);
        let img = draw_view(app.view(), app.palette(), app.is_dark(), Size::new(884, 521), 1.0, &[], None);
        assert!(img.rgba.chunks(4).any(|p| p[0] > 200), "{}", shot.name());
    }
}

#[test]
fn a_switch_slides_and_then_is_still() {
    let palette = prune_app::theme::palette(true);
    let renderer = iced_tiny_skia::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
    type W = Switch<u8>;
    let make = |on: bool, press: Option<u8>, instant: bool| W::new(on, press, palette).instant(instant);
    let mut switch = make(false, Some(7), false);
    let as_widget = |s: &W| Tree::new(s as &dyn Widget<u8, iced::Theme, iced_tiny_skia::Renderer>);
    let mut tree = as_widget(&switch);
    let limits = Limits::new(Size::ZERO, Size::new(10.0, 10.0));
    let node = Widget::<u8, iced::Theme, _>::layout(&mut switch, &mut tree, &renderer, &limits);
    assert_eq!(node.size(), Size::new(40.0, 24.0), "words beside it never squeeze it");
    let mut messages = Vec::new();
    let start = Instant::now();
    let mut step = |switch: &mut W, tree: &mut Tree, event: Event| -> bool {
        let mut shell = Shell::new(&mut messages);
        let layout = Layout::new(&node);
        let cursor = mouse::Cursor::Available(layout.bounds().center());
        let clipboard = &mut clipboard::Null;
        let bounds = layout.bounds();
        Widget::<u8, iced::Theme, _>::update(
            switch, tree, &event, layout, cursor, &renderer, clipboard, &mut shell, &bounds,
        );
        !matches!(shell.redraw_request(), window::RedrawRequest::Wait)
    };
    let frame = |ms: u64| Event::Window(window::Event::RedrawRequested(start + Duration::from_millis(ms)));
    let click = [mouse::Event::ButtonPressed(mouse::Button::Left), mouse::Event::ButtonReleased(mouse::Button::Left)];
    assert!(!step(&mut switch, &mut tree, frame(0)), "nothing to draw at rest");
    for event in click {
        step(&mut switch, &mut tree, Event::Mouse(event));
    }
    // The app answers with the new value: it slides there and asks for no more frames.
    let mut switch = make(true, Some(7), false);
    assert!(step(&mut switch, &mut tree, frame(10)));
    assert!(step(&mut switch, &mut tree, frame(80)));
    let half = across(&tree);
    assert!(half > 0.1 && half < 0.9, "{half}");
    step(&mut switch, &mut tree, frame(400));
    assert_eq!(across(&tree), 1.0);
    assert!(!step(&mut switch, &mut tree, frame(420)));
    // With motion off it jumps, and one that cannot be pressed says nothing.
    let mut switch = make(false, None, true);
    step(&mut switch, &mut tree, frame(500));
    assert_eq!(across(&tree), 0.0);
    for event in click {
        step(&mut switch, &mut tree, Event::Mouse(event));
    }
    assert_eq!(messages, [7]);
}
