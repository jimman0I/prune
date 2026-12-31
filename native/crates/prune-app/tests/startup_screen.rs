//! The Startup screen as the app runs it (3.x `StartupItems.test.jsx`,
//! `AddStartupDialog.test.jsx` and friends): what opens, what each press does,
//! what is said and offered back. Every task the app hands back is dropped, so
//! nothing on this PC is read or changed.
use std::sync::Arc;

use accesskit::{Node, NodeId, Role, Toggled};
use iced::{Point, Size};
use prune_app::access::{Command, tree};
use prune_app::app::{App, KeyInput, Message};
use prune_app::applications::RowMove;
use prune_app::modal::{Modal, ModalMsg};
use prune_app::render::{Options, draw_view, narrow_client_px, startup_app};
use prune_app::startup::add::{self, Add};
use prune_app::startup::careful;
use prune_app::startup::effects::answer;
use prune_app::startup::fixture::{SHOTS, Shot, id_of, items, listed};
use prune_app::startup::menu::Choice;
use prune_app::startup::page::widths;
use prune_app::startup::state::{Said, Taken, Which};
use prune_app::startup::{Effect, Msg, Startup};
use prune_app::toast::{ToastAction, Tone};
use prune_core::startup::careful::Careful;
use prune_core::startup::change::Kind;
use prune_core::startup::export::Format;
use prune_core::startup::model::Action;
use prune_core::uninstall::elevate::Elevation;

mod support;
#[path = "support/tree.rs"]
mod trees;
use support::pressable_every;
use trees::assert_valid;

fn at(shot: Shot) -> App {
    startup_app(shot, &Options::default())
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::Startup(msg));
}

fn step(s: &mut Startup, msg: Msg) -> Vec<Effect> {
    s.update(msg, String::new)
}

fn on(s: &Startup, name: &str) -> bool {
    s.list().iter().find(|i| i.name == name).unwrap().enabled
}

fn failed(why: &str) -> Result<(), Elevation> {
    Err(Elevation::Failed(why.into()))
}

fn key(app: &mut App, name: &str) {
    let _ = app.update(Message::Key(KeyInput::named(name)));
}

// --------------------------------------------------------------------- reading

#[test]
fn only_the_latest_reading_is_shown() {
    let mut s = listed();
    let first = s.reading();
    assert!(matches!(s.opened()[..], [Effect::Read(n)] if n == first + 1));
    step(&mut s, Msg::Loaded(first, Ok(Arc::new(Vec::new()))));
    assert_eq!(s.list().len(), items().len(), "a late answer is no answer");
    step(&mut s, Msg::Loaded(first + 1, Err("no".into())));
    assert_eq!(s.error.as_deref(), Some("no"));
    let again = s.opened();
    assert_eq!(again, [Effect::Read(first + 2)]);
    step(&mut s, Msg::Loaded(first + 2, Ok(Arc::new(items()))));
    assert!(s.error.is_none());
    assert!(Startup::default().changed().is_empty(), "never opened, nothing to read again");
}

#[test]
fn pictures_are_asked_for_once() {
    let mut s = Startup::default();
    s.opened();
    let n = s.reading();
    let effects = step(&mut s, Msg::Loaded(n, Ok(Arc::new(items()))));
    assert!(matches!(&effects[..], [Effect::LoadIcons(all)] if all.len() == items().len()));
    s.opened();
    let n = s.reading();
    assert!(step(&mut s, Msg::Loaded(n, Ok(Arc::new(items())))).is_empty());
}

// ------------------------------------------------------------------- switching

#[test]
fn a_switch_shows_at_once_and_goes_back_when_it_fails() {
    let mut s = listed();
    let notes = id_of("Notes");
    assert_eq!(step(&mut s, Msg::Toggle(notes.clone())), [Effect::Switch { id: notes.clone(), enabled: false }]);
    assert!(!on(&s, "Notes"));
    assert!(step(&mut s, Msg::Toggle(notes.clone())).is_empty(), "one change at a time");
    // A list read meanwhile still has the old answer.
    s.opened();
    let n = s.reading();
    step(&mut s, Msg::Loaded(n, Ok(Arc::new(items()))));
    assert!(!on(&s, "Notes"));
    assert_eq!(step(&mut s, Msg::Toggled(notes.clone(), failed("Locked."))), [Effect::Read(n + 1)]);
    assert!(on(&s, "Notes"));
    assert_eq!(s.errors[&notes], "Locked.");
    assert_eq!(s.problem.as_deref(), Some("Notes: Locked."));
    step(&mut s, Msg::Toggle(notes.clone()));
    assert!(s.errors.is_empty(), "a new try starts clean");
    step(&mut s, Msg::Toggled(notes.clone(), Ok(())));
    assert!(!on(&s, "Notes") && s.pending.is_empty());
}

