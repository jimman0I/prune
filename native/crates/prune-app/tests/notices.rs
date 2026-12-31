//! Report a bug and What's new as the app runs them (3.x `BugReportModal.test.jsx`,
//! `useWhatsNew.test.jsx`, `WhatsNewDialog.test.jsx`). Tasks are dropped: no page
//! is opened and nothing is copied.
use accesskit::{Node, NodeId, Role};
use iced::Size;
use iced::widget::text_editor::{Action, Edit, Motion};
use prune_app::access::{Command, tree};
use prune_app::app::{App, KeyInput, Message, Startup};
use prune_app::bug_report::{BugReport, Effect, Msg, Stage};
use prune_app::modal::{Modal, ModalMsg};
use prune_app::notices_fixture::{SHOTS, info, written};
use prune_app::render::{Options, draw_view, notice_app};
use prune_app::screen::Screen;
use prune_app::settings::{self, Tab};
use prune_app::whats_new;
use prune_core::bug_report::{MAX_DESCRIPTION, MAX_TITLE};
use prune_core::settings::Settings;
use prune_core::whats_new::Place;
use serde_json::json;

mod support;
#[path = "support/tree.rs"]
mod trees;
use trees::assert_valid;

fn app_last_seen(version: Option<&str>) -> App {
    let mut settings = Settings::default();
    settings.set_rest("lastSeenVersion", json!(version));
    App::new(Startup { settings, reduced_motion: true, ..Startup::default() })
}

fn report(app: &App) -> &BugReport {
    let Some(Modal::BugReport(d)) = app.modal() else { panic!("no report is open") };
    d
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::Modal(ModalMsg::BugReport(msg)));
}

fn nodes(app: &App) -> Vec<(NodeId, Node)> {
    let update = tree(&app.access_snapshot());
    assert_valid(&update);
    update.nodes
}

fn press(app: &mut App, name: &str) {
    let is = |n: &Node| n.role() == Role::Button && n.label() == Some(name) && !n.is_disabled();
    let id = nodes(app).iter().find(|(_, n)| is(n)).unwrap_or_else(|| panic!("{name}")).0;
    let command = if id.0 >> 63 == 1 { Command::Press(id) } else { Command::Nav((id.0 - 100) as usize) };
    let _ = app.update(Message::Access(command));
}

fn whats_new_is_open(app: &App) -> bool {
    matches!(app.modal(), Some(Modal::WhatsNew(_)))
}

// ------------------------------------------------------------ report a bug

#[test]
fn it_opens_from_the_rail_from_about_and_with_the_keyboard() {
    let mut app = app_last_seen(Some("4.0.0"));
    press(&mut app, "Report a bug");
    assert_eq!(report(&app).programs, None, "the list has not been read");
    assert_eq!(report(&app).info.version, env!("CARGO_PKG_VERSION"));
    send(&mut app, Msg::Close);
    assert!(app.modal().is_none(), "nothing was written: nothing is asked");

    let _ = app.update(Message::Settings(settings::Msg::Show(Tab::About)));
    let _ = app.update(Message::Navigate(Screen::Settings));
    press(&mut app, "Report a bug");
    assert_eq!(report(&app).stage, Stage::Editing);
    send(&mut app, Msg::Close);

    // The row above Settings.
    for _ in 0..2 {
        let _ = app.update(Message::Key(KeyInput { shift: true, ..KeyInput::named("Tab") }));
    }
    let _ = app.update(Message::Key(KeyInput::named("Enter")));
    assert!(matches!(app.modal(), Some(Modal::BugReport(_))));
    assert_eq!(app.screen(), Screen::Settings, "it is no screen of its own");
}

#[test]
fn a_report_needs_a_description_and_goes_once() {
    let mut d = BugReport::new(7, info(), Some(3));
    d.update(Msg::Title("Only a title".into()));
    assert!(!d.ready() && d.update(Msg::Open).is_empty());
    d.update(Msg::Details("  \n ".into()));
    assert!(!d.ready());
    d.update(Msg::Details("It broke".into()));
    let [Effect::Open { number: 7, url }] = &d.update(Msg::Open)[..] else { panic!() };
    assert!(url.starts_with("https://github.com/jimman0I/prune/issues/new?title=Only+a+title&body=It+broke"), "{url}");
    assert!(url.contains("Programs+found%3A+3"));
    assert!(d.busy() && d.update(Msg::Open).is_empty() && d.update(Msg::Close).is_empty());
    d.update(Msg::Title("later".into()));
    assert_eq!(d.title, "Only a title", "what is on its way does not change");
    d.update(Msg::Opened(6, Ok(())));
    assert!(d.busy(), "the answer to an earlier dialog");
    d.update(Msg::Opened(7, Err("no browser".into())));
    assert_eq!((d.stage, d.error.as_deref()), (Stage::Editing, Some("no browser")));
    assert_eq!(d.details(), "It broke");
    d.update(Msg::Open);
    d.update(Msg::Opened(7, Ok(())));
    assert_eq!((d.stage, d.error.as_deref()), (Stage::Opened, None));
    assert_eq!(d.update(Msg::Close), [Effect::Close], "it was sent off: nothing to lose");
}

