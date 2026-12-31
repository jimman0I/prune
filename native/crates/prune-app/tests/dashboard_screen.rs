//! The Dashboard as the app runs it (3.x `Dashboard.test.jsx` and its cards'):
//! what is read and when, what each press does, what is said. Every task the app
//! hands back is dropped, so nothing on this PC is read or changed.
use std::sync::Arc;

use accesskit::{Node, NodeId, Role};
use iced::Size;
use prune_app::access::{Command, tree};
use prune_app::app::{App, KeyInput, Message};
use prune_app::dashboard::fixture::{SHOTS, Shot, disk, look};
use prune_app::dashboard::gauge::picture;
use prune_app::dashboard::state::{Look, Note, Phase, Space, breakdown, largest};
use prune_app::dashboard::tools::{self, Outcome, Tools};
use prune_app::dashboard::{Dashboard, Effect, Msg};
use prune_app::deep_clean::{self, DeepClean};
use prune_app::modal::{Modal, ModalMsg};
use prune_app::render::{Options, dashboard_app, draw_view, narrow_client_px};
use prune_app::screen::Screen;
use prune_core::clean::engine::{Event, ScanSummary};
use prune_core::programs::model::Program;
use prune_core::uninstall::elevate::Elevation;
use prune_core::windows_tools::TOOLS;

mod support;
#[path = "support/tree.rs"]
mod trees;
use support::pressable_every;
use trees::assert_valid;

const GB: u64 = 1 << 30;

fn at(shot: Shot) -> App {
    dashboard_app(shot, &Options::default())
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::Dashboard(msg));
}

fn phase(app: &App) -> Phase {
    app.dashboard().phase(app.deep_clean())
}

fn sized(name: &str, bytes: Option<u64>) -> Program {
    Program { id: name.into(), name: name.into(), size_bytes: bytes, ..Program::default() }
}

fn short(effects: &[Effect]) -> Vec<&'static str> {
    effects
        .iter()
        .map(|e| match e {
            Effect::Look => "look",
            Effect::Wait => "wait",
            Effect::ReadHealth => "health",
            Effect::ReadWear => "wear",
            Effect::Clean(_) => "clean",
            Effect::Go(_) => "go",
            Effect::OpenHistory => "history",
            Effect::OpenTools => "tools",
            Effect::ReviewStartup => "startup",
            Effect::Map(_) => "map",
            Effect::Do(_) => "do",
            Effect::Uninstall(_) => "uninstall",
        })
        .collect()
}

// --------------------------------------------------------------------- reading

#[test]
fn it_reads_on_opening_and_once_a_minute_while_it_is_the_screen() {
    let (mut d, clean) = (Dashboard::default(), DeepClean::default());
    assert_eq!(short(&d.opened()), ["look", "health", "wait"]);
    assert_eq!(short(&d.update(Msg::Tick, &clean, 0)), ["look", "wait"]);
    d.left();
    // Back before the minute is over: that wait is still running.
    assert_eq!(short(&d.opened()), ["look"]);
    d.left();
    assert!(d.update(Msg::Tick, &clean, 0).is_empty(), "nobody looks");
    assert_eq!(short(&d.opened()), ["look", "wait"], "and the drive is asked once");
}

#[test]
fn the_wear_is_asked_for_once_and_every_answer_says_what_it_was() {
    let (mut d, clean) = (Dashboard::default(), DeepClean::default());
    assert_eq!(short(&d.update(Msg::ReadWear, &clean, 0)), ["wear"]);
    assert!(d.update(Msg::ReadWear, &clean, 0).is_empty());
    d.update(Msg::Wear(Err(Elevation::Cancelled)), &clean, 0);
    assert_eq!((d.note.clone(), d.reading_wear), (Some(Note::NotApproved), false));
    d.update(Msg::Wear(Err(Elevation::Failed("no".into()))), &clean, 0);
    assert_eq!(d.note, Some(Note::Failed("no".into())));
    let silent = prune_core::health::Disk { life_left: None, ..disk() };
    d.update(Msg::Wear(Ok(vec![silent])), &clean, 0);
    assert_eq!(d.note, Some(Note::NoWear));
    d.update(Msg::Wear(Ok(vec![disk()])), &clean, 0);
    assert_eq!((d.note.clone(), d.disk().unwrap().life_left), (None, Some(96)));
}

