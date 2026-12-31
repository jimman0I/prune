//! Check my folders, on the Organizer screen: one report, one button, every
//! move there to untick. No folder is read or changed here.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use accesskit::Role;
use prune_app::app::{App, Message, Startup};
use prune_app::organizer::check::{self, Seen};
use prune_app::organizer::{Effect, Msg, Organizer, model};
use prune_app::screen::Screen;
use prune_core::local_model::SMALL;
use prune_core::organizer::{Done, Folder, Found, Move, Refusal};
use prune_core::organizer_check::{Installers, Looked, Report, Which};

fn names(folder: Folder) -> String {
    format!("{folder:?}")
}

fn found(name: &str) -> Found {
    Found { name: name.into(), size: 1, modified: 1_772_700_000 }
}

fn looked(which: Which, root: &str, refused: Option<Refusal>, files: &[&str]) -> Looked {
    let loose: Vec<Found> = files.iter().map(|f| found(f)).collect();
    Looked { which, root: PathBuf::from(root), refused, total: loose.len() + 3, loose }
}

fn seen() -> Arc<Seen> {
    let folders = vec![
        looked(Which::Downloads, "X:/Downloads", None, &["a.pdf", "b.png", "c.xyz"]),
        looked(Which::Pictures, "X:/Pictures", None, &["holiday.jpg", "d.zip"]),
        looked(Which::Desktop, "X:/Desktop", Some(Refusal::Cloud), &["e.pdf"]),
    ];
    let report = Report {
        folders,
        kinds: vec![(Some(Folder::Pictures), 2), (Some(Folder::Documents), 2), (None, 1)],
        installers: Installers { count: 2, bytes: 3_000_000, at: Some(PathBuf::from("X:/Downloads")) },
        compare: vec![prune_core::disk::duplicates::Copy {
            path: "X:/Downloads/a.pdf".into(),
            size: 1,
            modified: None,
        }],
        cloud_only: 4,
        truncated: false,
    };
    Arc::new(Seen {
        report,
        subfolders: vec![vec!["Taxes".into()], Vec::new(), Vec::new()],
        can_undo: false,
        cloud: None,
    })
}

fn start(s: &mut Organizer) -> u64 {
    match &s.update(Msg::Check(check::Msg::Start))[..] {
        [Effect::CheckFolders(run), Effect::CheckPc] => *run,
        other => panic!("{other:?}"),
    }
}

fn say(s: &mut Organizer, msg: check::Msg) -> Vec<Effect> {
    s.update(Msg::Check(msg))
}

fn checked() -> Organizer {
    let mut s = Organizer::default();
    s.names_from(&names, BTreeMap::new());
    let run = start(&mut s);
    assert!(s.check.looking);
    let effects = say(&mut s, check::Msg::Looked(run, Ok(seen())));
    assert!(matches!(&effects[..], [Effect::Compare(files, r)] if files.len() == 1 && *r == run), "{effects:?}");
    s
}

fn lines(s: &Organizer) -> Vec<(usize, String, String, bool)> {
    s.check.moves.iter().map(|m| (m.folder, m.name.clone(), m.to.clone(), m.ticked)).collect()
}

fn line(at: usize, name: &str, to: &str, ticked: bool) -> (usize, String, String, bool) {
    (at, name.into(), to.into(), ticked)
}

fn go(name: &str, folder: &str) -> Move {
    Move { name: name.into(), folder: folder.into() }
}

#[test]
fn what_it_recommends_is_ticked_and_cloud_folders_are_not_touched() {
    let s = checked();
    let want = [
        line(0, "a.pdf", "Documents", true),
        line(0, "b.png", "Pictures", true),
        // A picture stays loose among pictures.
        line(1, "d.zip", "Archives", true),
    ];
    assert_eq!(lines(&s), want);
}

#[test]
fn one_button_asks_then_moves_what_is_still_ticked() {
    let mut s = checked();
    assert_eq!(say(&mut s, check::Msg::Apply), [], "not before the question");
    say(&mut s, check::Msg::Tick(1));
    say(&mut s, check::Msg::Ask);
    assert!(s.check.asking);
    let effects = say(&mut s, check::Msg::Apply);
    let want = vec![
        (PathBuf::from("X:/Downloads"), vec![go("a.pdf", "Documents")]),
        (PathBuf::from("X:/Pictures"), vec![go("d.zip", "Archives")]),
    ];
    assert_eq!(effects, [Effect::MoveAll(want)]);
    assert!(s.busy);
    assert_eq!(say(&mut s, check::Msg::Tick(0)), [], "the list stands still meanwhile");
    let done = Done { moved: 2, failed: Vec::new() };
    let after = say(&mut s, check::Msg::Done(Ok(done.clone())));
    assert!(matches!(&after[..], [Effect::CheckFolders(_)]), "looked at again: {after:?}");
    assert_eq!(s.check.last, Some((false, done)));
    assert!(s.can_undo && !s.busy);
    assert_eq!(say(&mut s, check::Msg::Undo), [Effect::UndoAll]);
}