#[test]
fn a_draft_is_thrown_away_only_after_a_yes() {
    let mut d = written(1);
    assert!(d.update(Msg::Close).is_empty() && d.confirming);
    assert_eq!(d.update(Msg::Close), [Effect::ToDetails], "Escape there means keep writing");
    assert!(!d.confirming);
    d.update(Msg::Close);
    assert_eq!(d.update(Msg::Keep), [Effect::ToDetails]);
    assert!(d.update(Msg::Discard).is_empty(), "not asked");
    d.update(Msg::Close);
    assert_eq!(d.update(Msg::Discard), [Effect::Close]);
}

#[test]
fn what_is_copied_is_the_whole_report() {
    let mut d = BugReport::new(1, info(), None);
    d.update(Msg::Details("It broke".into()));
    let body = "It broke\n\n---\nPrune 4.0.0 · Windows 11 (build 26100) · x64";
    assert_eq!(d.update(Msg::Copy), [Effect::Copy(body.into())]);
    assert!(d.copied);
    d.update(Msg::Edit(Action::Move(Motion::DocumentEnd)));
    assert!(d.copied, "moving about changes nothing");
    d.update(Msg::Edit(Action::Edit(Edit::Insert('!'))));
    assert!(!d.copied && d.details() == "It broke!");
    assert!(written(1).report().starts_with("Startup shows an entry twice\n\nI opened Startup"));
    assert!(written(1).report().ends_with("x64 · Programs found: 214"));
}

#[test]
fn the_fields_take_no_more_than_a_report_can_carry() {
    let mut d = BugReport::new(1, info(), None);
    d.update(Msg::Title("é".repeat(300)));
    assert_eq!(d.title.chars().count(), MAX_TITLE);
    let paste = |n: usize| Msg::Edit(Action::Edit(Edit::Paste("ж".repeat(n).into())));
    d.update(paste(MAX_DESCRIPTION - 10));
    d.update(paste(50));
    assert_eq!(d.details().chars().count(), MAX_DESCRIPTION);
    d.update(Msg::Edit(Action::Edit(Edit::Insert('x'))));
    assert_eq!(d.details().chars().count(), MAX_DESCRIPTION);
    d.update(Msg::Edit(Action::Edit(Edit::Backspace)));
    d.update(Msg::Edit(Action::Edit(Edit::Insert('x'))));
    assert!(d.details().ends_with("жx"));
    // What is marked makes room for what replaces it.
    d.update(Msg::Edit(Action::SelectAll));
    d.update(paste(9000));
    assert_eq!(d.details(), "ж".repeat(MAX_DESCRIPTION));
}

// -------------------------------------------------------------- what's new

#[test]
fn it_comes_once_after_an_update() {
    let mut app = app_last_seen(Some("3.3.0"));
    let _ = app.update(Message::WhatsNewDue);
    assert!(whats_new_is_open(&app));
    let _ = app.update(Message::Modal(ModalMsg::WhatsNew(whats_new::Msg::Close)));
    assert!(app.modal().is_none());
    assert_eq!(app.settings().rest["lastSeenVersion"], env!("CARGO_PKG_VERSION"));
    let _ = app.update(Message::WhatsNewDue);
    assert!(app.modal().is_none());
    let mut seen = app_last_seen(Some("4.1.0"));
    let _ = seen.update(Message::WhatsNewDue);
    assert!(seen.modal().is_none());
}

#[test]
fn a_first_start_has_nothing_new() {
    let settings = prune_core::settings::begin("en-US", false);
    let mut app = App::new(Startup { settings, reduced_motion: true, ..Startup::default() });
    let _ = app.update(Message::WhatsNewDue);
    assert!(app.modal().is_none());
}

