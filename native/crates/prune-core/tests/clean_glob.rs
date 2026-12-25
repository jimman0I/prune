//! Path expansion, globbing and the file walk Deep Clean's rules run on (3.x
//! `expandPath.js`, the glob and `collectFiles` half of `cleanerActions/delete.js`,
//! `topFiles.js`).

mod denied;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use prune_core::clean::expand::expand_with;
use prune_core::clean::glob::{
    FoundFile, collect_files, path_to_segments, resolve_files, resolve_glob, segment_matches,
};
use prune_core::clean::top_files::{FILE_LIST_LIMIT, TopFile, TopFiles, merge_top_files};

// ------------------------------------------------------------- scratch trees

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("PruneTest-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
    fn path(&self) -> &Path {
        &self.0
    }
    /// Writes `content` at `rel` (forward slashes), making folders; returns its size.
    fn put(&self, rel: &str, content: &str) -> u64 {
        let full = rel.split('/').fold(self.0.clone(), |p, part| p.join(part));
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(&full, content).unwrap();
        content.len() as u64
    }
    fn s(&self, rel: &str) -> String {
        format!(r"{}\{}", self.0.display(), rel.replace('/', "\\"))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn junction(link: &Path, target: &Path) {
    let ok = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "mklink /J failed");
}

fn names(files: &[FoundFile], root: &Path) -> Vec<String> {
    let prefix = format!(r"{}\", root.display());
    let mut v: Vec<String> =
        files.iter().map(|f| f.path.strip_prefix(&prefix).unwrap_or(&f.path).replace('\\', "/")).collect();
    v.sort();
    v
}

fn total(files: &[FoundFile]) -> u64 {
    files.iter().map(|f| f.size_bytes).sum()
}

// ------------------------------------------------------------ expandPath.js

fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: HashMap<String, String> = pairs.iter().map(|(k, v)| (k.to_uppercase(), (*v).to_owned())).collect();
    move |name: &str| map.get(&name.to_uppercase()).cloned()
}

#[test]
fn expands_appdata_localappdata_and_the_windows_folders_in_any_case() {
    let e = env(&[("APPDATA", r"C:\Users\u\AppData\Roaming"), ("LOCALAPPDATA", r"C:\Users\u\AppData\Local")]);
    assert_eq!(expand_with(r"%AppData%\X", &e), r"C:\Users\u\AppData\Roaming\X");
    assert_eq!(expand_with(r"%LOCALAPPDATA%\X", &e), r"C:\Users\u\AppData\Local\X");
}

#[test]
fn expands_tilde_to_the_home_folder() {
    let e = env(&[("USERPROFILE", r"C:\Users\u")]);
    assert_eq!(expand_with("~/Foo", &e), r"C:\Users\u\Foo");
    assert_eq!(expand_with(r"~\Foo\Bar", &e), r"C:\Users\u\Foo\Bar");
    assert_eq!(expand_with("~", &e), r"C:\Users\u");
}

#[test]
fn user_profile_is_the_profile_folder() {
    let e = env(&[("USERPROFILE", r"C:\Users\u")]);
    assert_eq!(expand_with(r"%UserProfile%\AppData\Roaming\Slack", &e), r"C:\Users\u\AppData\Roaming\Slack");
    assert_eq!(expand_with(r"%USERPROFILE%\x", &e), r"C:\Users\u\x");
}

#[test]
fn temp_is_the_temp_folder_and_falls_back_to_tmp() {
    let e = env(&[("TEMP", r"C:\Users\u\AppData\Local\Temp")]);
    assert_eq!(expand_with(r"%Temp%\*.tmp", &e), r"C:\Users\u\AppData\Local\Temp\*.tmp");
    let e = env(&[("TMP", r"D:\tmp")]);
    assert_eq!(expand_with(r"%TEMP%\x", &e), r"D:\tmp\x");
}

#[test]
fn common_app_data_is_program_data() {
    let e = env(&[("ProgramData", r"C:\ProgramData")]);
    assert_eq!(expand_with(r"%CommonAppData%\Vendor", &e), r"C:\ProgramData\Vendor");
    assert_eq!(expand_with(r"%PROGRAMDATA%\Vendor", &e), r"C:\ProgramData\Vendor");
}

#[test]
fn local_app_data_low_is_the_low_folder_beside_local() {
    let e = env(&[("LOCALAPPDATA", r"C:\Users\u\AppData\Local")]);
    assert_eq!(expand_with(r"%LocalAppDataLow%\Sun", &e), r"C:\Users\u\AppData\LocalLow\Sun");
}

#[test]
fn windows_system_is_system32() {
    let e = env(&[("SYSTEMROOT", r"C:\Windows")]);
    assert_eq!(expand_with(r"%WindowsSystem%\x.log", &e), r"C:\Windows\System32\x.log");
}

#[test]
fn windir_and_program_files_still_work_and_each_falls_back_to_the_other() {
    let e = env(&[("WINDIR", r"C:\Windows"), ("ProgramFiles", r"C:\Program Files"), ("ProgramFiles(x86)", r"C:\PF86")]);
    assert_eq!(expand_with(r"%WinDir%\Temp", &e), r"C:\Windows\Temp");
    assert_eq!(expand_with(r"%SYSTEMROOT%\Temp", &e), r"C:\Windows\Temp");
    assert_eq!(expand_with(r"%ProgramFiles%\Foo", &e), r"C:\Program Files\Foo");
    assert_eq!(expand_with(r"%ProgramFiles(x86)%\Foo", &e), r"C:\PF86\Foo");
}

#[test]
fn the_system_drive_is_c_colon_with_no_trailing_separator() {
    assert_eq!(expand_with(r"%SYSTEMDRIVE%\$Recycle.Bin", &env(&[("SystemDrive", "D:")])), r"D:\$Recycle.Bin");
    // No SystemDrive: the first two characters of the system root, else C:.
    assert_eq!(expand_with(r"%SYSTEMDRIVE%\x", &env(&[("SYSTEMROOT", r"E:\Win")])), r"E:\x");
    assert_eq!(expand_with(r"%SYSTEMDRIVE%\x", &env(&[])), r"C:\x");
}

#[test]
fn a_variable_that_is_not_set_expands_to_nothing_so_the_path_matches_nothing_rather_than_something_else() {
    assert_eq!(expand_with(r"%USERPROFILE%\x", &env(&[])), r"\x");
    assert_eq!(expand_with(r"%LOCALAPPDATALOW%\x", &env(&[])), r"\x");
    assert_eq!(expand_with(r"%WINDOWSSYSTEM%\x", &env(&[])), r"\x");
}

#[test]
fn text_with_no_variable_is_untouched() {
    assert_eq!(expand_with(r"C:\Plain\Path", &env(&[])), r"C:\Plain\Path");
    assert_eq!(expand_with(r"%NOTAVARIABLE%\x", &env(&[("NOTAVARIABLE", "y")])), r"%NOTAVARIABLE%\x");
}

// ------------------------------------------------------------- topFiles.js

fn tf(path: &str, size: u64) -> TopFile {
    TopFile { path: path.into(), size_bytes: size }
}

#[test]
fn keeps_the_largest_n_biggest_first() {
    let mut top = TopFiles::new(3);
    for (path, size) in [("a", 5), ("b", 50), ("c", 20), ("d", 1), ("e", 30), ("f", 40)] {
        top.add(path, size);
    }
    assert_eq!(top.to_vec(), vec![tf("b", 50), tf("f", 40), tf("e", 30)]);
}

#[test]
fn never_holds_more_than_the_limit_however_many_it_is_shown() {
    let mut top = TopFiles::new(10);
    for i in 0..100_000u64 {
        top.add(&format!("f{i}"), i);
    }
    let all = top.to_vec();
    assert_eq!(all.len(), 10);
    assert_eq!(all[0].size_bytes, 99_999);
}

#[test]
fn fewer_files_than_the_limit_are_all_kept() {
    let mut top = TopFiles::new(200);
    top.add("only", 7);
    assert_eq!(top.to_vec(), vec![tf("only", 7)]);
}

#[test]
fn a_limit_of_zero_keeps_nothing() {
    let mut top = TopFiles::new(0);
    top.add("a", 5);
    assert!(top.to_vec().is_empty());
}

#[test]
fn defaults_to_the_documented_list_size() {
    assert_eq!(FILE_LIST_LIMIT, 200);
    let mut top = TopFiles::default();
    for i in 0..500u64 {
        top.add(&format!("f{i}"), i);
    }
    assert_eq!(top.to_vec().len(), FILE_LIST_LIMIT);
}

#[test]
fn a_file_no_bigger_than_the_smallest_kept_is_rejected() {
    // 3.x: `else if (sizeBytes > heap[0].sizeBytes)`: equal does not replace.
    let mut top = TopFiles::new(2);
    top.add("a", 10);
    top.add("b", 10);
    top.add("c", 10);
    let names: Vec<String> = top.to_vec().into_iter().map(|f| f.path).collect();
    assert!(names.contains(&"a".to_owned()) && names.contains(&"b".to_owned()) && !names.contains(&"c".to_owned()));
}

#[test]
fn combines_lists_from_several_actions_still_capped_and_biggest_first() {
    let first = [tf("a", 10), tf("b", 1)];
    let second = [tf("c", 5)];
    let merged = merge_top_files(&[Some(&first[..]), Some(&second[..])], 2);
    assert_eq!(merged, vec![tf("a", 10), tf("c", 5)]);
}

#[test]
fn tolerates_a_missing_list() {
    let only = [tf("a", 1)];
    assert_eq!(merge_top_files(&[None, Some(&only[..])], FILE_LIST_LIMIT), vec![tf("a", 1)]);
}

// ------------------------------------------------------------- the glob

#[test]
fn a_path_is_split_on_both_separators_with_empty_parts_dropped() {
    assert_eq!(path_to_segments(r"C:\a//b\\c/"), vec!["C:", "a", "b", "c"]);
    assert!(path_to_segments("").is_empty());
}

#[test]
fn a_segment_wildcard_matches_a_whole_name_case_insensitively() {
    assert!(segment_matches("thumbcache_*.db", "thumbcache_256.db"));
    assert!(segment_matches("thumbcache_*.db", "THUMBCACHE_idx.DB"));
    assert!(!segment_matches("thumbcache_*.db", "thumbcache_256.dbx"), "the whole name must match");
    assert!(!segment_matches("thumbcache_*.db", "xthumbcache_256.db"));
    assert!(segment_matches("*", "anything at all"));
    assert!(segment_matches("*", ""));
    assert!(segment_matches("a*b*c", "aXXbYYc"));
    assert!(segment_matches("Program Files*", "Program Files (x86)"));
    // A dot is a dot, not any character.
    assert!(!segment_matches("a.b", "axb"));
    // Nothing but `*` is special.
    assert!(!segment_matches("a?c", "abc"));
    assert!(segment_matches("a?c", "a?c"));
    assert!(segment_matches("[x]", "[x]"));
}

#[test]
fn a_path_with_no_wildcard_resolves_to_itself_without_listing_anything() {
    let got = resolve_glob("C:", &path_to_segments(r"C:\PruneTest-no-such-folder\x")[1..]);
    assert_eq!(got, vec![r"C:\PruneTest-no-such-folder\x".to_owned()]);
}

#[test]
fn a_wildcard_segment_finds_files_and_folders_alike() {
    let s = Scratch::new("wild");
    s.put("Profiles/abc.default/x.txt", "x");
    s.put("Profiles/def.release/y.txt", "y");
    s.put("Profiles/file.txt", "z");
    let segs = path_to_segments(&s.s("Profiles/*"));
    let mut got = resolve_glob(&segs[0], &segs[1..]);
    got.sort();
    assert_eq!(got.len(), 3);
    assert!(got[0].ends_with(r"Profiles\abc.default"));
}

#[test]
fn a_wildcard_under_a_missing_folder_is_no_match_not_an_error() {
    let s = Scratch::new("missing");
    let segs = path_to_segments(&s.s("nope/*/x"));
    assert!(resolve_glob(&segs[0], &segs[1..]).is_empty());
}

// --------------------------------------------------- the ** segment, resolved

fn files_of(s: &Scratch, pattern: &str) -> Vec<FoundFile> {
    resolve_files(&[s.s(pattern)], &[], false).files
}

#[test]
fn double_star_matches_zero_one_and_many_directory_levels_case_insensitively() {
    let s = Scratch::new("ds");
    let a = s.put("rartest/a.tmp", "aaaa");
    let b = s.put("rartest/sub/b.TMP", "bbbbbb");
    let c = s.put("rartest/sub/deep/c.tmp", "cc");
    s.put("rartest/keep.txt", "zzzzzzzz");
    s.put("rartest/sub/keep.dat", "yyyyyyyy");
    let files = files_of(&s, r"rartest\**\*.tmp");
    assert_eq!(files.len(), 3);
    assert_eq!(total(&files), a + b + c);
}

#[test]
fn double_star_reports_nothing_when_only_non_matching_files_exist() {
    let s = Scratch::new("ds-none");
    s.put("rartest/keep.txt", "zzzz");
    s.put("rartest/sub/keep.dat", "yyyy");
    assert!(files_of(&s, r"rartest\**\*.tmp").is_empty());
}

#[test]
fn a_trailing_double_star_counts_every_file_under_the_folder_exactly_once() {
    let s = Scratch::new("ds-trail");
    let sizes =
        [s.put("rartest/a.txt", "aaaa"), s.put("rartest/sub/b.dat", "bbbbbb"), s.put("rartest/sub/deep/c.tmp", "cc")];
    let files = files_of(&s, r"rartest\**");
    assert_eq!(files.len(), 3);
    assert_eq!(total(&files), sizes.iter().sum::<u64>());
}

#[test]
fn double_star_does_not_follow_a_directory_junction() {
    let s = Scratch::new("ds-junction");
    let outside = Scratch::new("ds-junction-outside");
    outside.put("x.tmp", "xxxx");
    s.put("rartest/a.tmp", "aa");
    junction(&s.path().join("rartest").join("link"), outside.path());
    assert_eq!(files_of(&s, r"rartest\**\*.tmp").len(), 1);
}

#[test]
fn double_star_combines_with_a_star_segment() {
    let s = Scratch::new("ds-star");
    let s1 = s.put("VirtualStore/Program Files/WinRAR/a.tmp", "aaaa");
    let s2 = s.put("VirtualStore/Program Files (x86)/WinRAR/sub/b.tmp", "bb");
    s.put("VirtualStore/Program Files/WinRAR/keep.txt", "zzzz");
    let files = files_of(&s, r"VirtualStore\Program Files*\WinRAR\**\*.tmp");
    assert_eq!(files.len(), 2);
    assert_eq!(total(&files), s1 + s2);
}

#[test]
fn never_counts_a_file_twice_when_a_matched_directory_is_also_descended_into() {
    let s = Scratch::new("ds-dup");
    let size = s.put("dup/odd.tmp/inner/x.tmp", "xxxxx");
    // `odd.tmp` is a folder that matches `*.tmp` (taken whole) and is also descended into.
    let files = files_of(&s, r"dup\**\*.tmp");
    assert_eq!(files.len(), 1);
    assert_eq!(total(&files), size);
}

#[test]
fn consecutive_double_stars_are_one() {
    let s = Scratch::new("ds-twice");
    s.put("dup/a.tmp", "a");
    s.put("dup/sub/b.tmp", "bb");
    s.put("dup/sub/deep/c.tmp", "ccc");
    s.put("dup/sub/keep.txt", "k");
    let files = files_of(&s, r"dup\**\**\*.tmp");
    assert_eq!(files.len(), 3);
    assert_eq!(total(&files), 6);
}

#[test]
fn a_double_star_under_a_missing_folder_matches_nothing_and_does_not_fail() {
    let s = Scratch::new("ds-missing");
    let found = resolve_files(&[s.s(r"nonexistent\**\*.tmp")], &[], false);
    assert!(found.files.is_empty() && found.denied.is_empty());
}

#[test]
fn a_path_with_no_drive_matches_nothing_whatever_the_working_folder_holds() {
    // 3.x treats the first segment as a "drive" without checking, so `\src` (what
    // `%USERPROFILE%\src` becomes when that variable is not set) was read relative
    // to the process's working folder. The tests run in this crate's folder, which
    // has a `src`.
    assert!(std::path::Path::new("src").is_dir(), "the test's own premise");
    for path in [r"\src", r"src", r"src\**", r"\src\lib.rs"] {
        let found = resolve_files(&[path.to_owned()], &[], false);
        assert!(found.files.is_empty() && found.denied.is_empty(), "{path} matched something");
    }
}

#[test]
fn a_unc_path_matches_nothing() {
    // 3.x splits `\\server\share\x` into `server`, `share`, `x` and so looks for a
    // relative path under the working folder; no rule names a share, and matching
    // nothing is the safe reading.
    let found = resolve_files(&[r"\\PruneTest-server\share\x\*".to_owned()], &[], false);
    assert!(found.files.is_empty() && found.denied.is_empty());
}

// ------------------------------------------------------ collectFiles

fn collect(target: &str, exclude: Option<&HashSet<String>>, files_only: bool) -> (Vec<FoundFile>, Vec<String>) {
    let mut files = Vec::new();
    let mut denied = Vec::new();
    collect_files(target, &mut |f| files.push(f), &mut denied, exclude, files_only);
    (files, denied)
}

#[test]
fn a_file_target_is_the_one_result_with_its_size_and_modified_time() {
    let s = Scratch::new("one-file");
    let size = s.put("a.log", "hello");
    let (files, denied) = collect(&s.s("a.log"), None, false);
    assert!(denied.is_empty());
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].size_bytes, size);
    // Written a moment ago, in milliseconds since 1970.
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    assert!(files[0].mtime_ms <= now + 2000 && now - files[0].mtime_ms < 120_000, "{}", files[0].mtime_ms);
}

