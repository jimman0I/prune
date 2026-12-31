//! Check my folders: the six folders are looked at, nothing in them is touched.
//! Only temporary folders.
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use prune_core::clean::cancel::Cancel;
use prune_core::disk::exclude::Exclusions;
use prune_core::organizer::{self, Folder, Move, Places, Refusal};
use prune_core::organizer_check::{self as check, Report, Which};

struct Temp(PathBuf);

impl Temp {
    fn new(what: &str) -> Temp {
        let at = std::env::temp_dir().join(format!("prune-check-{what}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&at);
        fs::create_dir_all(&at).unwrap();
        Temp(at)
    }

    fn file(&self, path: &str, content: &str) {
        let at = self.0.join(path);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, content).unwrap();
    }

    /// Last changed `days` ago.
    fn aged(&self, path: &str, days: u64) {
        self.file(path, "installer");
        let file = fs::File::options().write(true).open(self.0.join(path)).unwrap();
        file.set_modified(SystemTime::now() - Duration::from_secs(days * 86_400)).unwrap();
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn names(folder: Folder) -> String {
    format!("{folder:?}")
}

fn places() -> Places {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from).into_iter().collect();
    Places { exactly: home, ..Places::default() }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
}

fn look(folders: &[(Which, PathBuf)], places: &Places) -> Report {
    check::look(folders, places, &Exclusions::default(), now(), 10_000, &Cancel::new())
}

fn planned(report: &Report, at: usize) -> Vec<(String, String)> {
    let moves = check::planned(&report.folders[at], &names, &BTreeMap::new());
    moves.into_iter().map(|m| (m.name, m.folder)).collect()
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(a, b)| ((*a).into(), (*b).into())).collect()
}

fn compared(report: &Report, t: &Temp) -> Vec<String> {
    let cut = t.0.to_string_lossy().len() + 1;
    let mut out: Vec<String> = report.compare.iter().map(|f| f.path[cut..].replace('\\', "/")).collect();
    out.sort();
    out
}

#[test]
fn it_counts_what_lies_loose_and_what_is_further_in() {
    let t = Temp::new("count");
    t.file("Downloads/a.pdf", "1");
    t.file("Downloads/b.jpg", "2");
    t.file("Downloads/old/c.jpg", "3");
    t.file("Downloads/half.crdownload", "4");
    t.file("Downloads/.cache/d.jpg", "5");
    t.file("Downloads/code/.git/HEAD", "x");
    t.file("Downloads/code/e.jpg", "6");
    t.file("Downloads/tool/tool.exe", "7");
    t.file("Downloads/tool/tool.dll", "8");
    let report = look(&[(Which::Downloads, t.0.join("Downloads"))], &places());
    let one = &report.folders[0];
    assert_eq!(one.refused, None);
    assert_eq!(one.loose.len(), 2);
    assert_eq!(one.total, 3, "not the project's, the program's or the hidden ones");
    assert_eq!(report.kinds, [(Some(Folder::Pictures), 2), (Some(Folder::Documents), 1)]);
    assert_eq!(compared(&report, &t), ["Downloads/a.pdf", "Downloads/b.jpg", "Downloads/old/c.jpg"]);
    assert_eq!(planned(&report, 0), pairs(&[("a.pdf", "Documents"), ("b.jpg", "Pictures")]));
    assert!(!report.truncated);
}

#[test]
fn a_folder_keeps_its_own_kind_loose() {
    let t = Temp::new("own");
    for folder in ["Pictures", "Documents", "Music", "Videos", "Desktop"] {
        for file in ["x.jpg", "Screenshot 1.png", "y.pdf", "March invoice.pdf", "z.mp3", "w.mp4"] {
            t.file(&format!("{folder}/{file}"), "a");
        }
    }
    let six: Vec<(Which, PathBuf)> = [
        (Which::Pictures, "Pictures"),
        (Which::Documents, "Documents"),
        (Which::Music, "Music"),
        (Which::Videos, "Videos"),
        (Which::Desktop, "Desktop"),
    ]
    .map(|(w, n)| (w, t.0.join(n)))
    .into();
    let report = look(&six, &places());
    let left = |at: usize, kept: &str| {
        let moved: Vec<String> = planned(&report, at).into_iter().map(|(n, _)| n).collect();
        assert!(!moved.iter().any(|n| n == kept), "{kept} stays: {moved:?}");
        assert_eq!(moved.len(), 5, "{moved:?}");
    };
    left(0, "x.jpg");
    left(1, "y.pdf");
    left(2, "z.mp3");
    left(3, "w.mp4");
    assert_eq!(planned(&report, 4).len(), 6, "the Desktop keeps nothing");
}

#[test]
fn a_folder_in_the_cloud_is_counted_and_not_sorted() {
    let t = Temp::new("cloud");
    t.file("Synced/Desktop/a.pdf", "1");
    t.file("Synced/Desktop/sub/b.pdf", "2");
    let mut places = places();
    places.cloud = vec![t.0.join("Synced")];
    let report = look(&[(Which::Desktop, t.0.join("Synced/Desktop"))], &places);
    let one = &report.folders[0];
    assert_eq!(one.refused, Some(Refusal::Cloud));
    assert_eq!((one.loose.len(), one.total), (1, 2));
    assert_eq!(planned(&report, 0), []);
    assert_eq!(organizer::refusal(&t.0.join("Synced/Desktop"), &places), Some(Refusal::Cloud));
}

#[test]
fn a_project_or_a_missing_folder_is_left_alone() {
    let t = Temp::new("alone");
    t.file("Documents/package.json", "{}");
    t.file("Documents/a.pdf", "1");
    let six = [(Which::Documents, t.0.join("Documents")), (Which::Music, t.0.join("Music"))];
    let report = look(&six, &places());
    assert_eq!(report.folders[0].refused, Some(Refusal::Project));
    assert_eq!(report.folders[1].refused, Some(Refusal::NotAFolder));
    assert_eq!((report.folders[0].total, report.compare.len()), (0, 0));
}

#[test]
fn installers_are_old_after_a_month() {
    let t = Temp::new("old");
    t.aged("Downloads/old-setup.exe", 40);
    t.aged("Downloads/Installers/older.msi", 400);
    t.aged("Downloads/new-setup.exe", 3);
    t.aged("Desktop/one.msi", 90);
    // A program, not an installer.
    t.aged("Downloads/game/game.exe", 90);
    t.aged("Downloads/game/game.dll", 90);
    let six = [(Which::Downloads, t.0.join("Downloads")), (Which::Desktop, t.0.join("Desktop"))];
    let report = look(&six, &places());
    assert_eq!((report.installers.count, report.installers.bytes), (3, 27));
    assert_eq!(report.installers.at, Some(t.0.join("Downloads")), "where most of them are");
}

#[test]
fn an_excluded_folder_is_neither_counted_nor_compared() {
    let t = Temp::new("excluded");
    t.file("Documents/a.pdf", "1");
    t.file("Documents/private/b.pdf", "2");
    let skip = Exclusions::new(&[t.0.join("Documents/private").to_string_lossy().into_owned()], &[]);
    let six = [(Which::Documents, t.0.join("Documents"))];
    let report = check::look(&six, &places(), &skip, now(), 10_000, &Cancel::new());
    assert_eq!(report.folders[0].total, 1);
}

#[test]
fn it_stops_at_the_most_it_looks_at_and_says_so() {
    let t = Temp::new("most");
    for i in 0..5 {
        t.file(&format!("Downloads/{i}.pdf"), "1");
    }
    let six = [(Which::Downloads, t.0.join("Downloads"))];
    let report = check::look(&six, &places(), &Exclusions::default(), now(), 3, &Cancel::new());
    assert_eq!(report.folders[0].total, 3);
    assert!(report.truncated);
}

fn go(name: &str, folder: &str) -> Move {
    Move { name: name.into(), folder: folder.into() }
}

#[test]
fn one_undo_puts_back_every_folder_of_one_run() {
    let t = Temp::new("group");
    let journal = t.0.join("journal.json");
    let (one, two) = (t.0.join("one"), t.0.join("two"));
    t.file("one/a.pdf", "a");
    t.file("two/b.pdf", "b");
    t.file("one/earlier.pdf", "e");
    organizer::apply(&one, &[go("earlier.pdf", "Documents")], &journal).unwrap();
    let batches = [(one.clone(), vec![go("a.pdf", "Documents")]), (two.clone(), vec![go("b.pdf", "Documents")])];
    let done = organizer::apply_many(&batches, &journal).unwrap();
    assert_eq!((done.moved, done.failed.len()), (2, 0));

    let back = organizer::undo_last(&journal).unwrap();
    assert_eq!((back.moved, back.failed.len()), (2, 0));
    assert!(one.join("a.pdf").is_file() && two.join("b.pdf").is_file());
    assert!(!one.join("earlier.pdf").exists(), "the run before is still its own");
    let before = organizer::undo_last(&journal).unwrap();
    assert_eq!(before.moved, 1);
}