#[test]
fn a_declined_prompt_is_no_problem_and_two_can_be_on_their_way() {
    let mut s = listed();
    let (a, b) = (id_of("SecurityHealth"), id_of("Print service"));
    step(&mut s, Msg::TurnOff(a.clone()));
    step(&mut s, Msg::Toggle(b.clone()));
    step(&mut s, Msg::Toggled(a, Err(Elevation::Cancelled)));
    assert!(on(&s, "SecurityHealth") && !on(&s, "Print service"));
    assert!(s.errors.is_empty() && s.problem.is_none() && s.pending.contains_key(&b));
}

#[test]
fn what_cannot_be_switched_here_is_not() {
    let mut s = listed();
    assert!(step(&mut s, Msg::Toggle(id_of("Finish update"))).is_empty());
    assert!(step(&mut s, Msg::Toggle("no such entry".into())).is_empty());
}

#[test]
fn what_would_be_missed_is_asked_about_every_time_it_is_turned_off() {
    let mut s = listed();
    let id = id_of("SecurityHealth");
    let ask = Effect::AskToTurnOff { id: id.clone(), name: "SecurityHealth".into(), why: Careful::Security };
    assert_eq!(step(&mut s, Msg::Toggle(id.clone())), std::slice::from_ref(&ask));
    assert!(on(&s, "SecurityHealth") && s.pending.is_empty(), "nothing is changed before the answer");
    assert_eq!(step(&mut s, Msg::TurnOff(id.clone())), [Effect::Switch { id: id.clone(), enabled: false }]);
    step(&mut s, Msg::Toggled(id.clone(), Ok(())));
    // Back on without a question, and off again with one.
    assert_eq!(step(&mut s, Msg::Toggle(id.clone())), [Effect::Switch { id: id.clone(), enabled: true }]);
    step(&mut s, Msg::Toggled(id.clone(), Ok(())));
    assert_eq!(step(&mut s, Msg::Toggle(id.clone())), [ask]);
    assert!(step(&mut s, Msg::TurnOff("no such entry".into())).is_empty());
}

#[test]
fn the_question_names_the_entry_says_why_and_can_be_left() {
    let mut app = at(Shot::Listed);
    let id = id_of("SecurityHealth");
    let answer = |app: &mut App, msg| {
        let _ = app.update(Message::Modal(ModalMsg::StartupCareful(msg)));
    };
    send(&mut app, Msg::Toggle(id.clone()));
    let said = format!("{:?}", tree(&app.access_snapshot()));
    assert!(said.contains("Turn off SecurityHealth?") && said.contains("protection"), "{said}");
    answer(&mut app, careful::Msg::Close);
    assert!(app.modal().is_none() && on(app.startup(), "SecurityHealth"));
    send(&mut app, Msg::Toggle(id));
    answer(&mut app, careful::Msg::TurnOff);
    assert!(app.modal().is_none() && !on(app.startup(), "SecurityHealth"));
}

#[test]
fn the_warning_is_said_with_the_entry_itself() {
    let app = at(Shot::Listed);
    let said = format!("{:?}", tree(&app.access_snapshot()));
    assert_eq!(said.matches("Part of your PC").count(), 1, "{said}");
}

// -------------------------------------------------------------------- removing

#[test]
fn only_an_entry_whose_program_is_gone_is_taken_away() {
    let mut s = listed();
    assert!(step(&mut s, Msg::Remove(id_of("Notes"))).is_empty());
    let id = id_of("Old Printer Monitor");
    let effects = step(&mut s, Msg::Remove(id.clone()));
    let [Effect::Remove(taken, batch)] = &effects[..] else { panic!("{effects:?}") };
    assert_eq!((batch.ids.len(), batch.registry_keys.len()), (1, 1));
    assert!(step(&mut s, Msg::Remove(id)).is_empty(), "already going");
    let effects = step(&mut s, Msg::Removed(taken.clone(), Ok(Some("batch-1".into()))));
    assert!(matches!(&effects[..], [Effect::Read(_), Effect::Say(Said::Removed(_, Some(b)))] if b == "batch-1"));
    assert!(s.removing.is_empty());
}