#[test]
fn a_folder_target_gives_every_file_inside_recursively() {
    let s = Scratch::new("tree");
    s.put("t/a.txt", "a");
    s.put("t/sub/b.txt", "bb");
    s.put("t/sub/deep/c.txt", "ccc");
    let (files, _) = collect(&s.s("t"), None, false);
    assert_eq!(names(&files, s.path()), ["t/a.txt", "t/sub/b.txt", "t/sub/deep/c.txt"]);
}

#[test]
fn a_missing_path_gives_nothing_and_is_not_denied() {
    let s = Scratch::new("gone");
    let (files, denied) = collect(&s.s("never-made"), None, false);
    assert!(files.is_empty() && denied.is_empty());
}

#[test]
fn an_excluded_name_is_skipped_by_basename_case_insensitively_and_never_listed() {
    let s = Scratch::new("exclude");
    s.put("t/keep.me", "k");
    s.put("t/take.me", "t");
    s.put("t/sub/KEEP.ME", "k");
    s.put("t/Pinned/inside.txt", "p");
    let exclude: HashSet<String> = ["keep.me".to_owned(), "pinned".to_owned()].into();
    let (files, _) = collect(&s.s("t"), Some(&exclude), false);
    assert_eq!(names(&files, s.path()), ["t/take.me"], "a file and a whole folder by name");
}

