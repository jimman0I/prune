//! The folder walk and the search for duplicates, on real files in a temp folder
//! (3.x `diskScan.test.js`, `diskScan.sizes.test.js`, `liveTree.test.js`,
//! `duplicateScan.live.test.js`, `duplicateGroups.test.js`).
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;

use prune_core::clean::cancel::Cancel;
use prune_core::clean::path_guard::PathGuard;
use prune_core::disk::duplicates::{Copy, Found, Group, Keep, Phase, find_duplicates, select_for_removal};
use prune_core::disk::exclude::Exclusions;
use prune_core::disk::live::LiveTree;
use prune_core::disk::paths::{MoveError, quarantine};
use prune_core::disk::walk::{Walked, file_system, percent, scan_folder, scan_folder_with};
use prune_core::disk::{Kind, Mark, Node};
use prune_core::removal::quarantine::Store;

struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Temp {
        let dir = std::env::temp_dir().join(format!("prune-disk-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Temp(dir)
    }

    fn file(&self, path: &str, bytes: &[u8]) -> PathBuf {
        let file = self.0.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, bytes).unwrap();
        file
    }

    fn path(&self) -> String {
        self.0.display().to_string()
    }

    fn at(&self, path: &str) -> String {
        self.0.join(path).display().to_string()
    }

    fn scan(&self) -> Walked {
        self.scan_without(&Exclusions::default())
    }

    fn scan_without(&self, exclusions: &Exclusions) -> Walked {
        scan_folder(&self.path(), exclusions, &Cancel::never(), &mut |_| {}).unwrap()
    }

    fn duplicates(&self) -> Found {
        self.duplicates_with(&Exclusions::default(), 1000, &Cancel::never())
    }

    fn duplicates_with(&self, exclusions: &Exclusions, max: usize, cancel: &Cancel) -> Found {
        find_duplicates(&self.path(), &PathGuard::for_tests(), exclusions, max, cancel, &mut |_| {}).unwrap()
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn names(node: &Node) -> Vec<&str> {
    node.children.iter().flatten().map(|c| &*c.name).collect()
}

#[test]
fn a_walk_gives_a_tree_with_true_totals() {
    let t = Temp::new("tree");
    t.file("a.txt", &[1; 100]);
    t.file(r"sub\b.bin", &[2; 5000]);
    t.file(r"sub\deeper\c.bin", &[3; 9000]);
    let walked = t.scan();
    let root = &walked.tree.root;
    assert_eq!((root.size, walked.files, walked.bytes, walked.tree.truncated), (14_100, 3, 14_100, false));
    assert_eq!(names(root), ["sub", "a.txt"], "largest first");
    let sub = root.child("sub").unwrap();
    assert_eq!((sub.size, sub.kind, names(sub)), (14_000, Kind::Folder, vec!["deeper", "b.bin"]));
    let c = sub.child("deeper").unwrap().child("c.bin").unwrap();
    // Whole clusters, and at least what is in it.
    let on_disk = c.allocated.unwrap();
    assert!(on_disk >= 9000 && on_disk.is_multiple_of(512), "{on_disk}");
    assert!(root.allocated.unwrap() >= 14_000);
    // Written just now.
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    for when in [root.modified, sub.modified, c.modified] {
        assert!((now - when.unwrap()).abs() < 60_000, "{when:?}");
    }
}

#[test]
fn a_file_small_enough_to_need_no_cluster_says_nothing_about_the_disk() {
    let t = Temp::new("tiny");
    t.file("tiny.txt", b"x");
    if file_system(&t.path()).as_deref() == Some("NTFS") {
        assert_eq!(t.scan().tree.root.child("tiny.txt").unwrap().allocated, None);
    }
}

#[test]
fn a_file_with_two_names_counts_once() {
    let t = Temp::new("links");
    let first = t.file("one.bin", &[7; 20_000]);
    fs::hard_link(&first, t.0.join("two.bin")).unwrap();
    // Two files that are only alike are two files.
    t.file("three.bin", &[7; 20_000]);
    let walked = t.scan();
    let root = &walked.tree.root;
    assert_eq!((root.size, walked.bytes, walked.files), (40_000, 40_000, 3));
    let links: Vec<&Node> = root.children.iter().flatten().filter(|c| c.mark == Mark::HardLink).collect();
    assert_eq!((links.len(), links[0].size, links[0].allocated), (1, 0, None));
    // Nor is the second name a copy that wastes space.
    let found = t.duplicates();
    assert_eq!((found.groups.len(), found.groups[0].files.len(), found.wasted()), (1, 2, 20_000));
}

/// A junction leads to files that are counted where they are.
#[test]
fn links_to_folders_are_not_followed() {
    let t = Temp::new("junction");
    t.file(r"real\big.bin", &[1; 8000]);
    let made =
        std::process::Command::new("cmd").args(["/c", "mklink", "/J", &t.at("again"), &t.at("real")]).output().unwrap();
    assert!(made.status.success(), "{made:?}");
    let walked = t.scan();
    let again = walked.tree.root.child("again").unwrap();
    assert_eq!((walked.tree.root.size, again.size, again.mark), (8000, 0, Mark::Unreadable));
    assert!(t.duplicates().groups.is_empty());
    fs::remove_dir(t.0.join("again")).unwrap();
}

#[test]
fn what_is_not_there_is_an_error() {
    let t = Temp::new("missing");
    let scan = |path: &str| scan_folder(path, &Exclusions::default(), &Cancel::never(), &mut |_| {});
    let missing = t.at("nope");
    let expected = format!("Could not read \"{missing}\" -- it may not exist or may not be accessible.");
    assert_eq!(scan(&missing), Err(expected));
    assert!(scan("").is_err());
}

#[test]
fn a_depth_limit_shortens_the_lists_and_not_the_totals() {
    let t = Temp::new("depth");
    t.file(r"a\b\c\deep.bin", &[1; 700]);
    let walked = scan_folder_with(&t.path(), &Exclusions::default(), &Cancel::never(), &mut |_| {}, 2, 200).unwrap();
    let b = walked.tree.root.child("a").unwrap().child("b").unwrap();
    assert_eq!((walked.tree.root.size, b.size, &b.children), (700, 700, &None));
}

#[test]
fn a_big_folder_folds_its_smallest_files() {
    let t = Temp::new("fold");
    for i in 1..=20usize {
        t.file(&format!("f{i}.log"), &vec![0; i * 10]);
    }
    let walked = scan_folder_with(&t.path(), &Exclusions::default(), &Cancel::never(), &mut |_| {}, 12, 5).unwrap();
    let root = &walked.tree.root;
    let folded = root.folded.as_ref().unwrap();
    assert_eq!((root.size, root.children.as_ref().unwrap().len()), (2100, 5));
    assert_eq!((folded.count, folded.size), (15, 1200));
    assert_eq!(&walked.tree.folded_exts[..], &[(".log".into(), 1200, 15)]);
}

#[test]
fn a_stopped_walk_keeps_what_it_never_reached_and_says_so() {
    let t = Temp::new("stop");
    t.file("top.bin", &[1; 50]);
    for i in 0..5 {
        t.file(&format!(r"d{i}\x.bin"), &[1; 1000]);
    }
    let cancel = Cancel::new();
    cancel.cancel();
    let walked = scan_folder(&t.path(), &Exclusions::default(), &cancel, &mut |_| {}).unwrap();
    let marks: Vec<Mark> = walked.tree.root.children.iter().flatten().map(|c| c.mark).collect();
    assert!(walked.tree.truncated);
    assert_eq!(marks.iter().filter(|m| **m == Mark::Unscanned).count(), 5);
    // The files of a folder that was listed are known.
    assert_eq!(walked.tree.root.size, 50);
}

#[test]
fn exclusions_are_named_and_count_nothing() {
    let t = Temp::new("exclude");
    t.file(r"Games\pak.bin", &[1; 900]);
    t.file(r"Users\win.iso", &[1; 300]);
    t.file(r"Users\notes.txt", &[1; 5]);
    let without = Exclusions::new(&[t.at("games")], &[".iso".into()]);
    let walked = t.scan_without(&without);
    let root = &walked.tree.root;
    assert_eq!((root.size, walked.files), (5, 1));
    assert_eq!(root.child("Games").unwrap().mark, Mark::Excluded);
    assert_eq!(root.child("Users").unwrap().child("win.iso").unwrap().mark, Mark::Excluded);
    // Not a folder that only starts with the same letters.
    let near = Exclusions::new(&[r"C:\Games".into()], &[]);
    assert!(near.matches(r"c:\GAMES\x.pak") && near.matches(r"C:\Games") && !near.matches(r"C:\GamesOld\x"));
    assert!(Exclusions::new(&[], &[]).is_empty());
}

#[test]
fn a_path_longer_than_windows_first_allowed_is_read() {
    let t = Temp::new("long");
    let deep = std::iter::repeat_n("a folder with a rather long name in it", 12).collect::<Vec<_>>().join("\\");
    let folder = PathBuf::from(format!(r"\\?\{}", t.at(&deep)));
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("deep.bin"), [1; 3000]).unwrap();
    assert!(folder.as_os_str().encode_wide().count() > 300);
    let walked = t.scan();
    let found = t.duplicates();
    let _ = fs::remove_dir_all(PathBuf::from(format!(r"\\?\{}", t.path())));
    assert_eq!((walked.tree.root.size, found.scanned), (3000, 1));
}

#[test]
fn progress_is_never_a_hundred_before_the_end() {
    assert_eq!(percent(50, Some(200)), Some(25));
    assert_eq!(percent(1999, Some(2000)), Some(99));
    assert_eq!(percent(5000, Some(2000)), Some(99));
    assert_eq!((percent(5, None), percent(5, Some(0))), (None, None));
}

// ----------------------------------------------------- the picture so far

fn folders(path: &str) -> Vec<String> {
    path.split('\\').filter(|p| !p.is_empty()).map(str::to_owned).collect()
}

#[test]
fn the_picture_so_far_adds_up_however_deep_a_file_is() {
    let mut live = LiveTree::new("C:");
    live.add(&folders(r"Games\Big\data\x"), "pak0", 1000, 4096);
    live.add(&folders("Games"), "readme", 10, 0);
    live.add(&[], "pagefile.sys", 500, 512);
    live.add(&folders("Empty"), "nothing", 0, 0);
    let first = live.snapshot();
    assert_eq!((first.root.size, first.truncated, names(&first.root)), (1510, true, vec!["Games", "pagefile.sys"]));
    let games = first.root.child("Games").unwrap();
    assert_eq!((games.size, games.allocated, names(games)), (1010, Some(4096), vec!["Big", "readme"]));
    // Two levels, and what is below them counted.
    let big = games.child("Big").unwrap();
    assert_eq!((big.size, &big.children), (1000, &None));
    live.add(&folders("Games"), "more", 90, 0);
    assert_eq!((first.root.size, live.snapshot().root.size), (1510, 1600));
}

#[test]
fn the_picture_so_far_has_only_so_many_blocks() {
    let mut live = LiveTree::new("C:");
    for i in 1..=100 {
        live.add(&[], &format!("f{i}"), i, 0);
    }
    let root = live.snapshot().root;
    let folded = root.folded.unwrap();
    assert_eq!((root.children.unwrap().len(), folded.count, folded.size), (60, 40, 820));
}

// -------------------------------------------------------------- duplicates

fn paths(group: &Group) -> Vec<&str> {
    group.files.iter().map(|f| f.path.rsplit('\\').next().unwrap()).collect()
}

#[test]
fn identical_files_are_found_wherever_they_are() {
    let t = Temp::new("dup");
    t.file("a.txt", b"the same words");
    t.file(r"sub\b.txt", b"the same words");
    t.file("other.txt", b"not quite same");
    t.file("empty1", b"");
    t.file("empty2", b"");
    let found = t.duplicates();
    assert_eq!((found.groups.len(), found.scanned, found.truncated), (1, 5, false));
    assert_eq!((paths(&found.groups[0]), found.groups[0].wasted()), (vec!["a.txt", "b.txt"], 14));
    // SHA-256 itself, so the figure means something to other tools.
    t.file(r"known\1", b"abc");
    t.file(r"known\2", b"abc");
    let digest = &t.duplicates().groups.iter().find(|g| g.size == 3).unwrap().digest.clone();
    assert_eq!(digest, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

#[test]
fn a_difference_past_the_first_part_is_still_a_difference() {
    let t = Temp::new("dup-late");
    let mut bytes = vec![5u8; 3_000_000];
    t.file("a.bin", &bytes);
    t.file("same.bin", &bytes);
    *bytes.last_mut().unwrap() = 6;
    t.file("late.bin", &bytes);
    let found = t.duplicates();
    assert_eq!((found.groups.len(), paths(&found.groups[0])), (1, vec!["a.bin", "same.bin"]));
}

#[test]
fn the_most_wasteful_group_comes_first() {
    let t = Temp::new("dup-order");
    for i in 0..4 {
        t.file(&format!("small{i}"), &[1; 1000]);
    }
    for i in 0..2 {
        t.file(&format!("big{i}"), &[2; 100_000]);
    }
    let found = t.duplicates();
    assert_eq!(found.groups.iter().map(Group::wasted).collect::<Vec<_>>(), [100_000, 3000]);
    assert_eq!(found.wasted(), 103_000);
}

#[test]
fn a_file_nobody_can_read_is_in_no_group() {
    use std::os::windows::fs::OpenOptionsExt;
    let t = Temp::new("dup-locked");
    let locked = t.file("a", b"same");
    t.file("b", b"same");
    let held = fs::OpenOptions::new().read(true).share_mode(0).open(locked).unwrap();
    assert!(t.duplicates().groups.is_empty());
    drop(held);
    assert_eq!(t.duplicates().groups.len(), 1);
}

#[test]
fn duplicates_stop_when_told_and_say_the_answer_is_partial() {
    let t = Temp::new("dup-stop");
    for i in 0..10 {
        t.file(&format!("f{i}"), b"same");
    }
    let capped = t.duplicates_with(&Exclusions::default(), 4, &Cancel::never());
    assert_eq!((capped.scanned, capped.truncated), (4, true));
    let cancel = Cancel::new();
    cancel.cancel();
    assert!(t.duplicates_with(&Exclusions::default(), 1000, &cancel).truncated);
    let without = Exclusions::new(&[t.path()], &[]);
    assert_eq!(t.duplicates_with(&without, 1000, &Cancel::never()).scanned, 0);
}

#[test]
fn duplicates_are_not_looked_for_where_prune_would_not_delete() {
    let t = Temp::new("dup-guard");
    let look = |path: &str| {
        find_duplicates(path, &PathGuard::for_tests(), &Exclusions::default(), 10, &Cancel::never(), &mut |_: Phase| {})
    };
    assert!(look("relative").is_err() && look("").is_err());
    assert_eq!(look(&t.at("gone")), Err("That folder is no longer on disk.".into()));
}

#[test]
fn one_copy_of_each_file_is_always_kept() {
    let copy = |path: &str, modified: i64| Copy { path: path.into(), size: 1, modified: Some(modified) };
    let group = |files: Vec<Copy>| Group { digest: "x".into(), size: 1, files };
    let groups = [
        group(vec![copy("c", 30), copy("a", 10), copy("b", 20)]),
        group(vec![copy("y", 5), copy("x", 5)]),
        group(vec![copy("alone", 1)]),
    ];
    assert_eq!(select_for_removal(&groups, Keep::Oldest), ["b", "c", "y"]);
    assert_eq!(select_for_removal(&groups, Keep::Newest), ["a", "b", "x"]);
    assert!(select_for_removal(&[], Keep::Oldest).is_empty());
}

// ---------------------------------------------------- moving to Quarantine

#[test]
fn a_file_or_folder_goes_to_quarantine_and_back() {
    let t = Temp::new("move");
    let store = Store { root: t.0.join("quarantine"), stats: t.0.join("stats.json") };
    let guard = PathGuard::for_tests();
    t.file(r"stuff\old game\a.bin", &[1; 100]);
    t.file(r"stuff\old game\b.bin", &[1; 50]);
    let path = t.at(r"stuff\old game");
    let batch = quarantine(&store, &guard, &path).unwrap();
    assert_eq!((batch.program_name.as_str(), batch.total_size_bytes), ("old game", Some(150)));
    assert!(batch.files[0].is_directory && !PathBuf::from(&path).exists());
    assert_eq!(store.list_batches(), std::slice::from_ref(&batch));
    store.restore(&PathBuf::from(&batch.batch_dir)).unwrap();
    assert!(PathBuf::from(&path).join("a.bin").exists() && store.list_batches().is_empty());
}

#[test]
fn a_move_that_fails_says_why_and_leaves_no_batch() {
    use std::os::windows::fs::OpenOptionsExt;
    let t = Temp::new("move-fail");
    let store = Store { root: t.0.join("quarantine"), stats: t.0.join("stats.json") };
    let guard = PathGuard::for_tests();
    let held_path = t.file("held.bin", b"x");
    let held = fs::OpenOptions::new().read(true).share_mode(0).open(&held_path).unwrap();
    let said = |path: &str| match quarantine(&store, &guard, path) {
        Err(MoveError::Failed(why)) => why,
        other => panic!("{other:?}"),
    };
    assert_eq!(said(&t.at("held.bin")), "Something is using that, or it is not yours to move.");
    assert_eq!(said(&t.at("gone.bin")), "That path is no longer there.");
    assert!(matches!(quarantine(&store, &guard, r"C:\Windows"), Err(MoveError::Protected(_))));
    drop(held);
    assert!(held_path.exists());
    assert_eq!(fs::read_dir(&store.root).unwrap().count(), 0);
}

#[test]
fn a_file_still_being_written_has_its_size() {
    use std::io::Write;
    let t = Temp::new("open");
    let mut file = fs::File::create(t.0.join("log.etl")).unwrap();
    file.write_all(&[7; 300_000]).unwrap();
    // Open all the while: the folder's own listing may still say nothing.
    let walked = t.scan();
    let log = walked.tree.root.child("log.etl").unwrap();
    assert_eq!(log.size, 300_000);
    assert!(log.allocated.unwrap() >= 300_000);
    t.file("empty", b"");
    assert_eq!(t.scan().tree.root.child("empty").unwrap().size, 0);
    drop(file);
}
