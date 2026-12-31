//! The Organizer's rules: what is planned, which folders are refused, and that a
//! move never replaces anything and can be put back. Only temporary folders.
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use prune_core::organizer::{self, By, Folder, Found, Move, Places, Refusal};

fn found(name: &str) -> Found {
    // 2026-03-05.
    Found { name: name.into(), size: 1, modified: 1_772_700_000 }
}

fn names(folder: Folder) -> String {
    format!("{folder:?}")
}

fn planned(files: &[&str], by: By, learned: &[(&str, &str)]) -> Vec<(String, String)> {
    let files: Vec<Found> = files.iter().map(|f| found(f)).collect();
    let learned: BTreeMap<String, String> = learned.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect();
    organizer::plan(&files, by, &names, &learned).into_iter().map(|m| (m.name, m.folder)).collect()
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect()
}

#[test]
fn each_known_type_has_a_folder_and_the_rest_stay() {
    let files = ["a.JPG", "b.mp4", "c.flac", "d.pdf", "e.zip", "f.msi", "g.unknown", "noext", "h.crdownload", "i.lnk"];
    let want = pairs(&[
        ("a.JPG", "Pictures"),
        ("b.mp4", "Videos"),
        ("c.flac", "Music"),
        ("d.pdf", "Documents"),
        ("e.zip", "Archives"),
        ("f.msi", "Installers"),
    ]);
    assert_eq!(planned(&files, By::Type, &[]), want);
}

#[test]
fn a_name_can_say_more_than_its_type_and_a_correction_wins() {
    let files = ["Screenshot 2026-01-02.png", "March invoice.pdf", "notes.pdf"];
    let want = pairs(&[
        ("Screenshot 2026-01-02.png", "Screenshots"),
        ("March invoice.pdf", "Invoices"),
        ("notes.pdf", "Work"),
    ]);
    assert_eq!(planned(&files, By::Type, &[("pdf", "Work")]), want);
}

#[test]
fn by_month_uses_the_date_it_was_last_changed() {
    assert_eq!(planned(&["a.png", "b.unknown"], By::Month, &[]), pairs(&[("a.png", "2026-03")]));
}

#[test]
fn a_program_beside_its_libraries_stays() {
    assert_eq!(planned(&["tool.exe", "tool.dll", "setup.msi"], By::Type, &[]), pairs(&[("setup.msi", "Installers")]));
}

struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Temp {
        let at = std::env::temp_dir().join(format!("prune-organizer-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&at);
        fs::create_dir_all(&at).unwrap();
        Temp(at)
    }

    fn file(&self, path: &str, text: &str) {
        let at = self.0.join(path);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, text).unwrap();
    }

    fn read(&self, path: &str) -> Option<String> {
        fs::read_to_string(self.0.join(path)).ok()
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// No folder is refused; the home folder only ends the search for a project.
fn nowhere() -> Places {
    Places { exactly: home(), ..Places::default() }
}

fn home() -> Vec<PathBuf> {
    std::env::var_os("USERPROFILE").map(PathBuf::from).into_iter().collect()
}

#[test]
fn folders_that_must_not_be_touched_are_refused() {
    let t = Temp::new("refused");
    for folder in ["Windows/inner", "home", "OneDrive - Sample/x", "Dropbox", "project/.git", "plain"] {
        fs::create_dir_all(t.0.join(folder)).unwrap();
    }
    let mut exactly = home();
    exactly.push(t.0.join("home"));
    let places = Places { inside: vec![t.0.join("Windows")], exactly, ..Places::default() };
    let why = |p: PathBuf| organizer::refusal(&p, &places);
    assert_eq!(why(t.0.join("Windows")), Some(Refusal::System));
    assert_eq!(why(t.0.join("Windows/inner")), Some(Refusal::System));
    assert_eq!(why(t.0.join("home")), Some(Refusal::System));
    assert_eq!(why(t.0.clone()), Some(Refusal::System), "it holds a refused folder");
    assert_eq!(why(t.0.join("OneDrive - Sample/x")), Some(Refusal::Cloud));
    assert_eq!(why(t.0.join("Dropbox")), Some(Refusal::Cloud));
    assert_eq!(why(t.0.join("project")), Some(Refusal::Project));
    assert_eq!(why(t.0.join("missing")), Some(Refusal::NotAFolder));
    assert_eq!(why(PathBuf::from(r"C:\")), Some(Refusal::System));
    assert_eq!(why(t.0.join("plain")), None);
}

#[test]
fn only_files_at_the_top_are_looked_at() {
    let t = Temp::new("scan");
    t.file("a.png", "a");
    t.file("sub/b.png", "b");
    t.file("desktop.ini", "");
    let files = organizer::scan(&t.0, &nowhere()).unwrap();
    assert_eq!(files.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["a.png"]);
}

fn go(name: &str, folder: &str) -> Move {
    Move { name: name.into(), folder: folder.into() }
}

#[test]
fn nothing_is_replaced_and_the_batch_goes_back_in_one() {
    let t = Temp::new("apply");
    let journal = t.0.join("journal.json");
    let root = t.0.join("root");
    t.file("root/a.pdf", "new");
    t.file("root/Documents/a.pdf", "old");
    t.file("root/b.png", "b");

    let done = organizer::apply(&root, &[go("a.pdf", "Documents"), go("b.png", "Pictures")], &journal).unwrap();
    assert_eq!((done.moved, done.failed.len()), (2, 0));
    assert_eq!(t.read("root/Documents/a.pdf").as_deref(), Some("old"));
    assert_eq!(t.read("root/Documents/a (2).pdf").as_deref(), Some("new"));
    assert!(organizer::can_undo(&journal));

    let back = organizer::undo_last(&journal).unwrap();
    assert_eq!((back.moved, back.failed.len()), (2, 0));
    assert_eq!(t.read("root/a.pdf").as_deref(), Some("new"));
    assert_eq!(t.read("root/b.png").as_deref(), Some("b"));
    assert!(!root.join("Pictures").exists(), "a folder it made goes when it is empty");
    assert!(root.join("Documents").exists(), "one that was there stays");
    assert!(!organizer::can_undo(&journal));
}

#[test]
fn what_cannot_go_back_stays_in_the_journal() {
    let t = Temp::new("undo");
    let journal = t.0.join("journal.json");
    let root = t.0.join("root");
    t.file("root/a.pdf", "moved");
    organizer::apply(&root, &[go("a.pdf", "Documents")], &journal).unwrap();
    t.file("root/a.pdf", "a new one in its place");

    let back = organizer::undo_last(&journal).unwrap();
    assert_eq!((back.moved, back.failed.clone()), (0, vec!["a.pdf".to_string()]));
    assert_eq!(t.read("root/a.pdf").as_deref(), Some("a new one in its place"));
    assert!(organizer::can_undo(&journal));
}

/// A name from a journal or a screen that would reach outside the folder moves
/// nothing.
#[test]
fn a_name_that_leaves_the_folder_is_refused() {
    let t = Temp::new("escape");
    let journal = t.0.join("journal.json");
    let root = t.0.join("root");
    t.file("root/a.pdf", "a");
    t.file("outside.pdf", "o");
    let moves = [go("a.pdf", ".."), go("../outside.pdf", "Documents"), go("a.pdf", r"C:\x")];
    let done = organizer::apply(&root, &moves, &journal).unwrap();
    assert_eq!((done.moved, done.failed.len()), (0, 3));
    assert!(Path::new(&root.join("a.pdf")).exists());
}