#[test]
fn files_only_takes_files_and_does_not_walk_a_matching_folder() {
    let s = Scratch::new("files-only");
    s.put("t/a.tmp", "a");
    s.put("t/sub/b.tmp", "b");
    // A folder target is not walked at all: the rule named a file, not a tree.
    let (files, _) = collect(&s.s("t"), None, true);
    assert!(files.is_empty());
    // A file target still counts.
    let (files, _) = collect(&s.s("t/a.tmp"), None, true);
    assert_eq!(files.len(), 1);
}

#[test]
fn a_link_inside_a_walk_is_never_entered() {
    let s = Scratch::new("inner-link");
    let outside = Scratch::new("inner-link-outside");
    outside.put("x.txt", "xxxx");
    s.put("t/a.txt", "a");
    junction(&s.path().join("t").join("link"), outside.path());
    let (files, _) = collect(&s.s("t"), None, false);
    assert_eq!(names(&files, s.path()), ["t/a.txt"]);
}

#[test]
fn a_matched_path_that_is_itself_a_junction_is_entered() {
    // 3.x stats the matched path (which follows a link) and only the entries
    // below it are links-not-followed. It is what makes a Temp folder that has
    // been redirected to another drive with a junction cleanable at all.
    let s = Scratch::new("root-link");
    let target = Scratch::new("root-link-target");
    target.put("x.txt", "xxxx");
    junction(&s.path().join("redirected"), target.path());
    let (files, _) = collect(&s.s("redirected"), None, false);
    assert_eq!(files.len(), 1);
}

