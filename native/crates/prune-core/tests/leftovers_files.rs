//! Leftover files: `leftoverWalk.test.js`, the file cases of
//! `leftoverScan.modes.test.js`, and the Moderate search's roots.
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use prune_core::leftovers::files::{
    scan_anchor_files, scan_files, scan_files_advanced, search_roots, with_anchor_files,
};
use prune_core::leftovers::model::{FileItem, Group};
use prune_core::leftovers::modes::FileRoot;
use prune_core::leftovers::walk::{WalkLimits, walk_for_leftovers};
use prune_core::programs::protection::Env;
use prune_core::programs::walk::measure_directory;

struct Base(PathBuf);
impl Drop for Base {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn base(tag: &str) -> Base {
    static N: AtomicU64 = AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!(
        "PruneTest-files-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    Base(p)
}
fn dir(b: &Base, parts: &[&str]) -> String {
    let mut p = b.0.clone();
    for part in parts {
        p.push(part);
    }
    fs::create_dir_all(&p).unwrap();
    p.display().to_string()
}
fn file(b: &Base, parts: &[&str], bytes: usize) -> String {
    let mut p = b.0.clone();
    for part in parts {
        p.push(part);
    }
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, vec![0u8; bytes]).unwrap();
    p.display().to_string()
}
fn at(b: &Base, parts: &[&str]) -> String {
    let mut p = b.0.clone();
    for part in parts {
        p.push(part);
    }
    p.display().to_string()
}
fn root(path: String, depth: u32) -> FileRoot {
    FileRoot { path, depth, shortcuts: false, user_data: false }
}
fn contains(word: &'static str) -> impl Fn(&str, &str, bool) -> bool {
    move |name: &str, _: &str, _: bool| name.to_lowercase().contains(word)
}
fn never(_: &str) -> bool {
    false
}
fn paths(items: &[FileItem]) -> Vec<String> {
    let mut v: Vec<String> = items.iter().map(|i| i.path.clone()).collect();
    v.sort();
    v
}

// ------------------------------------------------------ measure_directory

#[test]
fn adds_up_every_file_below_a_folder() {
    let b = base("m");
    file(&b, &["m", "a.bin"], 10);
    file(&b, &["m", "sub", "b.bin"], 32);
    assert_eq!(measure_directory(&at(&b, &["m"]), 200_000, Duration::from_secs(8)), 42);
}

#[test]
fn is_zero_for_a_path_that_is_not_there() {
    let b = base("m0");
    assert_eq!(measure_directory(&at(&b, &["missing"]), 200_000, Duration::from_secs(8)), 0);
}

#[test]
fn stops_counting_at_its_entry_budget_instead_of_walking_a_huge_tree() {
    let b = base("mbig");
    for i in 0..6 {
        file(&b, &["big", &format!("f{i}.bin")], 10);
    }
    assert!(measure_directory(&at(&b, &["big"]), 3, Duration::from_secs(8)) < 60);
}

// ---------------------------------------------------- walk_for_leftovers

fn limits() -> WalkLimits {
    WalkLimits::default()
}

#[test]
fn finds_a_matching_folder_several_levels_down() {
    let b = base("w1");
    let deep = dir(&b, &["root", "Vendor", "Suite", "Acme Tool"]);
    let out = walk_for_leftovers(&[root(at(&b, &["root"]), 3)], &contains("acme"), &never, &limits());
    assert_eq!(out.matches.iter().map(|m| m.path.clone()).collect::<Vec<_>>(), vec![deep]);
}

#[test]
fn does_not_look_deeper_than_the_root_is_allowed_to() {
    let b = base("w2");
    dir(&b, &["root", "a", "b", "c", "Acme Deep"]);
    let out = walk_for_leftovers(&[root(at(&b, &["root"]), 2)], &contains("acme"), &never, &limits());
    assert!(out.matches.is_empty());
}

#[test]
fn reports_a_matching_folder_once_and_does_not_descend_into_it() {
    let b = base("w3");
    dir(&b, &["root", "Acme", "Acme Cache"]);
    let out = walk_for_leftovers(&[root(at(&b, &["root"]), 3)], &contains("acme"), &never, &limits());
    assert_eq!(out.matches.iter().map(|m| m.path.clone()).collect::<Vec<_>>(), vec![at(&b, &["root", "Acme"])]);
}

#[test]
fn matches_files_only_in_roots_that_ask_for_shortcuts_and_only_lnk_url() {
    let b = base("w4");
    let lnk = file(&b, &["start", "Acme.lnk"], 1);
    file(&b, &["start", "Acme notes.txt"], 1);
    file(&b, &["plain", "Acme.lnk"], 1);
    let roots = [FileRoot { shortcuts: true, ..root(at(&b, &["start"]), 2) }, root(at(&b, &["plain"]), 2)];
    let out = walk_for_leftovers(&roots, &contains("acme"), &never, &limits());
    assert_eq!(out.matches.iter().map(|m| m.path.clone()).collect::<Vec<_>>(), vec![lnk]);
    assert!(!out.matches[0].is_directory);
}

#[test]
fn skips_a_root_that_does_not_exist() {
    let b = base("w5");
    let out = walk_for_leftovers(&[root(at(&b, &["nope"]), 2)], &|_, _, _| true, &never, &limits());
    assert!(out.matches.is_empty());
}

#[test]
fn never_descends_into_a_directory_the_caller_says_to_skip() {
    let b = base("w6");
    dir(&b, &["root", "WindowsApps", "Acme"]);
    dir(&b, &["root", "Other", "Acme"]);
    let skip = |name: &str| name.eq_ignore_ascii_case("windowsapps");
    let out = walk_for_leftovers(&[root(at(&b, &["root"]), 3)], &contains("acme"), &skip, &limits());
    assert_eq!(
        out.matches.iter().map(|m| m.path.clone()).collect::<Vec<_>>(),
        vec![at(&b, &["root", "Other", "Acme"])]
    );
}

static FAKE_MS: AtomicU64 = AtomicU64::new(0);
fn fake_clock() -> u64 {
    FAKE_MS.fetch_add(100, Ordering::Relaxed) + 100
}

#[test]
fn stops_at_its_time_budget_and_says_the_result_is_partial() {
    let b = base("w7");
    dir(&b, &["root", "a", "b"]);
    let l = WalkLimits { budget_ms: 10, now: fake_clock, ..WalkLimits::default() };
    let out = walk_for_leftovers(&[root(at(&b, &["root"]), 3)], &|_, _, _| false, &never, &l);
    assert!(out.truncated);
}

#[test]
fn stops_at_its_entry_budget_and_says_the_result_is_partial() {
    let b = base("w8");
    for i in 0..5 {
        dir(&b, &["root", &format!("d{i}")]);
    }
    let l = WalkLimits { max_entries: 3, ..WalkLimits::default() };
    let out = walk_for_leftovers(&[root(at(&b, &["root"]), 3)], &|_, _, _| false, &never, &l);
    assert!(out.truncated);
    assert!(out.visited <= 3);
}

#[cfg(windows)]
#[test]
fn junction_is_not_followed() {
    let b = base("junction");
    let target = dir(&b, &["target", "Acme Inside"]);
    file(&b, &["target", "Acme Inside", "big.bin"], 5000);
    let root_dir = dir(&b, &["root"]);
    let link = format!(r"{root_dir}\Acme Link");
    let cmd = prune_core::system::system_program("cmd.exe").unwrap();
    let ok =
        std::process::Command::new(cmd).args(["/c", "mklink", "/J", &link, &target]).output().unwrap().status.success();
    assert!(ok, "mklink /J failed");
    let out = walk_for_leftovers(&[root(root_dir.clone(), 3)], &contains("acme"), &never, &limits());
    assert!(out.matches.is_empty(), "a junction is neither matched nor entered: {:?}", out.matches);
}

// ---------------------------------------------------------- file search

#[test]
fn search_roots_are_3x_roots_in_order() {
    let env = Env {
        program_files: Some(r"C:\Program Files".into()),
        program_files_x86: Some(r"C:\Program Files (x86)".into()),
        app_data: Some(r"C:\Users\me\AppData\Roaming".into()),
        local_app_data: Some(r"C:\Users\me\AppData\Local".into()),
        program_data: Some(r"C:\ProgramData".into()),
        ..Env::default()
    };
    assert_eq!(
        search_roots(&env),
        vec![
            r"C:\Program Files",
            r"C:\Program Files (x86)",
            r"C:\Users\me\AppData\Roaming",
            r"C:\Users\me\AppData\Local",
            r"C:\Users\me\AppData\Local\Programs",
            r"C:\ProgramData",
            r"C:\Users\me\AppData\Roaming\Microsoft\Windows\Start Menu\Programs",
        ]
    );
}

#[test]
fn moderate_search_looks_one_level_down_by_name_or_publisher() {
    let b = base("mod");
    let acme = dir(&b, &["r1", "Acme"]);
    file(&b, &["r1", "Acme", "x", "data.bin"], 100);
    let vendor = dir(&b, &["r2", "Old Inc Tools"]);
    dir(&b, &["r1", "Other", "Acme Deeper"]);
    dir(&b, &["r1", "NotAcme"]);
    let roots = vec![at(&b, &["r1"]), at(&b, &["r2"]), at(&b, &["missing"])];
    let found = scan_files("Acme", "Old Inc", &roots);
    assert!(found.ok);
    assert_eq!(paths(&found.items), {
        let mut v = vec![acme.clone(), vendor];
        v.sort();
        v
    });
    assert_eq!(found.items.iter().find(|i| i.path == acme).unwrap().size_bytes, 100);
}

#[cfg(windows)]
#[test]
fn moderate_search_skips_hidden_folders_as_get_childitem_does() {
    let b = base("hidden");
    let hidden = dir(&b, &["r", "Acme Hidden"]);
    let attrib = prune_core::system::system_program("attrib.exe").unwrap();
    assert!(std::process::Command::new(attrib).args(["+h", &hidden]).status().unwrap().success());
    let shown = dir(&b, &["r", "Acme"]);
    let found = scan_files("Acme", "", &[at(&b, &["r"])]);
    assert_eq!(paths(&found.items), vec![shown]);
}

#[test]
fn moderate_search_with_nothing_to_search_on_finds_nothing() {
    let b = base("none");
    dir(&b, &["r", "Anything"]);
    let found = scan_files("", "", &[at(&b, &["r"])]);
    assert!(found.ok && found.items.is_empty());
}

#[test]
fn advanced_searches_recursively_by_name_and_by_a_distinctive_word() {
    let b = base("adv");
    let by_name = dir(&b, &["roots", "Vendor", "Acme Photo Zephyr"]);
    file(&b, &["roots", "Vendor", "Acme Photo Zephyr", "data.bin"], 100);
    let by_word = dir(&b, &["roots", "Suite", "Sub", "Zephyr Cache"]);
    file(&b, &["roots", "Suite", "Sub", "Zephyr Cache", "data.bin"], 100);
    dir(&b, &["roots", "Unrelated", "Thing"]);
    let tokens = prune_core::programs::unregistered::product_tokens(&["Acme Photo Zephyr"]);
    let env = Env::default();
    let found = scan_files_advanced("Acme Photo Zephyr", "", &tokens, &[root(at(&b, &["roots"]), 3)], &limits(), &env);
    let mut want = vec![by_name, by_word];
    want.sort();
    assert_eq!(paths(&found.items), want);
    assert!(found.items.iter().all(|i| i.size_bytes == 100));
}

#[test]
fn advanced_marks_matches_under_a_user_data_root() {
    let b = base("udata");
    dir(&b, &["docs", "Acme Saves"]);
    let r = FileRoot { user_data: true, ..root(at(&b, &["docs"]), 1) };
    let found = scan_files_advanced("Acme", "", &[], &[r], &limits(), &Env::default());
    assert_eq!(found.items.len(), 1);
    assert!(found.items[0].user_data);
}

#[test]
fn advanced_says_so_when_the_walk_ran_out_of_budget() {
    let b = base("advbudget");
    for i in 0..4 {
        dir(&b, &["roots", &format!("d{i}")]);
    }
    let l = WalkLimits { max_entries: 2, ..WalkLimits::default() };
    let found = scan_files_advanced("Acme", "", &[], &[root(at(&b, &["roots"]), 2)], &l, &Env::default());
    assert!(found.truncated);
}

#[test]
fn anchor_files_are_sized() {
    let b = base("anchor");
    let own = dir(&b, &["Games", "Acme"]);
    file(&b, &["Games", "Acme", "data.bin"], 100);
    let g = scan_anchor_files(std::slice::from_ref(&own));
    assert!(g.ok);
    assert_eq!(g.items, vec![FileItem { path: own, size_bytes: 100, ..FileItem::default() }]);
}

#[test]
fn match_inside_anchor_is_dropped() {
    let b = base("inside");
    let own = dir(&b, &["Apps", "Acme"]);
    let inside = dir(&b, &["Apps", "Acme", "Acme Cache"]);
    let elsewhere = dir(&b, &["Data", "Acme"]);
    let found: Group<FileItem> = Group::of(vec![
        FileItem { path: inside, ..FileItem::default() },
        FileItem { path: elsewhere.clone(), ..FileItem::default() },
    ]);
    let merged = with_anchor_files(found, std::slice::from_ref(&own));
    assert_eq!(merged.items.iter().map(|i| i.path.clone()).collect::<Vec<_>>(), vec![own, elsewhere]);
    let failed: Group<FileItem> = Group::failed();
    assert!(!with_anchor_files(failed, &[at(&b, &["Apps", "Acme"])]).ok);
    let _ = Path::new("");
}
