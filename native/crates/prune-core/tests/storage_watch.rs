//! Storage watch: the history, what grew and the estimate. Temp folders only;
//! no notification and no drive of this PC.
use std::collections::BTreeMap;
use std::path::PathBuf;

use prune_core::storage_watch::{DriveSize, FolderSize, History, Sample, compare, forecast, grown, measure, quiet};

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Tree {
        let root = std::env::temp_dir().join(format!("prune-watch-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Tree(root)
    }

    fn put(&self, name: &str, bytes: usize) {
        let path = self.0.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, vec![0u8; bytes]).unwrap();
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn folder(size: u64) -> FolderSize {
    FolderSize { size, parts: BTreeMap::new() }
}

/// A day with one folder, `D`, and one drive, `C:` of 1000.
fn day(day: i64, size: u64, free: u64) -> Sample {
    Sample {
        day,
        drives: BTreeMap::from([("C:".to_owned(), DriveSize { total: 1000, free })]),
        folders: BTreeMap::from([("D".to_owned(), folder(size))]),
    }
}

fn history(samples: impl IntoIterator<Item = Sample>) -> History {
    let mut out = History::default();
    for one in samples {
        out.add(one);
    }
    out
}

#[test]
fn a_folder_is_measured_with_what_is_in_it() {
    let t = Tree::new("measure");
    t.put("a.bin", 10);
    t.put("sub/b.bin", 20);
    t.put("sub/deeper/c.bin", 30);
    let found = measure(&t.0);
    assert_eq!(found.size, 60);
    assert_eq!(found.parts, BTreeMap::from([("a.bin".to_owned(), 10), ("sub".to_owned(), 50)]));
}

#[test]
fn one_sample_a_day_in_order_and_only_so_many() {
    let mut h = history([day(2, 1, 1), day(1, 1, 1), day(2, 5, 5)]);
    assert_eq!(h.samples.iter().map(|s| (s.day, s.folders["D"].size)).collect::<Vec<_>>(), [(1, 1), (2, 5)]);
    for n in 3..1000 {
        h.add(day(n, 1, 1));
    }
    assert_eq!((h.samples.len(), h.samples.last().unwrap().day), (prune_core::storage_watch::KEEP_DAYS, 999));
}

#[test]
fn it_is_kept_in_a_file_and_a_damaged_one_is_no_history() {
    let t = Tree::new("file");
    let at = t.0.join("watch.json");
    let h = history([day(1, 1, 2)]);
    h.save(&at).unwrap();
    assert_eq!(History::load(&at), h);
    std::fs::write(&at, "not json").unwrap();
    assert_eq!(History::load(&at), History::default());
}

#[test]
fn growth_past_the_limit_is_counted_from_within_the_last_week() {
    let h = history([day(1, 0, 900), day(5, 100, 800), day(9, 120, 700), day(10, 400, 600)]);
    // Day 1 is more than a week before day 10, so day 5 is where it is counted from.
    let found = grown(&h, &[("D".to_owned(), 200)]);
    assert_eq!(found.iter().map(|g| (g.folder.as_str(), g.bytes, g.since)).collect::<Vec<_>>(), [("D", 300, 5)]);
    assert!(grown(&h, &[("D".to_owned(), 301)]).is_empty());
    assert!(grown(&h, &[("elsewhere".to_owned(), 0)]).is_empty());
    assert!(grown(&history([day(1, 100, 1)]), &[("D".to_owned(), 0)]).is_empty());
}

#[test]
fn there_is_no_estimate_before_four_days() {
    assert_eq!(forecast(&history([day(1, 0, 900), day(2, 0, 800), day(3, 0, 700)]), "C:"), None);
}

#[test]
fn a_filling_drive_says_when_it_will_be_full() {
    let h = history([day(1, 0, 400), day(2, 0, 390), day(3, 0, 380), day(4, 0, 370)]);
    let f = forecast(&h, "C:").unwrap();
    assert_eq!(f.free_in, [(7, 300), (30, 70), (90, 0)]);
    assert_eq!(f.full_in, Some(37));
}

#[test]
fn a_drive_that_is_not_filling_has_no_day() {
    let h = history([day(1, 0, 300), day(2, 0, 310), day(3, 0, 305), day(4, 0, 320)]);
    assert_eq!(forecast(&h, "C:").unwrap().full_in, None);
    assert_eq!(forecast(&h, "Z:"), None);
}

#[test]
fn two_days_compare_folder_by_folder() {
    let mut late = day(9, 500, 100);
    late.folders.get_mut("D").unwrap().parts = BTreeMap::from([("big".to_owned(), 450), ("same".to_owned(), 50)]);
    let mut early = day(1, 100, 900);
    early.folders.get_mut("D").unwrap().parts = BTreeMap::from([("same".to_owned(), 50), ("gone".to_owned(), 50)]);
    let found = compare(&history([early, late]), 1, 9);
    let said: Vec<_> = found.iter().map(|c| (c.folder.as_str(), c.before, c.after)).collect();
    assert_eq!(said, [("D", 100, 500)]);
    let parts: Vec<_> = found[0].parts.iter().map(|(n, d)| (n.as_str(), *d)).collect();
    assert_eq!(parts, [("big", 450), ("gone", -50)]);
    assert!(compare(&history([day(1, 1, 1)]), 1, 2).is_empty());
}

#[test]
fn it_only_looks_by_itself_when_idle_and_plugged_in() {
    assert!(quiet(600, true));
    assert!(!quiet(60, true));
    assert!(!quiet(600, false));
}

#[test]
fn the_daily_look_is_owed_once_a_day_and_only_when_switched_on() {
    let on = prune_core::storage_watch::Config { daily: true, ..Default::default() };
    let off = prune_core::storage_watch::Config::default();
    let h = history([day(4, 1, 1)]);
    assert!(on.due(&h, 5));
    assert!(!on.due(&h, 4));
    assert!(!off.due(&h, 5));
    let saved = prune_core::storage_watch::Config {
        daily: true,
        alerts: true,
        folders: vec![prune_core::storage_watch::Watched { path: "X:/a".into(), limit: 7 }],
    };
    assert_eq!(prune_core::storage_watch::Config::read(Some(&saved.value())), saved);
    assert_eq!(prune_core::storage_watch::Config::read(None), off);
}

#[test]
fn a_folder_that_grew_is_told_of_once_a_week() {
    let config = prune_core::storage_watch::Config {
        daily: true,
        alerts: true,
        folders: vec![prune_core::storage_watch::Watched { path: "D".into(), limit: 100 }],
    };
    let mut h = history([day(1, 0, 1), day(2, 500, 1)]);
    assert_eq!(h.news(&config).len(), 1);
    h.add(day(3, 900, 1));
    assert!(h.news(&config).is_empty());
    h.add(day(10, 2000, 1));
    assert_eq!(h.news(&config).len(), 1);
    let quiet = prune_core::storage_watch::Config { alerts: false, ..config };
    assert!(history([day(1, 0, 1), day(2, 500, 1)]).news(&quiet).is_empty());
}