// ----------------------------------------------------------------------- space

#[test]
fn what_is_used_divides_into_programs_and_the_rest() {
    let space = Space { letter: 'C', free: 40, total: 100 };
    let list = [sized("a", Some(20)), sized("b", None), sized("c", Some(5))];
    let b = breakdown(space, &list);
    assert_eq!((b.programs, b.other, b.unsized_count, b.exceeds_used), (25, 35, 1, false));
    // Programs on another drive: more than is used here, and no negative rest.
    let b = breakdown(space, &[sized("a", Some(500))]);
    assert_eq!((b.programs, b.other, b.exceeds_used), (500, 0, true));
    // Windows counting more free than there is.
    assert_eq!(Space { letter: 'C', free: 101, total: 100 }.used(), 0);
}

#[test]
fn the_largest_are_five_with_a_size_and_share_of_the_first() {
    let mut list: Vec<Program> = (1..=7).map(|n| sized(&n.to_string(), Some(n * 10))).collect();
    list.extend([sized("empty", Some(0)), sized("unknown", None)]);
    let top = largest(&list);
    let names: Vec<&str> = top.iter().map(|(p, ..)| p.name.as_str()).collect();
    assert_eq!(names, ["7", "6", "5", "4", "3"]);
    assert_eq!((top[0].2, top[4].1), (1.0, 30));
    assert!(largest(&[sized("empty", Some(0))]).is_empty());
}

// ----------------------------------------------------------- clean recommended

#[test]
fn measuring_ends_in_the_question_and_the_answer_cleans_just_that() {
    let mut app = at(Shot::Ready);
    assert_eq!(phase(&app), Phase::Idle);
    assert_eq!(phase(&at(Shot::Measuring)), Phase::Measuring);
    app = at(Shot::Confirm);
    let plan = app.dashboard().confirm.clone().expect("the question");
    assert_eq!(plan, app.deep_clean().plan());
    let ticked = app.deep_clean().selected.clone();
    send(&mut app, Msg::Confirm);
    assert_eq!(phase(&app), Phase::Cleaning);
    assert_eq!(app.deep_clean().selected, ticked, "what is ticked on Deep Clean is not touched");
    assert!(app.dashboard().confirm.is_none());

    let mut app = at(Shot::Cleaned);
    assert_eq!(phase(&app), Phase::Result);
    assert!(app.deep_clean().result.is_none(), "Deep Clean did not do it");
    assert!(!app.toasts().list().is_empty(), "it is offered back");
    send(&mut app, Msg::Done);
    assert_eq!(phase(&app), Phase::Idle);
}

#[test]
fn what_is_known_is_asked_about_at_once() {
    let mut app = at(Shot::Found);
    assert_eq!(phase(&app), Phase::Idle);
    send(&mut app, Msg::Begin);
    assert_eq!(phase(&app), Phase::Confirm);
    send(&mut app, Msg::Cancel);
    assert_eq!(phase(&app), Phase::Idle);
    send(&mut app, Msg::Rescan);
    assert_eq!(phase(&app), Phase::Measuring);
}

#[test]
fn a_stopped_measure_or_one_that_was_left_asks_nothing() {
    let done = |aborted| {
        let summary = ScanSummary { aborted, total: 1, scanned: 1 };
        Message::DeepClean(deep_clean::Msg::Scanning(1, Event::ScanDone(summary)))
    };
    let mut app = at(Shot::Measuring);
    send(&mut app, Msg::Stop);
    let _ = app.update(done(true));
    assert_eq!(phase(&app), Phase::Idle);

    let mut app = at(Shot::Measuring);
    let _ = app.update(Message::Navigate(Screen::Startup));
    let _ = app.update(done(false));
    let _ = app.update(Message::Navigate(Screen::Dashboard));
    assert_eq!(phase(&app), Phase::Idle);

    // The question does not wait for whoever comes back.
    let mut app = at(Shot::Confirm);
    let _ = app.update(Message::Navigate(Screen::Startup));
    let _ = app.update(Message::Navigate(Screen::Dashboard));
    assert_eq!(phase(&app), Phase::Idle);
}

