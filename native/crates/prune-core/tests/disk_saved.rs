//! Saving, reading and comparing scans (3.x `scanArchive.test.js`,
//! `compactTree.test.js`, `compareScans.test.js`, `savedScans.test.js`,
//! `savedScans.auto.test.js`, `growthSummary.test.js`).
use std::fs;
use std::path::PathBuf;

use prune_core::disk::archive::{self, Archive, Folder, TopFile, compact, expand, parse};
use prune_core::disk::compare::{Caveat, caveats, compare, date_growth, growth};
use prune_core::disk::memory::{Estimate, Memory, estimate};
use prune_core::disk::saved::{Details, Library, Meta, Source, is_id};
use prune_core::disk::{Counts, Folded, Mark, Node, Tree};

struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Temp {
        let dir = std::env::temp_dir().join(format!("prune-scans-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        Temp(dir)
    }

    fn library(&self) -> Library {
        Library::at(&self.0)
    }

    fn files(&self) -> usize {
        fs::read_dir(&self.0).map_or(0, Iterator::count)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn dir(name: &str, size: u64, children: Vec<Folder>) -> Folder {
    Folder { name: name.into(), size, children, files: Some(0), ..Folder::default() }
}

fn archive(root: Folder) -> Archive {
    Archive { v: 1, root, top: Vec::new() }
}

fn drive(name: &str, size: u64) -> Archive {
    archive(dir(name, size, vec![dir("Games", size / 2, Vec::new())]))
}

fn named(label: &str) -> Details {
    Details { label: label.into(), ..Details::default() }
}

// ------------------------------------------------------------- the format

fn tree() -> Tree {
    let mut save = Node::file("save.dat", 500);
    save.modified = Some(1_700_000_000_000);
    save.allocated = Some(4096);
    let mut games = Node::folder("Games", vec![save, Node::file("empty", 0)]);
    games.folded = Some(Box::new(Folded { count: 40, size: 80, ..Folded::default() }));
    games.size += 80;
    let mut unseen = Node::folder("Unseen", Vec::new());
    unseen.mark = Mark::Unscanned;
    let mut capped = Node::folder("Capped", Vec::new());
    capped.children = None;
    capped.size = 9;
    Tree { root: Node::folder("C:", vec![games, capped, unseen, Node::file("top.bin", 100)]), ..Tree::default() }
}

#[test]
fn a_scan_is_saved_as_folders_with_counts_and_the_biggest_files() {
    let saved = compact(&tree(), r"C:\");
    assert_eq!((&*saved.root.name, saved.root.size), ("C:", 689));
    let games = &saved.root.children[0];
    assert_eq!(
        (games.files, games.folders, games.own_files, games.own_bytes),
        (Some(42), Some(0), Some(42), Some(580))
    );
    let capped = &saved.root.children[1];
    assert_eq!((capped.size, capped.files), (9, None), "nobody looked, so no claim of zero");
    assert_eq!((saved.root.children.len(), saved.root.files, saved.root.folders), (2, Some(43), Some(2)));
    let top: Vec<(&str, u64)> = saved.top.iter().map(|f| (f.path.as_str(), f.size)).collect();
    assert_eq!(top, [(r"C:\Games\save.dat", 500), (r"C:\top.bin", 100)]);
}

/// The very text 3.x writes and reads.
#[test]
fn the_format_is_3_xs() {
    let json = serde_json::to_string(&compact(&tree(), "C:")).unwrap();
    let expected = concat!(
        r#"{"v":1,"root":{"n":"C:","s":689,"f":43,"d":2,"fc":1,"fb":100,"c":["#,
        r#"{"n":"Games","s":580,"f":42,"d":0,"fc":42,"fb":580},{"n":"Capped","s":9}]},"#,
        r#""top":[{"p":"C:\\Games\\save.dat","s":500,"a":4096,"m":1700000000000},{"p":"C:\\top.bin","s":100}]}"#
    );
    assert_eq!(json, expected);
    assert_eq!(parse(json.as_bytes()).unwrap(), (compact(&tree(), "C:"), 3));
    // Dates with a fraction, fields nobody knows, and figures that are not any.
    let odd = r#"{"v":1,"extra":[1],"root":{"n":"C:","s":5,"m":1700000000000.75,"a":"x","f":null,"d":-4,"z":{}}}"#;
    let (read, folders) = parse(odd.as_bytes()).unwrap();
    assert_eq!(
        (read.root.modified, read.root.allocated, read.root.files, folders),
        (Some(1_700_000_000_000), None, None, 1)
    );
    assert_eq!(read.root.folders, None);
}

#[test]
fn a_file_that_is_not_a_saved_scan_is_refused() {
    let ours = "That is not a saved-scan file this version of Prune understands.";
    for bad in ["", "null", "[]", "{}", r#"{"v":2,"root":{"n":"C:","s":1}}"#] {
        assert_eq!(parse(bad.as_bytes()).unwrap_err(), ours, "{bad}");
    }
    let invalid = "The scan contains a folder that is not valid.";
    for bad in [
        r#"{"v":1}"#,
        r#"{"v":1,"root":{"n":"C:"}}"#,
        r#"{"v":1,"root":{"n":"C:","s":1,"c":[{"n":"a","s":-1}]}}"#,
        r#"{"v":1,"root":{"n":"C:","s":1,"c":[{"n":"","s":1}]}}"#,
    ] {
        assert_eq!(parse(bad.as_bytes()).unwrap_err(), invalid, "{bad}");
    }
    assert_eq!(archive::check(archive(dir("", 1, Vec::new()))).unwrap_err(), "The scan has no valid root folder.");
    // Deeper than anything Prune saves: an answer, not a full stack.
    let mut deep = dir("x", 1, Vec::new());
    for _ in 0..70 {
        deep = dir("x", 1, vec![deep]);
    }
    assert_eq!(archive::check(archive(deep)).unwrap_err(), "The scan nests deeper than Prune saves.");
    let nested = format!(r#"{{"v":1,"root":{}1{}}}"#, r#"{"n":"x","s":1,"c":["#.repeat(5000), "]}".repeat(5000));
    assert!(parse(nested.as_bytes()).is_err());
}

#[test]
fn a_saved_scan_can_be_browsed_again() {
    let back = expand(&compact(&tree(), r"C:\"), true);
    assert!(back.truncated);
    let games = back.root.child("Games").unwrap();
    assert_eq!((&*back.root.name, back.root.size, games.size), ("C:", 689, 580));
    let save = games.child("save.dat").unwrap();
    assert_eq!((save.size, save.allocated, save.modified), (500, Some(4096), Some(1_700_000_000_000)));
    // The files that were not kept by name are one block, so sizes still add up.
    let folded = games.folded.as_ref().unwrap();
    assert_eq!((folded.count, folded.size), (41, 80));
    assert_eq!(games.counts.as_deref(), Some(&Counts { files: 42, folders: 0 }));
    assert_eq!(back.root.child("Capped").unwrap().children, None);
    assert!(back.root.child("top.bin").is_some() && back.root.folded.is_none());
}

// ---------------------------------------------------------------- comparing

#[test]
fn a_comparison_names_the_folder_that_explains_a_change() {
    let older = archive(dir(
        "C:",
        1000,
        vec![
            dir("Users", 500, vec![dir("me", 480, vec![dir("Downloads", 100, Vec::new())])]),
            dir("Old", 200, vec![dir("inner", 150, Vec::new())]),
            dir("Same", 50, Vec::new()),
        ],
    ));
    let newer = archive(dir(
        "C:",
        1700,
        vec![
            dir("USERS", 1300, vec![dir("me", 1280, vec![dir("downloads", 900, Vec::new())])]),
            dir("New", 350, vec![dir("inner", 300, Vec::new())]),
            dir("Same", 50, Vec::new()),
        ],
    ));
    let c = compare(&older, &newer, 25);
    assert_eq!((c.total_before, c.total_after, c.delta()), (1000, 1700, 700));
    // `me` and `USERS` are only `downloads` again; the drive is not.
    let grew: Vec<(&str, i64)> = c.grew.iter().map(|g| (g.path.as_str(), g.delta())).collect();
    assert_eq!(grew, [(r"C:\USERS\me\downloads", 800)]);
    let one = |list: &[prune_core::disk::compare::Change]| {
        list.iter().map(|c| (c.path.clone(), c.before, c.after)).collect::<Vec<_>>()
    };
    // A new or vanished folder once, and not each folder in it.
    assert_eq!(one(&c.added), [(r"C:\New".into(), 0, 350)]);
    assert_eq!(one(&c.removed), [(r"C:\Old".into(), 200, 0)]);
    assert!(c.shrank.is_empty());
    assert_eq!(compare(&newer, &older, 25).shrank[0].delta(), -800);
    let same = compare(&older, &older, 25);
    assert!(same.grew.is_empty() && same.added.is_empty() && same.removed.is_empty() && same.delta() == 0);
}

#[test]
fn a_folder_its_contents_only_partly_explain_is_named_too() {
    let of =
        |a, b| archive(dir("C:", 5000, vec![dir("P", a + b, vec![dir("a", a, Vec::new()), dir("b", b, Vec::new())])]));
    let c = compare(&of(100, 100), &of(200, 200), 25);
    let paths: Vec<&str> = c.grew.iter().map(|g| g.path.as_str()).collect();
    assert_eq!(paths, [r"C:\P", r"C:\P\a", r"C:\P\b"]);
    assert_eq!(compare(&of(100, 100), &of(200, 200), 1).grew.len(), 1);
}

#[test]
fn what_grew_is_a_few_folders_and_never_the_drive() {
    const MB: u64 = 1 << 20;
    let of = |sizes: &[(&str, u64)]| {
        let children: Vec<Folder> = sizes.iter().map(|(n, s)| dir(n, s * MB, Vec::new())).collect();
        archive(dir("C:", children.iter().map(|c| c.size).sum(), children))
    };
    let before = of(&[("a", 1), ("b", 1), ("c", 1), ("d", 1), ("e", 1), ("f", 1)]);
    let after = of(&[("a", 3), ("b", 4), ("c", 5), ("d", 6), ("e", 7), ("f", 1), ("new", 9)]);
    let mut small = after.clone();
    small.root.children[0].size = MB + 5;
    let rows = growth(&compare(&before, &after, 25));
    let shown: Vec<(&str, u64, bool)> = rows.iter().map(|r| (r.path.as_str(), r.bytes / MB, r.is_new)).collect();
    let expected =
        [(r"C:\new", 9, true), (r"C:\e", 6, false), (r"C:\d", 5, false), (r"C:\c", 4, false), (r"C:\b", 3, false)];
    assert_eq!(shown, expected);
    assert!(growth(&compare(&before, &small, 25)).iter().all(|r| r.path != r"C:\a"), "under a megabyte");
}

#[test]
fn a_folder_that_grew_says_when_something_in_it_was_last_written() {
    const MB: u64 = 1024 * 1024;
    let at = |mut f: Folder, date: u64| {
        f.modified = Some(date);
        f
    };
    let scan = |size: u64| {
        let deep = at(dir("deep", MB, vec![at(dir("later", MB, vec![]), 700)]), 300);
        let games = at(dir("Games", size, vec![deep]), 200);
        // Its name begins like the other one's: its file is not in there.
        let more = at(dir("Games2", 2 * size, vec![]), 100);
        let mut scan = archive(dir("C:", 3 * size, vec![games, more]));
        let file =
            |path: &str, date| TopFile { path: path.into(), size: MB, modified: Some(date), ..TopFile::default() };
        scan.top = vec![
            file(r"C:\Games\world.sav", 800),
            file(r"C:\Games2\save.bin", 850),
            file(r"C:\Games\wrong.bin", 9_999),
        ];
        scan
    };
    let newer = scan(50 * MB);
    let mut c = compare(&scan(10 * MB), &newer, 25);
    date_growth(&mut c, &newer, 1_000);
    let rows = growth(&c);
    let of = |path: &str| rows.iter().find(|r| r.path == path).unwrap().changed;
    assert_eq!(of(r"C:\Games"), Some(800), "the file, and not the one dated after the scan");
    assert_eq!(of(r"C:\Games2"), Some(850));
    date_growth(&mut c, &newer, 750);
    assert_eq!(growth(&c).iter().find(|r| r.path == r"C:\Games").unwrap().changed, Some(700), "a folder far down");
}

#[test]
fn a_comparison_says_what_makes_it_less_sure() {
    let meta = |truncated, capacity_bytes, source| Meta { truncated, capacity_bytes, source, ..Meta::default() };
    let plain = meta(false, Some(100), Source::Fast);
    assert_eq!(caveats(&plain, &plain), []);
    let other = meta(true, Some(200), Source::Crawl);
    assert_eq!(caveats(&plain, &other), [Caveat::Partial, Caveat::DifferentSize, Caveat::DifferentMethod]);
    assert_eq!(caveats(&plain, &meta(false, None, Source::Fast)), []);
}

// ------------------------------------------------------------------ on disk

#[test]
fn a_saved_scan_comes_back_as_it_was() {
    let t = Temp::new("save");
    let lib = t.library();
    assert_eq!((lib.list(), lib.list_auto(None)), (Vec::new(), (Vec::new(), 0)), "before the first");
    let mut a = drive("C:", 4000);
    a.root.allocated = Some(8192);
    a.top.push(TopFile { path: r"C:\λ.bin".into(), size: 5, ..TopFile::default() });
    let details = Details { label: "  Before\nthe\u{7}clean  ".into(), source: Source::Crawl, truncated: true };
    let meta = lib.save(a.clone(), &details).unwrap();
    assert_eq!((meta.label.as_str(), meta.root.as_str(), meta.source), ("Before the clean", "C:", Source::Crawl));
    assert_eq!((meta.total_bytes, meta.allocated_bytes, meta.folders, meta.truncated), (4000, Some(8192), 2, true));
    assert!(is_id(&meta.id));
    assert_eq!(lib.list(), std::slice::from_ref(&meta));
    assert_eq!(lib.load(&meta.id), Some((meta.clone(), a)));
    let packed = fs::read(t.0.join(format!("{}.scan.gz", meta.id))).unwrap();
    assert_eq!(packed[..2], [0x1f, 0x8b]);
    // The card's fields are 3.x's, and only an automatic one says it is.
    let card = fs::read_to_string(t.0.join(format!("{}.meta.json", meta.id))).unwrap();
    assert!(card.contains(r#""savedAt":"#) && card.contains(r#""source":"crawl""#) && !card.contains("auto"), "{card}");

    let second = lib.save(drive("D:", 1), &Details::default()).unwrap();
    assert_eq!(second.label, "D:", "no name: the drive's");
    assert_eq!(lib.list().iter().map(|m| &m.id).collect::<Vec<_>>(), [&second.id, &meta.id], "newest first");
    assert!(lib.delete(&meta.id) && !lib.delete(&meta.id));
    assert_eq!((lib.load(&meta.id), t.files()), (None, 2));
}

#[test]
fn an_id_can_never_be_a_path() {
    for bad in ["", "abc", r"..\..\x", "a/b/c/d", "ABCDEF", "abcdef.scan", &"a".repeat(41)] {
        assert!(!is_id(bad), "{bad}");
    }
    let t = Temp::new("ids");
    fs::create_dir_all(&t.0).unwrap();
    let outside = t.0.join("x.meta.json");
    fs::write(&outside, "{}").unwrap();
    assert!(!t.library().delete("x") && outside.exists());
}

#[test]
fn damage_to_one_scan_does_not_hide_the_others() {
    let t = Temp::new("damage");
    let lib = t.library();
    let good = lib.save(drive("C:", 10), &named("good")).unwrap();
    let bad = lib.save(drive("C:", 10), &named("bad")).unwrap();
    fs::write(t.0.join("zzzzzz.meta.json"), "{not json").unwrap();
    fs::write(t.0.join(format!("{}.scan.gz", bad.id)), "not a zip").unwrap();
    assert_eq!(lib.list().len(), 2);
    assert_eq!((lib.load(&bad.id), lib.load("zzzzzz")), (None, None));
    assert!(lib.load(&good.id).is_some());
    assert_eq!(lib.compare(&good.id, &bad.id), None);
    let before = t.files();
    assert!(lib.save(archive(dir("", 0, Vec::new())), &named("x")).is_err());
    assert_eq!(t.files(), before, "a scan that is refused leaves nothing");
}

#[test]
fn two_scans_are_compared_from_the_older_whichever_is_named_first() {
    let t = Temp::new("compare");
    let lib = t.library();
    let old = lib.save(drive("C:", 100), &named("old")).unwrap();
    let new = lib.save(drive("C:", 300), &named("new")).unwrap();
    for (a, b) in [(&old, &new), (&new, &old)] {
        let (older, newer, c) = lib.compare(&a.id, &b.id).unwrap();
        assert_eq!((older.id.as_str(), newer.id.as_str(), c.delta()), (old.id.as_str(), new.id.as_str(), 200));
    }
}

#[test]
fn the_last_two_of_each_drive_are_kept_and_nobodys_own() {
    let t = Temp::new("auto");
    let lib = t.library();
    let own = lib.save(drive("C:", 1), &named("mine")).unwrap();
    let auto =
        |letter: char, size| lib.save_auto(letter, Some(1000), drive(&format!("{letter}:"), size), &Details::default());
    let first = auto('C', 1).unwrap();
    assert_eq!((first.auto, first.drive.as_deref(), first.capacity_bytes), (true, Some("C"), Some(1000)));
    auto('D', 1).unwrap();
    // At the same moment from several places, as drives finish together.
    std::thread::scope(|s| (0..6).for_each(|i| drop(s.spawn(move || auto('C', i + 2).unwrap()))));
    let (of_c, bytes) = lib.list_auto(Some('c'));
    assert_eq!((of_c.len(), lib.list_auto(None).0.len(), lib.list().len()), (2, 3, 4));
    assert!(bytes > 0 && of_c[0].saved_at > of_c[1].saved_at);
    assert_eq!(t.files(), 8, "the files of the older ones are gone");
    assert_eq!(lib.delete_auto(), 3);
    assert_eq!(lib.list(), [own]);
}

#[test]
fn an_automatic_scan_has_to_be_of_the_drive_it_is_for() {
    let t = Temp::new("auto-drive");
    let lib = t.library();
    let save = |letter, root| lib.save_auto(letter, None, drive(root, 1), &Details::default());
    assert_eq!(save('1', "C:").unwrap_err(), "An automatic scan needs a drive letter.");
    assert_eq!(save('D', "C:").unwrap_err(), "That scan is not of the drive it was saved for.");
    assert_eq!(t.files(), 0);
    assert!(save('c', r"C:\").is_ok());
}

#[test]
fn the_persons_own_scans_have_a_limit_the_automatic_ones_do_not_use() {
    let t = Temp::new("limit");
    let lib = t.library();
    lib.save_auto('C', None, drive("C:", 1), &Details::default()).unwrap();
    for _ in 0..50 {
        lib.save(drive("C:", 1), &Details::default()).unwrap();
    }
    let refused = lib.save(drive("C:", 1), &Details::default()).unwrap_err();
    assert_eq!(refused, "Prune keeps 50 saved scans. Delete one to save another.");
    assert!(lib.save_auto('C', None, drive("C:", 1), &Details::default()).is_ok());
}

#[test]
fn leftovers_of_a_save_cut_short_are_swept_up() {
    let t = Temp::new("orphans");
    let lib = t.library();
    let gone = lib.save_auto('C', None, drive("C:", 1), &Details::default()).unwrap();
    fs::remove_file(t.0.join(format!("{}.scan.gz", gone.id))).unwrap();
    let (stale, fresh) = (t.0.join("aaaaaa.scan.gz"), t.0.join("bbbbbb.scan.gz"));
    fs::write(&fresh, "x").unwrap();
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    fs::File::create(&stale).unwrap().set_modified(old).unwrap();
    assert_eq!(lib.list_auto(None).0.len(), 0, "a card without its scan is not listed");
    lib.save_auto('C', None, drive("C:", 1), &Details::default()).unwrap();
    lib.save_auto('C', None, drive("C:", 1), &Details::default()).unwrap();
    assert!(!stale.exists() && fresh.exists());
    // Nor does it count towards the two.
    assert_eq!((lib.list().len(), lib.list_auto(None).0.len()), (2, 2));
}

// -------------------------------------------------- what the screen remembers

#[test]
fn the_screens_remember_and_survive_damage() {
    let t = Temp::new("memory");
    let file = t.0.join("ui").join("disk-ui.json");
    assert_eq!(Memory::load(&file), Memory::default());
    let mut m = Memory { scan_mode: Some(Source::Crawl), growth_collapsed: true, ..Memory::default() };
    m.remember_fast_scan(5);
    assert_eq!(m.fast_scan_ms, Some(1000));
    for folder in ["a", "b", "c", "d", "e", " ", "f", "B"] {
        m.remember_folder(folder);
    }
    assert_eq!(m.duplicate_folders, ["B", "f", "e", "d", "c"]);
    m.save(&file).unwrap();
    assert_eq!(Memory::load(&file), m);
    fs::write(&file, "{").unwrap();
    assert_eq!(Memory::load(&file), Memory::default());
}

#[test]
fn the_time_left_is_only_what_the_last_scan_took() {
    assert_eq!(estimate(None, 100), Estimate::None);
    assert_eq!(estimate(Some(8000), 2500), Estimate::Left(6));
    assert_eq!(estimate(Some(8000), 8000), Estimate::Overrun);
    assert_eq!(estimate(Some(1), 0), Estimate::Left(1));
}

#[test]
fn a_saved_scan_that_is_read_takes_no_more_room_than_it_needs() {
    let folders = (1..8).map(|n| dir(&n.to_string(), 1, (0..n).map(|i| dir(&i.to_string(), 1, vec![])).collect()));
    let saved = archive(dir("C:", 7, folders.collect()));
    let (read, _) = parse(&serde_json::to_vec(&saved).unwrap()).unwrap();
    fn spare(f: &Folder) -> usize {
        f.children.capacity() - f.children.len() + f.children.iter().map(spare).sum::<usize>()
    }
    assert_eq!(spare(&read.root), 0);
}
