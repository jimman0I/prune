//! The storage report: what goes in it, and what a shared copy gives away. It
//! reads only a folder made for the test.
use std::collections::BTreeMap;

use prune_core::clean::cancel::Cancel;
use prune_core::clean::scheduler::Found;
use prune_core::disk::exclude::Exclusions;
use prune_core::storage_report::{Page, Section, gather, hide_name, html, text};
use prune_core::storage_watch::{FolderSize, History, Sample};

fn found(id: &str, recommended: bool, ask: bool, size: u64) -> Found {
    let (id, size_bytes) = (id.to_owned(), Some(size));
    Found { id, recommended, confirm_every_time: ask, present: true, size_bytes }
}

fn day(day: i64, sizes: &[(&str, u64)]) -> Sample {
    let folders = sizes.iter().map(|(f, s)| ((*f).to_owned(), FolderSize { size: *s, parts: BTreeMap::new() }));
    Sample { day, drives: BTreeMap::new(), folders: folders.collect() }
}

#[test]
fn a_shared_path_does_not_name_the_person() {
    let home = Some("C:\\Users\\Alex");
    assert_eq!(hide_name("c:\\users\\alex\\Videos", home), "%USERPROFILE%\\Videos");
    assert_eq!(hide_name("D:\\Backups\\ALEX\\old", home), "D:\\Backups\\***\\old");
    assert_eq!(hide_name("C:\\Users\\Alexandra\\x", home), "C:\\Users\\Alexandra\\x");
    assert_eq!(hide_name("C:\\Windows", None), "C:\\Windows");
}

#[test]
fn the_saved_page_and_the_text_hold_the_same_lines() {
    let page = Page {
        title: "Report".into(),
        sections: vec![Section { title: "Big <ones>".into(), rows: vec!["C:\\a & \"b\" — 2 GB".into()] }],
    };
    let out = html(&page);
    assert!(out.starts_with("<!DOCTYPE html>") && out.contains("charset=\"utf-8\""));
    assert!(out.contains("Big &lt;ones&gt;") && out.contains("C:\\a &amp; &quot;b&quot; — 2 GB"), "{out}");
    // It is one file: nothing is fetched and nothing runs.
    assert!(!out.contains("http") && !out.contains("<script"));
    assert_eq!(text(&page), "Report\r\n\r\nBig <ones>\r\n  C:\\a & \"b\" — 2 GB\r\n");
}

#[test]
fn it_holds_the_biggest_folders_what_grew_and_what_is_safe_to_clear() {
    let dir = std::env::temp_dir().join(format!("prune-report-{}", std::process::id()));
    for (name, bytes) in [("big", 300_000), ("small", 10_000)] {
        std::fs::create_dir_all(dir.join(name)).unwrap();
        std::fs::write(dir.join(name).join("f.bin"), vec![0u8; bytes]).unwrap();
    }
    let root = dir.to_string_lossy().into_owned();
    let history = History {
        samples: vec![day(100, &[("X:/a", 10), ("X:/b", 50)]), day(103, &[("X:/a", 40), ("X:/b", 20)])],
        ..History::default()
    };
    let safe = [
        found("temp", true, false, 500),
        found("cache", true, false, 0),
        found("history", false, false, 900),
        found("bin", true, true, 900),
    ];
    let report = gather(&root, &Exclusions::default(), &Cancel::never(), &history, &safe).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let names: Vec<&str> = report.biggest.iter().map(|(p, _)| p.rsplit('\\').next().unwrap()).collect();
    assert_eq!(names, ["big", "small"]);
    assert_eq!(report.since, Some(100));
    // Only what grew.
    assert_eq!(report.grew, [("X:/a".to_owned(), 10, 40)]);
    // Only what a clean would tick by itself, and only what holds something.
    assert_eq!((report.safe_bytes, report.safe_places), (500, 1));
}