#[test]
fn a_measure_for_the_junk_item_only_measures() {
    let mut app = at(Shot::Ready);
    send(&mut app, Msg::Measure);
    assert_eq!(phase(&app), Phase::Measuring);
    prune_app::deep_clean::fixture::scan(&mut app, false, false);
    assert_eq!(phase(&app), Phase::Idle);
    assert!(app.deep_clean().junk().0 > 0);
}

#[test]
fn nothing_is_measured_before_the_rules_are_read() {
    let mut app = at(Shot::Trouble);
    for msg in [Msg::Begin, Msg::Rescan, Msg::Measure, Msg::Confirm] {
        send(&mut app, msg);
        assert_eq!(phase(&app), Phase::Idle);
    }
}

// --------------------------------------------------------------- where it leads

#[test]
fn its_buttons_lead_to_the_other_screens() {
    for (msg, screen) in [
        (Msg::Go(Screen::Applications), Screen::Applications),
        (Msg::Go(Screen::DiskMap), Screen::DiskMap),
        (Msg::OpenHistory, Screen::Quarantine),
    ] {
        let mut app = at(Shot::Found);
        send(&mut app, msg);
        assert_eq!(app.screen(), screen);
    }
}

#[test]
fn opening_applications_after_the_dashboard_reads_the_rest_of_it() {
    // Without the made-up list: only what the Dashboard asked for is under way.
    let mut app = at(Shot::Loading);
    let _ = app.update(Message::Navigate(Screen::Applications));
    assert!(app.applications().load_running());
}

// --------------------------------------------------------------- Windows' tools

#[test]
fn a_tool_is_started_once_and_says_how_it_went() {
    let mut d = Tools::new(3);
    assert_eq!(d.update(tools::Msg::Listed(2, Ok(Vec::new()))), None);
    assert!(d.list.is_none(), "an answer to an earlier opening");
    d.update(tools::Msg::Listed(3, Ok(TOOLS.to_vec())));
    assert_eq!(d.update(tools::Msg::Start("sfc")), Some(tools::Effect::Start(3, "sfc")));
    assert_eq!(d.update(tools::Msg::Start("dism")), None);
    assert_eq!(d.update(tools::Msg::Started(3, "sfc", Ok(()))), None, "its window shows it");
    d.update(tools::Msg::Start("sfc"));
    d.update(tools::Msg::Started(3, "sfc", Err(Elevation::Cancelled)));
    assert_eq!(d.outcome, Some(Outcome::NotApproved));
    d.update(tools::Msg::Start("flushDns"));
    assert_eq!(d.outcome, None);
    assert_eq!(d.update(tools::Msg::Started(3, "flushDns", Ok(()))), Some(tools::Effect::Flushed));
}

#[test]
fn the_tools_close_with_escape_and_a_flush_is_told() {
    let mut app = at(Shot::Tools);
    let Some(Modal::Tools(d)) = app.modal() else { panic!("no dialog") };
    assert!(app.modal().unwrap().closes_beside());
    let flushed = tools::Msg::Started(d.number, "flushDns", Ok(()));
    let _ = app.update(Message::Modal(ModalMsg::Tools(flushed)));
    assert_eq!(app.toasts().list()[0].message, "DNS cache flushed.");
    let _ = app.update(Message::Key(KeyInput::named("Escape")));
    assert!(app.modal().is_none());
}

// -------------------------------------------------------------- a screen reader

fn nodes(app: &App) -> Vec<(NodeId, Node)> {
    let update = tree(&app.access_snapshot());
    assert_valid(&update);
    update.nodes
}

fn says(app: &App, words: &str) -> bool {
    nodes(app).iter().any(|(_, n)| [n.label(), n.value()].into_iter().flatten().any(|l| l.contains(words)))
}

fn press(app: &mut App, name: &str) {
    let all = nodes(app);
    let id = all.iter().find(|(_, n)| n.role() == Role::Button && n.label().is_some_and(|l| l.contains(name)));
    let id = id.unwrap_or_else(|| panic!("no button {name}")).0;
    let _ = app.update(Message::Access(Command::Press(id)));
}