#[test]
fn a_folder_changed_in_the_list_is_remembered() {
    let mut s = checked();
    say(&mut s, check::Msg::Change(0));
    say(&mut s, check::Msg::To(0, "Invoices".into()));
    say(&mut s, check::Msg::Ask);
    let effects = say(&mut s, check::Msg::Apply);
    assert_eq!(effects[0], Effect::Learn("pdf".into(), "Invoices".into()));
}

#[test]
fn answers_from_an_earlier_check_go_nowhere() {
    let mut s = Organizer::default();
    s.names_from(&names, BTreeMap::new());
    let old = start(&mut s);
    say(&mut s, check::Msg::Looked(old, Err("gone".into())));
    assert_eq!(s.check.failed.as_deref(), Some("gone"));
    let new = start(&mut s);
    assert_ne!(old, new);
    say(&mut s, check::Msg::Looked(old, Ok(seen())));
    assert!(s.check.looking && s.check.moves.is_empty());
}

#[test]
fn the_model_only_suggests_and_its_ideas_come_unticked() {
    let mut s = checked();
    s.update(Msg::Model(model::Msg::Looked(model::Pc {
        installed: Some(&SMALL),
        fits: Ok(vec![&SMALL]),
        folders: Vec::new(),
    })));
    let (run, jobs) = match &say(&mut s, check::Msg::AskModel)[..] {
        [Effect::ThinkAll { jobs, run, .. }] => (*run, jobs.clone()),
        other => panic!("{other:?}"),
    };
    // The unclear names and plain documents, never a cloud folder's.
    let asked: Vec<(usize, Vec<String>)> =
        jobs.iter().map(|j| (j.folder, j.files.iter().map(|f| f.name.clone()).collect())).collect();
    assert_eq!(asked, [(0, vec!["a.pdf".to_string(), "c.xyz".to_string()])]);
    assert!(jobs[0].folders.contains(&"Taxes".to_string()));
    say(&mut s, check::Msg::Suggested(run, 0, "c.xyz".into(), Some("Taxes".into())));
    say(&mut s, check::Msg::Suggested(run, 0, "a.pdf".into(), Some("Taxes".into())));
    let ideas: Vec<_> = lines(&s).into_iter().filter(|l| l.2 == "Taxes").collect();
    assert_eq!(ideas.len(), 2);
    assert!(ideas.iter().all(|l| !l.3), "unticked: {ideas:?}");
}

#[test]
fn comparing_can_be_stopped() {
    let mut s = checked();
    assert!(s.check.comparing.is_some());
    say(&mut s, check::Msg::StopComparing);
    assert!(s.check.comparing.is_none() && s.check.copies.is_none());
}

fn said(a: &App) -> Vec<String> {
    let words = |n: &accesskit::Node| {
        let text = if n.role() == Role::Label { n.value() } else { n.label() };
        text.unwrap_or_default().to_owned()
    };
    a.access_snapshot().page.iter().map(|(_, n)| words(n)).collect()
}

fn app(simple: bool) -> App {
    let mut settings = prune_core::settings::begin("en-US", false);
    settings.set_rest("moduleOrganizer", true.into());
    if simple {
        prune_core::interface::choose(&mut settings, prune_core::interface::Mode::Simple);
    }
    let downloads = Some("X:/Downloads".to_string());
    let mut a = App::new(Startup { settings, downloads, reduced_motion: true, ..Startup::default() });
    let _ = a.update(Message::Navigate(Screen::Organizer));
    a
}

fn has(words: &[String], part: &str) -> bool {
    words.iter().any(|w| w.contains(part))
}

#[test]
fn simple_shows_the_check_and_not_the_one_folder_sorting() {
    let simple = said(&app(true));
    assert!(has(&simple, "Check my folders"), "{simple:?}");
    assert!(!has(&simple, "Sort one folder") && !has(&simple, "By month"), "{simple:?}");
    let full = said(&app(false));
    assert!(has(&full, "Check my folders") && has(&full, "Sort one folder") && has(&full, "By month"), "{full:?}");
}

#[test]
fn the_report_is_read_out_and_simple_keeps_the_list_behind_more_options() {
    let mut a = app(true);
    let _ = a.update(Message::Organizer(Msg::Check(check::Msg::Start)));
    let run = a.organizer().check.run();
    let _ = a.update(Message::Organizer(Msg::Check(check::Msg::Looked(run, Ok(seen())))));
    let words = said(&a);
    for part in [
        "Loose files that can be sorted: 3",
        "Downloads: 3 loose",
        "sync to the cloud",
        "Installers older than a month: 2",
        "Sort them (3)",
    ] {
        assert!(has(&words, part), "{part} in {words:?}");
    }
    assert!(!has(&words, "a.pdf"), "the list waits behind More options: {words:?}");
    let full = {
        let mut a = app(false);
        let _ = a.update(Message::Organizer(Msg::Check(check::Msg::Start)));
        let run = a.organizer().check.run();
        let _ = a.update(Message::Organizer(Msg::Check(check::Msg::Looked(run, Ok(seen())))));
        said(&a)
    };
    assert!(has(&full, "a.pdf") && has(&full, "d.zip"), "{full:?}");
}