#[test]
fn it_waits_behind_another_dialog() {
    let mut app = app_last_seen(None);
    let _ = app.update(Message::ReportBug);
    let _ = app.update(Message::WhatsNewDue);
    assert!(matches!(app.modal(), Some(Modal::BugReport(_))));
    send(&mut app, Msg::Close);
    let _ = app.update(Message::WhatsNewDue);
    assert!(whats_new_is_open(&app));
}

#[test]
fn read_by_hand_it_stays_unseen_until_the_next_start() {
    let mut app = app_last_seen(Some("3.3.0"));
    let _ = app.update(Message::Settings(settings::Msg::Show(Tab::About)));
    let _ = app.update(Message::Navigate(Screen::Settings));
    press(&mut app, "What's new in this version");
    assert!(whats_new_is_open(&app));
    press(&mut app, "Got it");
    assert_eq!(app.settings().rest["lastSeenVersion"], "3.3.0");
    let _ = app.update(Message::WhatsNewDue);
    assert!(app.modal().is_none());
}

#[test]
fn show_me_goes_there_and_counts_as_seen() {
    for (place, screen) in [
        (Place::Applications, Screen::Applications),
        (Place::Quarantine, Screen::Quarantine),
        (Place::SettingsGeneral, Screen::Settings),
        (Place::Dashboard, Screen::Dashboard),
        (Place::Features, Screen::Features),
        (Place::Appearance, Screen::Settings),
        (Place::DiskMap, Screen::DiskMap),
        (Place::DeepClean, Screen::DeepClean),
    ] {
        let mut app = app_last_seen(Some("3.3.0"));
        let _ = app.update(Message::Settings(settings::Msg::Show(Tab::Cleanup)));
        let _ = app.update(Message::WhatsNewDue);
        let _ = app.update(Message::Modal(ModalMsg::WhatsNew(whats_new::Msg::Show(place))));
        assert!(app.modal().is_none());
        assert_eq!(app.screen(), screen);
        assert_eq!(app.settings().rest["lastSeenVersion"], env!("CARGO_PKG_VERSION"));
        if place == Place::SettingsGeneral {
            assert_eq!(app.settings_page().tab, Tab::General);
        }
        if place == Place::Appearance {
            assert_eq!(app.settings_page().tab, Tab::Appearance);
        }
    }
}

/// A tab someone has not added is met on the shelf of optional tabs.
#[test]
fn show_me_opens_an_optional_tab_only_when_it_is_added() {
    for (place, tab, screen) in [
        (Place::Organizer, "moduleOrganizer", Screen::Organizer),
        (Place::FreshSetup, "moduleFreshSetup", Screen::FreshSetup),
    ] {
        for added in [false, true] {
            let mut settings = Settings::default();
            settings.set_rest("lastSeenVersion", json!("3.3.0"));
            settings.set_rest(tab, json!(added));
            let mut app = App::new(Startup { settings, reduced_motion: true, ..Startup::default() });
            let _ = app.update(Message::WhatsNewDue);
            let _ = app.update(Message::Modal(ModalMsg::WhatsNew(whats_new::Msg::Show(place))));
            assert_eq!(app.screen(), if added { screen } else { Screen::Features }, "{tab} {added}");
        }
    }
}

#[test]
fn whats_new_tells_what_this_version_brought() {
    let mut app = app_last_seen(Some("3.3.0"));
    let _ = app.update(Message::WhatsNewDue);
    let said: Vec<String> =
        app.access_snapshot().page.iter().filter_map(|(_, n)| n.label().map(str::to_owned)).collect();
    for card in ["Make it yours", "Tick and remove in the Disk Map", "Check my folders", "More to clean"] {
        assert!(said.iter().any(|s| s == card), "{card}: {said:?}");
    }
}

// ------------------------------------------------------------------ both

#[test]
fn every_state_is_a_sound_tree_and_draws_in_the_smallest_window() {
    for lang in ["en", "de", "ar"] {
        for shot in SHOTS {
            let app = notice_app(shot, &Options { lang: lang.into(), ..Options::default() });
            let all = nodes(&app);
            assert!(all.len() > 4, "{lang} {}", shot.name());
            for (_, n) in all {
                for words in [n.label(), n.value()].into_iter().flatten() {
                    let code = words.contains('{') || words.starts_with("bugReport.") || words.starts_with("whatsNew");
                    assert!(!code, "{lang} {}: {words}", shot.name());
                }
            }
            let img = draw_view(app.view(), app.palette(), app.is_dark(), Size::new(884, 521), 1.0, &[], None);
            assert!(img.rgba.chunks(4).any(|p| p[0] > 200), "{lang} {}", shot.name());
        }
    }
}