#[test]
fn everything_switched_off_goes_in_one_batch() {
    let mut s = listed();
    let effects = step(&mut s, Msg::RemoveAll(Which::Disabled));
    let [Effect::Remove(Taken::All { count, .. }, batch)] = &effects[..] else { panic!("{effects:?}") };
    // The service that is off stays: it is no registry value or shortcut.
    assert_eq!((*count, batch.ids.as_slice()), (1, &[id_of("Game Launcher")][..]));
    assert!(step(&mut s, Msg::RemoveAll(Which::Broken)).is_empty(), "one at a time");
    let taken = Taken::All { which: Which::Disabled, count: 1 };
    let effects = step(&mut s, Msg::Removed(taken, Err("Refused.".into())));
    assert!(matches!(&effects[..], [_, Effect::Say(Said::Failed(w))] if w == "Refused."));
    assert!(s.removing_all.is_none());
}

#[test]
fn a_removal_says_what_went_and_offers_it_back() {
    let mut app = at(Shot::Listed);
    let one = Taken::One { id: id_of("Old Printer Monitor"), name: "Old Printer Monitor".into() };
    send(&mut app, Msg::Removed(one, Ok(Some("batch-1".into()))));
    let toast = &app.toasts().list()[0];
    assert_eq!((toast.message.as_str(), toast.tone), ("Removed Old Printer Monitor.", Tone::Success));
    assert!(matches!(&toast.action, Some((_, ToastAction::Undo(b))) if b == &["batch-1"]));
    send(&mut app, Msg::Removed(Taken::All { which: Which::Broken, count: 1 }, Ok(None)));
    let toast = &app.toasts().list()[0];
    assert_eq!(toast.message, "Removed 1 invalid entry.");
    assert!(toast.action.is_none());
}

#[test]
fn nothing_taken_away_is_no_success() {
    let batch = || Some("b".to_owned());
    assert!(answer(false, None, true, batch()).unwrap_err().contains("registry value"));
    assert_eq!(answer(false, Some("In use.".into()), true, batch()).unwrap_err(), "In use.");
    assert_eq!(answer(true, Some("In use.".into()), true, batch()).unwrap(), batch(), "part of it can come back");
    assert_eq!(answer(false, None, false, None).unwrap(), None, "it was gone already");
}

// ------------------------------------------------------------------- the menus

#[test]
fn the_menu_opens_where_the_button_went_down_and_does_what_it_says() {
    let mut app = at(Shot::Listed);
    let drive = id_of("Cloud Drive");
    // The row's message and the window's come one after the other, either first.
    send(&mut app, Msg::Menu(drive.clone()));
    let _ = app.update(Message::RightPressed(Point::new(300.0, 200.0)));
    let menu = app.startup().menu.clone().expect("a menu");
    assert_eq!(menu.at, Point::new(300.0, 200.0));
    let does: Vec<_> = menu.items.clone();
    assert_eq!(does, [Action::End, Action::Location, Action::Folder, Action::Copy].map(Choice::Do));
    key(&mut app, "ArrowDown");
    key(&mut app, "End");
    key(&mut app, "Enter");
    assert!(app.startup().menu.is_none());
    assert_eq!(app.toasts().list()[0].message, "Path copied.");
    send(&mut app, Msg::Menu(drive));
    key(&mut app, "Escape");
    assert!(app.startup().menu.is_none());
}

#[test]
fn a_menus_choice_is_about_the_entry_it_was_opened_on() {
    let mut s = listed();
    let mut choose = |name: &str, action| {
        step(&mut s, Msg::Menu(id_of(name)));
        step(&mut s, Msg::Choose(Choice::Do(action))).remove(0)
    };
    assert!(
        matches!(choose("Cloud Drive", Action::End), Effect::Process { name, run: false, .. } if name == "Cloud Drive")
    );
    assert!(matches!(choose("Notes", Action::Run), Effect::Process { run: true, .. }));
    assert!(matches!(choose("Notes", Action::Folder), Effect::OpenFolder(i) if i.name == "Notes"));
    assert!(matches!(choose("Print service", Action::Location), Effect::OpenLocation(_)));
    assert!(matches!(choose("Old Printer Monitor", Action::Remove), Effect::Remove(..)));
    assert!(step(&mut s, Msg::Choose(Choice::Do(Action::Run))).is_empty(), "no menu is open");
    step(&mut s, Msg::ExportMenu);
    step(&mut s, Msg::MenuKey(RowMove::Down));
    assert_eq!(step(&mut s, Msg::MenuEnter), [Effect::Export(Format::Csv)]);
}