/// A picked cloud folder, as the look found it.
fn cloud_seen(running: bool, refused: Option<Refusal>) -> Arc<Seen> {
    let files: &[&str] = if refused.is_some() { &[] } else { &["a.pdf", "b.png"] };
    let report = Report { folders: vec![looked(Which::Picked, "X:/Dropbox", refused, files)], ..Report::default() };
    Arc::new(Seen { report, subfolders: vec![Vec::new()], can_undo: false, cloud: Some(check::CloudNote { running }) })
}

fn picked(running: bool, refused: Option<Refusal>) -> Organizer {
    let mut s = Organizer::default();
    s.names_from(&names, BTreeMap::new());
    s.cloud_open = true;
    assert_eq!(say(&mut s, check::Msg::Cloud), [Effect::PickCloud]);
    let run = match &say(&mut s, check::Msg::CloudPicked(Some("X:/Dropbox".into())))[..] {
        [Effect::LookCloud(run, root)] if root.as_path() == Path::new("X:/Dropbox") => *run,
        other => panic!("{other:?}"),
    };
    assert_eq!(say(&mut s, check::Msg::Looked(run, Ok(cloud_seen(running, refused)))), [], "nothing to compare");
    s
}

#[test]
fn a_cloud_folder_is_only_looked_at_when_it_is_picked() {
    let mut s = Organizer::default();
    s.names_from(&names, BTreeMap::new());
    assert_eq!(say(&mut s, check::Msg::CloudPicked(None)), [], "cancelled");
    let mut s = picked(true, None);
    assert_eq!(s.check.moves.len(), 2);
    say(&mut s, check::Msg::Ask);
    let effects = say(&mut s, check::Msg::Apply);
    let want = vec![(PathBuf::from("X:/Dropbox"), vec![go("a.pdf", "Documents"), go("b.png", "Pictures")])];
    assert_eq!(effects, [Effect::MoveAll(want)]);
    // Afterwards it is that folder that is looked at again.
    let done = Done { moved: 2, failed: Vec::new() };
    let after = say(&mut s, check::Msg::Done(Ok(done)));
    assert!(matches!(&after[..], [Effect::LookCloud(..)]), "{after:?}");
    // And Check my folders is back to the six.
    let run = s.check.run();
    say(&mut s, check::Msg::Looked(run, Ok(cloud_seen(true, None))));
    assert!(matches!(&say(&mut s, check::Msg::Start)[..], [Effect::CheckFolders(_), Effect::CheckPc]));
}

#[test]
fn the_warning_is_there_before_the_first_move_and_says_when_it_waits() {
    let mut a = app(true);
    let _ = a.update(Message::Organizer(Msg::Check(check::Msg::CloudPicked(Some("X:/Dropbox".into())))));
    let run = a.organizer().check.run();
    let _ = a.update(Message::Organizer(Msg::Check(check::Msg::Looked(run, Ok(cloud_seen(false, None))))));
    let words = said(&a);
    let at = |part: &str| words.iter().position(|w| w.contains(part)).unwrap_or_else(|| panic!("{part}: {words:?}"));
    assert!(at("move on all your devices") < at("Sort them (2)"));
    at("its app is not running");
    // Every file that would move is there to see, in Simple too.
    at("a.pdf");
    let _ = a.update(Message::Organizer(Msg::Check(check::Msg::Ask)));
    assert!(has(&said(&a), "move on all your devices"), "with the question too");
}

#[test]
fn a_service_that_has_not_passed_is_named_as_such() {
    let s = picked(true, Some(Refusal::Untried));
    assert!(s.check.moves.is_empty());
    let mut a = app(true);
    let _ = a.update(Message::Organizer(Msg::Check(check::Msg::CloudPicked(Some("X:/Dropbox".into())))));
    let run = a.organizer().check.run();
    let report = cloud_seen(true, Some(Refusal::Untried));
    let _ = a.update(Message::Organizer(Msg::Check(check::Msg::Looked(run, Ok(report)))));
    let words = said(&a);
    assert!(has(&words, "has not been tried"), "{words:?}");
    assert!(!has(&words, "move on all your devices") && !has(&words, "Sort them"), "{words:?}");
}

#[test]
fn what_stayed_is_named() {
    let mut s = checked();
    say(&mut s, check::Msg::Ask);
    say(&mut s, check::Msg::Apply);
    say(&mut s, check::Msg::Done(Ok(Done { moved: 2, failed: vec!["b.png".into()] })));
    assert_eq!(s.check.last.as_ref().map(|(_, d)| d.failed.len()), Some(1));
}

#[test]
fn recommended_puts_the_ticks_back() {
    let mut s = checked();
    let all = lines(&s);
    say(&mut s, check::Msg::Tick(0));
    say(&mut s, check::Msg::Ask);
    say(&mut s, check::Msg::Recommended);
    assert!(!s.check.asking);
    assert_eq!(lines(&s), all);
}

#[test]
fn cloud_folders_is_offered_now_that_a_service_has_passed() {
    for simple in [false, true] {
        let words = said(&app(simple));
        assert!(has(&words, "Cloud folders"), "simple {simple}: {words:?}");
    }
}