#[test]
fn every_state_is_a_sound_tree_in_every_kind_of_script() {
    for lang in ["en", "ar", "ja"] {
        for shot in SHOTS {
            let app = dashboard_app(shot, &Options { lang: lang.into(), ..Options::default() });
            for (_, n) in nodes(&app) {
                assert!(!n.label().is_some_and(|l| l.contains('{')), "{lang}: {:?}", n.label());
            }
        }
    }
}

#[test]
fn a_screen_reader_hears_the_figures_and_cleans() {
    let mut app = at(Shot::Found);
    for words in
        ["719 GB used of 931 GB", "96 of 100", "Unsafe shutdowns: 37", "Prune has freed 48 GB since Oct 9, 2025"]
    {
        assert!(says(&app, words), "{words} is not said");
    }
    press(&mut app, "Review and clean");
    assert_eq!(phase(&app), Phase::Confirm);
    press(&mut app, "Cancel");
    assert_eq!(phase(&app), Phase::Idle);
    press(&mut app, "Windows tools");
    assert!(matches!(app.modal(), Some(Modal::Tools(_))));
}

#[test]
fn the_drive_s_details_open_under_drive_health() {
    let app = at(Shot::Found);
    let page = app.access_snapshot().page;
    let place = |name: &str| page.iter().position(|(_, n)| n.label() == Some(name));
    let places = ["Drive health", "Drive detail", "Junk files", "Left behind"].map(|n| place(n).expect(n));
    assert!(places.is_sorted(), "{places:?}");
}

#[test]
fn a_short_drive_and_a_missed_schedule_are_told() {
    let app = at(Shot::Trouble);
    for words in
        ["Drive C: is running low on space: 38 GB free (4%).", "3 scheduled runs were missed", "some rules failed"]
    {
        assert!(says(&app, words), "{words} is not said");
    }
    assert!(!says(&at(Shot::Found), "running low"));
}

// ------------------------------------------------------------------ the picture

#[test]
fn everything_on_the_page_can_be_pressed() {
    let tall = Size::new(1280.0, 2100.0);
    let said = pressable_every(at(Shot::Found).view(), tall, 8);
    for what in [
        "OpenTools",
        "Go(Applications)",
        "SeeMap",
        "Go(DeepClean)",
        "Rescan",
        "Begin",
        "DriveDetails",
        "Activity",
        "OpenHistory",
    ] {
        assert!(said.contains(what), "{what} is not on the page: {said}");
    }
    let said = pressable_every(at(Shot::Trouble).view(), tall, 8);
    assert!(said.contains("Go(Settings)") && said.contains("ReadWear"), "{said}");
    let said = pressable_every(at(Shot::Confirm).view(), tall, 8);
    assert!(said.contains("Confirm") && said.contains("Cancel"), "{said}");
}

#[test]
fn the_ring_is_as_full_as_its_score() {
    let ink = iced::Color::WHITE;
    let dash = |share: f32| {
        let svg = picture(share, ink, ink);
        svg.split("stroke-dasharray=\"").nth(1).map(|s| s.split(' ').next().unwrap().parse::<f32>().unwrap())
    };
    let round = std::f32::consts::TAU * 54.0;
    assert!((dash(0.5).unwrap() - round / 2.0).abs() < 0.1);
    assert_eq!(dash(0.0), None, "a round end on nothing would be a dot");
}

#[test]
fn every_state_draws_in_the_narrowest_window_in_long_and_wide_scripts() {
    let size = narrow_client_px(1.0);
    for lang in ["de", "el", "ar", "ja"] {
        for shot in [Shot::Loading, Shot::Found, Shot::Trouble, Shot::Tools] {
            let app = dashboard_app(shot, &Options { lang: lang.into(), ..Options::default() });
            let img = draw_view(app.view(), app.palette(), app.is_dark(), size, 1.0, &[], None);
            assert!(img.width > 0);
        }
    }
}

#[test]
fn an_empty_look_is_no_drive_and_no_error() {
    let mut app = at(Shot::Ready);
    send(&mut app, Msg::Looked(Arc::new(Look { space: Some(Err("Access is denied.".into())), ..Look::default() })));
    assert!(says(&app, "Access is denied."));
    send(&mut app, Msg::Looked(Arc::new(look())));
    assert_eq!(app.dashboard().look.space, Some(Ok(Space { letter: 'C', free: 212 * GB, total: 931 * GB })));
}