#[test]
fn a_program_that_was_started_is_looked_for_a_little_later() {
    let mut s = listed();
    let done = |run, result| Msg::Processed { name: "Notes".into(), run, result };
    assert_eq!(step(&mut s, done(true, Ok(()))), [Effect::ReadSoon, Effect::Say(Said::Started("Notes".into()))]);
    assert_eq!(step(&mut s, done(false, Ok(()))), [Effect::ReadSoon, Effect::Say(Said::Ended("Notes".into()))]);
    assert_eq!(step(&mut s, done(true, Err(Elevation::Cancelled))), [Effect::ReadSoon]);
    assert_eq!(step(&mut s, done(true, failed("x"))), [Effect::ReadSoon, Effect::Say(Said::Failed("x".into()))]);
    assert!(step(&mut s, Msg::Done(Ok(()))).is_empty());
    let mut app = at(Shot::Listed);
    send(&mut app, Msg::Done(Err("Gone.".into())));
    assert_eq!(app.toasts().list()[0].message, "That didn't work: Gone.");
}

// ---------------------------------------------------------------------- search

#[test]
fn the_search_filters_what_is_shown_and_what_is_exported() {
    let mut app = at(Shot::Listed);
    assert_eq!(app.startup().groups().len(), 6);
    let _ = app.update(Message::Key(KeyInput { ctrl: true, ..KeyInput::named("f") }));
    send(&mut app, Msg::Search("example cloud".into()));
    assert_eq!(app.startup().shown().len(), 1);
    let sheet = app.startup_export(Format::Csv);
    assert_eq!(sheet.lines().count(), 2, "{sheet}");
    assert!(sheet.contains("Startup name,Launch path,Publisher,Location,Status"));
    assert!(sheet.trim_end().ends_with("Example Cloud Ltd,Run,Running"));
    key(&mut app, "Escape");
    assert!(app.startup().query.is_empty(), "the first Escape clears it");
}

// ---------------------------------------------------------------------- adding