/// A folder the current user is denied listing, to stand in for Prefetch.
struct Denied(PathBuf);

impl Denied {
    fn new(dir: &Path) -> Denied {
        denied::by_permissions_alone();
        let user = String::from_utf8(std::process::Command::new("whoami").output().unwrap().stdout).unwrap();
        let ok = std::process::Command::new("icacls")
            .arg(dir)
            .args(["/deny", &format!("{}:(RD)", user.trim())])
            .output()
            .unwrap()
            .status
            .success();
        assert!(ok, "icacls /deny failed");
        Denied(dir.to_owned())
    }
}

impl Drop for Denied {
    fn drop(&mut self) {
        let user = String::from_utf8(std::process::Command::new("whoami").output().unwrap().stdout).unwrap();
        let _ = std::process::Command::new("icacls").arg(&self.0).args(["/remove:d", user.trim()]).output();
    }
}

#[test]
fn a_folder_that_refuses_to_be_listed_is_denied_not_empty() {
    let s = Scratch::new("denied");
    s.put("locked/a.txt", "a");
    let _guard = Denied::new(&s.path().join("locked"));
    let (files, denied) = collect(&s.s("locked"), None, false);
    assert!(files.is_empty());
    assert_eq!(denied.len(), 1, "an unlistable folder is reported, not read as 0 bytes");
    assert!(denied[0].ends_with("locked"));
}

#[test]
fn a_denied_folder_inside_a_walk_is_reported_and_the_rest_still_listed() {
    let s = Scratch::new("denied-inner");
    s.put("t/ok.txt", "ok");
    s.put("t/locked/a.txt", "a");
    let _guard = Denied::new(&s.path().join("t").join("locked"));
    let (files, denied) = collect(&s.s("t"), None, false);
    assert_eq!(names(&files, s.path()), ["t/ok.txt"]);
    assert_eq!(denied.len(), 1);
}

#[test]
fn the_same_denied_folder_reached_twice_is_reported_once() {
    let s = Scratch::new("denied-twice");
    s.put("locked/a.txt", "a");
    let _guard = Denied::new(&s.path().join("locked"));
    // `locked` matched by two patterns that both reach it.
    let found = resolve_files(&[s.s("locked"), s.s("LOCKED")], &[], false);
    assert_eq!(found.denied.len(), 1);
}

#[test]
fn files_reached_by_two_paths_are_listed_once_whatever_the_case() {
    let s = Scratch::new("dedupe");
    s.put("t/a.txt", "a");
    let found = resolve_files(&[s.s("t"), s.s("T"), s.s("t/a.txt")], &[], false);
    assert_eq!(found.files.len(), 1);
}
