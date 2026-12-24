//! Shred files and folders, the tool (`services/shredTool.test.js`,
//! `routes/shred.test.js`, `routes/shred.stats.test.js`, and the parts of
//! `lib/shredFile.test.js` about stopping, refusing and progress).
//!
//! What the guard protects is always a throwaway folder here, never the real
//! Windows folder or a real drive: were the guard broken, a test that asked for
//! those to be shredded would shred them.
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use prune_core::clean::cancel::Cancel;
use prune_core::clean::guards::CleanGuards;
use prune_core::clean::jobs::{self, ShredEvent};
use prune_core::clean::path_guard::PathGuard;
use prune_core::clean::shred_tool::{
    ENTRY_LIMIT, LIST_CAP, MAX_PATHS, ShredPreview, ShredReport, preview_with, refusal, shred, validate,
};
use prune_core::removal::shred::{ShredWatch, Stage, shred_paths_with};

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
impl Dir {
    fn new(tag: &str) -> Dir {
        static N: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "PruneTest-shredtool-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        // In Windows' own spelling, so a path a test expects is the path it gets.
        let real = fs::canonicalize(&p).unwrap().to_string_lossy().trim_start_matches(r"\\?\").to_owned();
        Dir(PathBuf::from(real))
    }
    fn p(&self, rel: &str) -> String {
        self.0.join(rel).display().to_string()
    }
    fn write(&self, rel: &str, text: &str) -> String {
        let path = self.0.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path.display().to_string()
    }
    fn exists(&self, rel: &str) -> bool {
        self.0.join(rel).exists()
    }
    /// "Windows" and "every profile" are folders in here.
    fn places(&self) -> PathGuard {
        PathGuard {
            system_root: self.p("Windows"),
            program_files: self.p("Program Files"),
            program_files_x86: self.p("Program Files (x86)"),
            users_root: self.p("Users"),
            quarantine_root: self.p(r"Users\me\AppData\Local\Prune\q"),
        }
    }
    fn preview(&self, paths: &[String], guards: &CleanGuards) -> ShredPreview {
        preview_with(paths, guards, &self.places(), ENTRY_LIMIT).unwrap()
    }
    fn shred(&self, paths: &[String], guards: &CleanGuards) -> ShredReport {
        shred(paths, 1, guards, &self.places(), &Cancel::never(), &mut |_| {}).unwrap()
    }
}

fn none() -> CleanGuards {
    CleanGuards::default()
}

fn junction(link: &str, target: &str) {
    let cmd = prune_core::system::system_program("cmd.exe").unwrap();
    let made = std::process::Command::new(cmd).args(["/c", "mklink", "/J", link, target]).output().unwrap();
    assert!(made.status.success(), "{made:?}");
}

// -------------------------------------------------------------------- refusal

#[test]
fn refuses_windows_drives_profiles_and_anything_that_is_not_a_plain_full_path() {
    let places = PathGuard::for_tests();
    for (path, says) in [
        (r"C:\Windows", "Windows"),
        (r"C:\", "whole drive"),
        (r"C:\Users", "every user account"),
        (r"C:\Users\someone", "whole user profile"),
        (r"C:\Program Files\App", "uninstalling"),
        (r"relative\file.txt", "full path"),
        (r"C:\Users\me\..\..\Windows", "climb"),
        ("", "not a path"),
        (r"C:\Users\jim\AppData\Local\Prune\quarantine\x", "quarantine"),
    ] {
        let why = refusal(path, &none(), &places);
        assert!(why.is_some_and(|w| w.contains(says)), "{path}: {why:?}");
    }
}

#[test]
fn refuses_what_the_cleaner_may_never_take() {
    let places = PathGuard::for_tests();
    for path in [r"D:\Data\System Volume Information\x.dat", r"D:\AV\Quarantine\sample.bin"] {
        assert!(refusal(path, &none(), &places).is_some_and(|w| w.contains("protected")), "{path}");
    }
}

#[test]
fn refuses_the_persons_own_excluded_folders_and_file_types() {
    let places = PathGuard::for_tests();
    let guards = CleanGuards {
        exclude_folders: vec![r"D:\Keep".into()],
        exclude_extensions: vec![".psd".into()],
        ..CleanGuards::default()
    };
    assert!(refusal(r"D:\Keep\notes.txt", &guards, &places).unwrap().contains("excluded folder"));
    assert!(refusal(r"D:\Other\art.psd", &guards, &places).unwrap().contains("excluded file type"));
    assert_eq!(refusal(r"D:\KeepNot\notes.txt", &guards, &places), None);
    assert_eq!(refusal(r"D:\Stuff\old.log", &none(), &places), None);
}

#[test]
fn input_that_is_not_a_list_of_paths_is_refused_and_repeats_are_dropped() {
    assert!(validate(&[]).unwrap_err().contains("at least one"));
    assert!(validate(&[String::new()]).unwrap_err().contains("text"));
    assert!(validate(&vec![r"C:\a".to_owned(); MAX_PATHS + 1]).unwrap_err().contains("at most"));
    assert_eq!(validate(&[r"C:\a".into(), r"c:\A".into(), r"C:\b".into()]).unwrap(), [r"C:\a", r"C:\b"]);
}

// -------------------------------------------------------------------- preview

#[test]
fn a_preview_counts_files_and_bytes_and_touches_nothing() {
    let d = Dir::new("count");
    d.write(r"tree\a.txt", "aaaa");
    d.write(r"tree\deep\b.txt", "bb");
    let loose = d.write("loose.txt", "c");
    let seen = d.preview(&[d.p("tree"), loose], &none());
    assert_eq!((seen.files, seen.bytes, seen.refused.count, seen.truncated), (3, 7, 0, false));
    assert!(d.exists(r"tree\deep\b.txt") && d.exists("loose.txt"));
}

#[test]
fn a_protected_path_is_listed_with_its_reason_and_never_counted() {
    let d = Dir::new("refused");
    d.write(r"Windows\system.dll", "windows");
    let ok = d.write("ok.txt", "ok");
    let seen = d.preview(&[d.p("Windows"), ok], &none());
    assert_eq!((seen.files, seen.bytes), (1, 2));
    assert_eq!(seen.refused.items[0].path, d.p("Windows"));
    assert!(seen.refused.items[0].reason.contains("Windows"));
}

#[test]
fn a_protected_folder_inside_a_chosen_one_is_left_out() {
    let d = Dir::new("inner");
    d.write(r"proj\keep.txt", "kk");
    d.write(r"proj\Quarantine\sample.bin", "sample");
    let seen = d.preview(&[d.p("proj")], &none());
    assert_eq!(seen.files, 1);
    assert_eq!(seen.refused.items.iter().map(|h| h.path.clone()).collect::<Vec<_>>(), [d.p(r"proj\Quarantine")]);
}

#[test]
fn a_path_that_does_not_exist_is_reported() {
    let d = Dir::new("missing");
    let seen = d.preview(&[d.p("nope.txt")], &none());
    assert_eq!((seen.files, seen.refused.count), (0, 1));
    assert_eq!(seen.refused.items[0].reason, "It does not exist.");
}

#[test]
fn counting_stops_at_its_limit_and_says_so() {
    let d = Dir::new("limit");
    for i in 0..5 {
        d.write(&format!(r"many\f{i}.txt"), "x");
    }
    let seen = preview_with(&[d.p("many")], &none(), &d.places(), 3).unwrap();
    assert!(seen.truncated && seen.files <= 3, "{seen:?}");
}

#[test]
fn a_long_list_is_cut_and_its_count_is_exact() {
    let d = Dir::new("cap");
    let over = LIST_CAP + 7;
    for i in 0..over {
        d.write(&format!(r"art\{i}.psd"), "x");
    }
    let guards = CleanGuards { exclude_extensions: vec![".psd".into()], ..CleanGuards::default() };
    let seen = d.preview(&[d.p("art")], &guards);
    assert_eq!((seen.refused.items.len(), seen.refused.count), (LIST_CAP, over));
}

// ------------------------------------------------- where a path really leads

#[cfg(windows)]
#[test]
fn a_protected_folder_reached_through_a_link_is_still_protected() {
    let d = Dir::new("link");
    d.write(r"Windows\Fonts\arial.ttf", "font");
    fs::create_dir_all(d.0.join("way")).unwrap();
    junction(&d.p(r"way\in"), &d.p("Windows"));

    let through = d.p(r"way\in\Fonts");
    assert_eq!(refusal(&through, &none(), &d.places()), None, "by its text alone it looks harmless");
    let seen = d.preview(std::slice::from_ref(&through), &none());
    assert_eq!((seen.files, seen.refused.count), (0, 1), "{seen:?}");
    assert_eq!(seen.refused.items[0].path, d.p(r"Windows\Fonts"), "named by where it is");

    let done = d.shred(&[through], &none());
    assert_eq!((done.files, done.held.count), (0, 1));
    assert!(d.exists(r"Windows\Fonts\arial.ttf"));
}

#[cfg(windows)]
#[test]
fn a_link_that_was_chosen_is_removed_and_what_it_points_at_is_not() {
    let d = Dir::new("chosen-link");
    d.write(r"Windows\notepad.exe", "notepad");
    junction(&d.p("shortcut"), &d.p("Windows"));
    let seen = d.preview(&[d.p("shortcut")], &none());
    assert_eq!((seen.files, seen.bytes, seen.refused.count), (1, 0, 0));
    let done = d.shred(&[d.p("shortcut")], &none());
    assert_eq!((done.files, done.bytes), (1, 0));
    assert!(fs::symlink_metadata(d.p("shortcut")).is_err(), "the link is gone");
    assert!(d.exists(r"Windows\notepad.exe"));
}

#[test]
fn one_file_named_two_ways_is_one_file() {
    let d = Dir::new("twice");
    let file = d.write(r"a\b.txt", "bb");
    let seen = d.preview(&[file.clone(), file.replace('\\', "/")], &none());
    // The second spelling is the same place, so it is the same target.
    assert_eq!(seen.files, 1, "{seen:?}");
}

// ---------------------------------------------------------------------- shred

#[test]
fn shreds_files_and_folders_and_reports_the_bytes() {
    let d = Dir::new("shred");
    d.write(r"tree\a.txt", "aaaa");
    let loose = d.write("loose.txt", "cc");
    let done = d.shred(&[d.p("tree"), loose], &none());
    assert_eq!((done.files, done.bytes, done.stopped), (2, 6, false));
    assert_eq!((done.failed.count, done.held.count), (0, 0));
    assert!(!d.exists("tree") && !d.exists("loose.txt"));
}

#[test]
fn never_touches_a_protected_path_and_keeps_the_folder_that_holds_it() {
    let d = Dir::new("keeps");
    d.write(r"proj\junk.txt", "j");
    d.write(r"proj\Quarantine\sample.bin", "sample");
    d.write(r"Windows\system.dll", "windows");
    let done = d.shred(&[d.p("proj"), d.p("Windows")], &none());
    assert!(!d.exists(r"proj\junk.txt"));
    assert!(d.exists(r"proj\Quarantine\sample.bin") && d.exists(r"Windows\system.dll"));
    assert_eq!((done.files, done.held.count, done.failed.count), (1, 2, 0));
    assert_eq!(done.held.items[0].path, d.p(r"proj\Quarantine"));
}

#[test]
fn honours_the_persons_exclusions() {
    let d = Dir::new("excluded");
    d.write(r"keep\important.txt", "i");
    let drop = d.write("drop.txt", "d");
    let guards = CleanGuards { exclude_folders: vec![d.p("keep")], ..CleanGuards::default() };
    let done = d.shred(&[d.p("keep"), drop], &guards);
    assert!(d.exists(r"keep\important.txt") && !d.exists("drop.txt"));
    assert_eq!(done.held.count, 1);
}

fn passes_seen(asked: u32) -> usize {
    let d = Dir::new("passes");
    let file = d.write("a.txt", "abc");
    let mut passes = 0;
    let mut count = |stage: Stage, _: &Path| {
        if stage == Stage::Pass {
            passes += 1;
        }
    };
    shred_paths_with(
        &[file],
        asked,
        &mut ShredWatch { cancel: &Cancel::never(), refuse: &|_| None, on_progress: &mut |_| {}, on_stage: &mut count },
    );
    passes
}

#[test]
fn any_number_of_passes_but_3_is_1() {
    assert_eq!([passes_seen(1), passes_seen(3), passes_seen(7)], [1, 3, 1]);
}

#[test]
fn progress_is_told_after_every_file() {
    let d = Dir::new("progress");
    let paths = [d.write("a.txt", "aa"), d.write("b.txt", "bbb")];
    let mut told = Vec::new();
    shred(&paths, 1, &none(), &d.places(), &Cancel::never(), &mut |p| told.push((p.files, p.bytes, p.path))).unwrap();
    // A file is also named once as it is being written.
    assert_eq!(told.last().unwrap(), &(2, 5, paths[1].clone()));
    assert!(told.contains(&(1, 2, paths[0].clone())));
}

#[test]
fn stop_between_files_leaves_the_rest() {
    let d = Dir::new("stop");
    let paths = [d.write("a.txt", "aa"), d.write("b.txt", "bb")];
    let cancel = Cancel::new();
    let done = shred(&paths, 1, &none(), &d.places(), &cancel, &mut |p| {
        if p.files == 1 {
            cancel.cancel();
        }
    })
    .unwrap();
    assert_eq!((done.files, done.stopped, done.failed.count), (1, true, 0));
    assert!(d.exists("b.txt"));
}

#[test]
fn stop_inside_a_file_ends_it_there_and_is_not_a_failure() {
    let d = Dir::new("stop-inside");
    // Two buffers long, so there is a middle to stop in.
    let file = d.write("big.bin", &"7".repeat(2 * 1024 * 1024));
    let cancel = Cancel::new();
    let done = shred_paths_with(
        std::slice::from_ref(&file),
        1,
        &mut ShredWatch {
            cancel: &cancel,
            refuse: &|_| None,
            on_progress: &mut |_| {},
            on_stage: &mut |stage, _| {
                if stage == Stage::Chunk {
                    cancel.cancel();
                }
            },
        },
    );
    assert!(done.stopped && done.shredded.is_empty() && done.failed.is_empty(), "{done:?}");
    let left = fs::read(&file).unwrap();
    assert_eq!((left[0], left[left.len() - 1]), (0, b'7'), "written up to where it stopped");
}

// ------------------------------------------------------------------------ job

fn run(d: &Dir, paths: Vec<String>) -> (Vec<ShredEvent>, u64) {
    let stats = d.0.join("stats.json");
    let seen = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&seen);
    jobs::start_shred_in(stats.clone(), d.places(), paths, 1, none(), move |e| into.lock().unwrap().push(e)).join();
    (std::mem::take(&mut *seen.lock().unwrap()), prune_core::stats::read_from(&stats).freed_bytes)
}

#[test]
fn the_job_ends_with_its_report_and_the_bytes_are_in_the_lifetime_total() {
    let d = Dir::new("job");
    let file = d.write("a.txt", "abcde");
    let (events, freed) = run(&d, vec![file]);
    assert!(matches!(events.last(), Some(ShredEvent::Done(r)) if r.files == 1 && r.bytes == 5), "{events:?}");
    assert_eq!(freed, 5);
}

#[test]
fn a_job_with_nothing_to_shred_is_an_error_and_counts_nothing() {
    let d = Dir::new("job-empty");
    let (events, freed) = run(&d, vec![]);
    assert!(matches!(events.as_slice(), [ShredEvent::Error(_)]), "{events:?}");
    assert_eq!(freed, 0);
}

#[test]
fn a_stopped_job_counts_what_it_had_finished() {
    let d = Dir::new("job-stop");
    let paths: Vec<String> = (0..40).map(|i| d.write(&format!("f{i}.txt"), "abc")).collect();
    let stats = d.0.join("stats.json");
    let (told, asked) = std::sync::mpsc::channel();
    let job = jobs::start_shred_in(stats.clone(), d.places(), paths, 1, none(), move |e| {
        let _ = told.send(e);
    });
    job.stop();
    job.join();
    let events: Vec<_> = asked.iter().collect();
    let Some(ShredEvent::Done(report)) = events.last() else { panic!("{events:?}") };
    // Stop may land before the first file or after a few; the total agrees either way.
    assert!(report.stopped && report.files < 40, "{report:?}");
    assert_eq!(prune_core::stats::read_from(&stats).freed_bytes, report.bytes);
}