#[test]
fn a_program_that_was_picked_is_quoted_and_names_the_entry() {
    let mut d = Add::new(7);
    assert_eq!(d.update(add::Msg::Browse), Some(add::Effect::Browse(7)));
    assert!(d.update(add::Msg::Browse).is_none(), "one picker at a time");
    d.update(add::Msg::Picked(6, Ok(Some(r"C:\late.exe".into()))));
    assert!(d.command.is_empty() && d.picking);
    d.update(add::Msg::Picked(7, Ok(Some(r"C:\My Apps\Tool.v2.EXE".into()))));
    assert_eq!((d.command.as_str(), d.name.as_str()), (r#""C:\My Apps\Tool.v2.EXE""#, "Tool.v2"));
    d.update(add::Msg::Picked(7, Ok(Some(r"C:\Other.txt".into()))));
    assert_eq!((d.command.as_str(), d.name.as_str()), (r"C:\Other.txt", "Tool.v2"), "a name that is written stays");
}

#[test]
fn an_entry_is_added_as_it_was_written() {
    let mut d = Add::new(1);
    assert!(!d.ready() && d.update(add::Msg::Submit).is_none());
    for msg in [
        add::Msg::Name(" Tool ".into()),
        add::Msg::Command(r" C:\t.exe -x ".into()),
        add::Msg::Machine(true),
        add::Msg::Kind(Kind::Folder),
    ] {
        d.update(msg);
    }
    let Some(add::Effect::Add { name, command, machine, kind, .. }) = d.update(add::Msg::Submit) else {
        panic!("nothing asked for")
    };
    assert_eq!((name.as_str(), command.as_str(), machine, kind), ("Tool", r"C:\t.exe -x", true, Kind::Folder));
    d.update(add::Msg::Name("Other".into()));
    assert!(d.update(add::Msg::Close).is_none() && d.name == " Tool ", "nothing changes while it is added");
    d.update(add::Msg::Added(1, Err(Elevation::Cancelled)));
    assert!(!d.busy && d.error.is_none());
    d.update(add::Msg::Submit);
    d.update(add::Msg::Added(1, failed("Taken.")));
    assert_eq!(d.error.as_deref(), Some("Taken."));
    d.update(add::Msg::Submit);
    assert_eq!(d.update(add::Msg::Added(1, Ok(()))), Some(add::Effect::Added("Tool".into())));
}

#[test]
fn escape_closes_the_dialog_unless_it_is_working() {
    let mut app = at(Shot::Add);
    assert!(matches!(app.modal(), Some(Modal::AddStartup(_))));
    key(&mut app, "Escape");
    assert!(app.modal().is_none());
    let mut app = at(Shot::AddFailed);
    let tell = |app: &mut App, m| {
        let _ = app.update(Message::Modal(ModalMsg::AddStartup(m)));
    };
    tell(&mut app, add::Msg::Submit);
    key(&mut app, "Escape");
    let Some(Modal::AddStartup(d)) = app.modal() else { panic!("it closed while adding") };
    let number = d.number;
    let before = app.startup().reading();
    tell(&mut app, add::Msg::Added(number, Ok(())));
    assert!(app.modal().is_none() && app.startup().reading() > before);
    assert_eq!(app.toasts().list()[0].message, "Added notes.");
}

// -------------------------------------------------------------- a screen reader

fn nodes(app: &App) -> Vec<(NodeId, Node)> {
    let update = tree(&app.access_snapshot());
    assert_valid(&update);
    update.nodes
}

fn named(app: &App, role: Role, name: &str) -> (NodeId, Node) {
    let all = nodes(app);
    let found = all.iter().find(|(_, n)| n.role() == role && n.label().is_some_and(|l| l.contains(name)));
    found
        .unwrap_or_else(|| panic!("no {role:?} {name}: {:?}", all.iter().map(|n| n.1.label()).collect::<Vec<_>>()))
        .clone()
}

fn press(app: &mut App, id: NodeId) {
    let _ = app.update(Message::Access(Command::Press(id)));
}

#[test]
fn every_state_is_a_sound_tree_in_every_kind_of_script() {
    for lang in ["en", "ar", "ja"] {
        for shot in SHOTS {
            let app = startup_app(shot, &Options { lang: lang.into(), ..Options::default() });
            for (_, n) in nodes(&app) {
                assert!(!n.label().is_some_and(|l| l.contains('{')), "{lang}: {:?}", n.label());
            }
        }
    }
}

#[test]
fn a_screen_reader_switches_opens_the_menu_and_adds() {
    let mut app = at(Shot::Listed);
    let (notes, node) = named(&app, Role::CheckBox, "Run Notes at sign-in");
    assert_eq!(node.toggled(), Some(Toggled::True));
    press(&mut app, notes);
    assert!(!on(app.startup(), "Notes"));
    let (more, _) = named(&app, Role::Button, "More actions for Cloud Drive");
    press(&mut app, more);
    let (copy, _) = named(&app, Role::Button, "Copy launch path");
    press(&mut app, copy);
    assert!(app.startup().menu.is_none());
    let (add, _) = named(&app, Role::Button, "Add entry");
    press(&mut app, add);
    let (name, _) = named(&app, Role::SearchInput, "Name");
    let _ = app.update(Message::Access(Command::Write(name, "Tool".into())));
    let (all, _) = named(&app, Role::RadioButton, "All users");
    press(&mut app, all);
    let Some(Modal::AddStartup(d)) = app.modal() else { panic!("no dialog") };
    assert_eq!((d.name.as_str(), d.machine), ("Tool", true));
}

// ------------------------------------------------------------------ the picture

#[test]
fn the_columns_fill_the_table_and_the_description_goes_first() {
    for (width, wide) in [(600.0, false), (904.0, false), (1112.0, true), (1304.0, true)] {
        let w = widths(width, wide);
        let gaps = if wide { 7.0 } else { 6.0 };
        let flexible = w.name + w.command + w.publisher + w.description.unwrap_or(0.0);
        let whole = flexible + 2.0 + 35.0 + 35.0 + 20.0 + 104.0 + 28.0 + gaps * 12.0;
        assert!((whole - width).abs() < 0.1, "{width}: {whole}");
        assert_eq!(w.description.is_some(), wide);
    }
}

#[test]
fn everything_on_the_page_can_be_pressed() {
    let app = at(Shot::Listed);
    let said = pressable_every(app.view(), Size::new(1280.0, 1500.0), 8);
    for what in ["Toggle", "Path", "Menu(", "Remove(", "RemoveAll(Broken)", "RemoveAll(Disabled)", "ExportMenu", "Add"]
    {
        assert!(said.contains(what), "{what} is not on the page: {said}");
    }
}

#[test]
fn nothing_is_drawn_past_the_page() {
    let size = narrow_client_px(1.0);
    for lang in ["en", "el", "ar", "ja", "de"] {
        for shot in [Shot::Loading, Shot::Listed, Shot::Busy] {
            let app = startup_app(shot, &Options { lang: lang.into(), ..Options::default() });
            let img = draw_view(app.view(), app.palette(), true, size, 1.0, &[], None);
            let pixel = |x: u32, y: u32| {
                let i = ((y * size.width + x) * 4) as usize;
                img.rgba[i..i + 3].iter().map(|c| i32::from(*c)).sum::<i32>()
            };
            for y in 60..size.height {
                for x in size.width - 44..size.width - 14 {
                    let jump = (pixel(x, y) - pixel(x + 1, y)).abs();
                    assert!(jump < 60, "{lang} {}: something at {x},{y}", shot.name());
                }
            }
        }
    }
}
