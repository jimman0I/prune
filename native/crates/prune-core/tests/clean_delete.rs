//! The Deep Clean `delete` action (3.x `cleanerActions/delete.js`): what it
//! would take, and taking it through Quarantine, the Recycle Bin or a real
//! delete, with every guard applied in the one place both Preview and Clean use.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use prune_core::clean::actions::delete::{DeleteTarget, execute, resolve_action_files, scan};
use prune_core::clean::actions::{ActionResult, Hooks, Lock};
use prune_core::clean::cancel::Cancel;
use prune_core::clean::glob::{FoundFile, collect_files};
use prune_core::clean::guards::{CleanGuards, Removal};
use prune_core::removal::model::{FailedFile, MovedFile};
use prune_core::removal::permanent::{Candidate, remove_permanently};
use prune_core::removal::quarantine::Store;
use prune_core::removal::recycle::RecycleOutcome;

// ------------------------------------------------------------------ helpers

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
    fn put(&self, rel: &str, content: &str) -> PathBuf {
        let full = rel.split('/').fold(self.0.clone(), |p, part| p.join(part));
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(&full, content).unwrap();
        full
    }
    fn s(&self, rel: &str) -> String {
        if rel.is_empty() {
            self.0.display().to_string()
        } else {
            format!(r"{}\{}", self.0.display(), rel.replace('/', "\\"))
        }
    }
    fn store(&self) -> Store {
        Store { root: self.0.join("quarantine-root"), stats: self.0.join("stats.json") }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn target<'a>(paths: &'a [String]) -> DeleteTarget<'a> {
    DeleteTarget { expanded_paths: paths, exclude_names: &[], files_only: false, user_defined: false }
}

fn delete_now() -> CleanGuards {
    CleanGuards { removal: Removal::Delete, ..CleanGuards::default() }
}

fn base(f: &FoundFile) -> String {
    f.path.rsplit('\\').next().unwrap().to_owned()
}

fn skipped_paths(r: &ActionResult) -> Vec<String> {
    let mut v: Vec<String> = r.skipped.iter().map(|h| h.path.clone()).collect();
    v.sort();
    v
}

// ------------------------------------------------------------ excludeNames

#[test]
fn collect_files_skips_a_file_whose_basename_is_in_exclude_basenames() {
    let s = Scratch::new("ex1");
    s.put("keep.txt", "pinned folders live here");
    s.put("other.txt", "ordinary jump list");
    let mut out = Vec::new();
    let exclude: HashSet<String> = ["keep.txt".to_owned()].into();
    collect_files(&s.s(""), &mut |f| out.push(f), &mut Vec::new(), Some(&exclude), false);
    assert_eq!(out.iter().map(base).collect::<Vec<_>>(), ["other.txt"]);
}

#[test]
fn an_excluded_name_is_case_insensitive_matching_how_windows_names_files() {
    let s = Scratch::new("ex2");
    s.put("Keep.TXT", "pinned folders live here");
    let paths = [s.s("")];
    let t = DeleteTarget { exclude_names: &["keep.txt".to_owned()], ..target(&paths) };
    assert!(resolve_action_files(&t, &CleanGuards::default()).files.is_empty());
}

#[test]
fn excludes_the_file_from_both_the_resolver_and_scan() {
    let s = Scratch::new("ex3");
    s.put("explorer.automaticDestinations-ms", &"x".repeat(100));
    s.put("word.automaticDestinations-ms", &"y".repeat(50));
    let paths = [s.s("")];
    let t = DeleteTarget { exclude_names: &["explorer.automaticDestinations-ms".to_owned()], ..target(&paths) };
    let resolved = resolve_action_files(&t, &CleanGuards::default());
    assert_eq!(resolved.files.iter().map(base).collect::<Vec<_>>(), ["word.automaticDestinations-ms"]);
    let result = scan(&t, &CleanGuards::default(), &Cancel::never());
    assert_eq!((result.file_count, result.size_bytes), (1, 50));
}

#[test]
fn a_rule_with_no_exclude_names_still_matches_everything() {
    let s = Scratch::new("ex4");
    s.put("a.txt", "a");
    s.put("b.txt", "bb");
    let paths = [s.s("")];
    assert_eq!(resolve_action_files(&target(&paths), &CleanGuards::default()).files.len(), 2);
}

#[test]
fn execute_never_removes_the_excluded_file() {
    let s = Scratch::new("ex5");
    let kept = s.put("AutomaticDestinations/explorer.automaticDestinations-ms", "pins");
    let other = s.put("AutomaticDestinations/word.automaticDestinations-ms", "recent word docs");
    let paths = [s.s("AutomaticDestinations")];
    let t = DeleteTarget { exclude_names: &["explorer.automaticDestinations-ms".to_owned()], ..target(&paths) };
    let store = s.store();
    let result = execute(&t, "Recent Items & Jump Lists", &delete_now(), &Hooks::new(&store), &mut |_, _| {});
    assert!(!skipped_paths(&result).contains(&kept.display().to_string()));
    assert!(kept.exists());
    assert!(!other.exists());
}

// -------------------------------------------------------- locked files

/// Locks by name, with the error Windows gave for it.
fn locked_by_name<'a>(names: &'a [&'a str], lock: Lock) -> impl Fn(&str) -> Option<Lock> + 'a {
    move |path: &str| names.contains(&path.rsplit('\\').next().unwrap()).then_some(lock)
}

fn run_locked(
    s: &Scratch,
    guards: &CleanGuards,
    locked: &[&str],
    lock: Lock,
    schedule: &dyn Fn(&str) -> io::Result<()>,
) -> ActionResult {
    let probe = locked_by_name(locked, lock);
    let store = s.store();
    let hooks = Hooks { lock: &probe, schedule, ..Hooks::new(&store) };
    let paths = [s.s("work")];
    execute(&target(&paths), "Temp", guards, &hooks, &mut |_, _| {})
}

#[test]
fn with_the_setting_off_a_locked_file_is_skipped_and_nothing_is_scheduled() {
    let s = Scratch::new("lock-off");
    s.put("work/free.tmp", "free.tmp");
    let busy = s.put("work/busy.tmp", "busy.tmp");
    let scheduled = Cell::new(0);
    let result = run_locked(&s, &delete_now(), &["busy.tmp"], Lock::Busy, &|_| {
        scheduled.set(scheduled.get() + 1);
        Ok(())
    });
    assert_eq!(scheduled.get(), 0);
    assert!(result.scheduled_for_restart.is_empty());
    assert_eq!(result.skipped.len(), 1);
    assert_eq!(result.skipped[0].path, busy.display().to_string());
    assert_eq!(result.skipped[0].reason, "locked or inaccessible");
    assert!(!s.path().join("work").join("free.tmp").exists());
}

#[test]
fn with_the_setting_on_a_locked_file_is_scheduled_for_restart_instead_of_skipped() {
    let s = Scratch::new("lock-on");
    s.put("work/free.tmp", "free.tmp");
    let busy = s.put("work/busy.tmp", "busy.tmp");
    let calls = RefCell::new(Vec::new());
    let guards = CleanGuards { delete_locked_on_restart: true, ..delete_now() };
    let result = run_locked(&s, &guards, &["busy.tmp"], Lock::Busy, &|p| {
        calls.borrow_mut().push(p.to_owned());
        Ok(())
    });
    assert_eq!(*calls.borrow(), vec![busy.display().to_string()]);
    assert_eq!(result.scheduled_for_restart, vec![busy.display().to_string()]);
    assert!(result.skipped.is_empty());
    // Only the file that really went is freed; the scheduled one is still on the disk.
    assert_eq!(result.freed_bytes, "free.tmp".len() as u64);
    assert!(busy.exists());
}

#[test]
fn busy_and_access_denied_both_count_as_locked() {
    for lock in [Lock::Busy, Lock::Denied] {
        let s = Scratch::new("lock-codes");
        s.put("work/busy.tmp", "x");
        let guards = CleanGuards { delete_locked_on_restart: true, ..delete_now() };
        let result = run_locked(&s, &guards, &["busy.tmp"], lock, &|_| Ok(()));
        assert_eq!(result.scheduled_for_restart.len(), 1, "{lock:?}");
    }
}

#[test]
fn a_file_unreadable_for_another_reason_is_not_scheduled() {
    let s = Scratch::new("lock-other");
    s.put("work/odd.tmp", "x");
    let scheduled = Cell::new(0);
    let guards = CleanGuards { delete_locked_on_restart: true, ..delete_now() };
    let result = run_locked(&s, &guards, &["odd.tmp"], Lock::Other, &|_| {
        scheduled.set(scheduled.get() + 1);
        Ok(())
    });
    assert_eq!(scheduled.get(), 0);
    assert_eq!(result.skipped.len(), 1);
}

#[test]
fn never_schedules_a_file_a_guard_holds_back() {
    let s = Scratch::new("lock-held");
    s.put("work/keep/busy.tmp", "x");
    s.put("work/recent.tmp", "y");
    let scheduled = Cell::new(0);
    let guards = CleanGuards {
        delete_locked_on_restart: true,
        exclude_folders: vec![s.s("work/keep")],
        skip_recent_hours: 24.0,
        ..delete_now()
    };
    let result = run_locked(&s, &guards, &["busy.tmp", "recent.tmp"], Lock::Busy, &|_| {
        scheduled.set(scheduled.get() + 1);
        Ok(())
    });
    assert_eq!(scheduled.get(), 0);
    assert!(result.scheduled_for_restart.is_empty());
    assert_eq!(result.skipped.len(), 2);
}

#[test]
fn reports_honestly_when_scheduling_needs_administrator_and_stops_trying() {
    let s = Scratch::new("lock-admin");
    s.put("work/a.tmp", "a");
    s.put("work/b.tmp", "b");
    s.put("work/free.tmp", "free.tmp");
    let calls = Cell::new(0);
    let guards = CleanGuards { delete_locked_on_restart: true, ..delete_now() };
    let result = run_locked(&s, &guards, &["a.tmp", "b.tmp"], Lock::Busy, &|_| {
        calls.set(calls.get() + 1);
        Err(io::Error::other("Command failed: reg import ... Access is denied."))
    });
    assert_eq!(calls.get(), 1, "the second would fail the same way");
    assert!(result.scheduled_for_restart.is_empty());
    assert_eq!(result.skipped.len(), 2);
    for entry in &result.skipped {
        assert!(
            entry.reason.contains("locked")
                && entry.reason.contains("restart")
                && entry.reason.contains("administrator"),
            "{}",
            entry.reason
        );
    }
    assert_eq!(result.freed_bytes, "free.tmp".len() as u64);
}

#[test]
fn stays_quiet_about_files_that_are_not_locked() {
    let s = Scratch::new("lock-none");
    s.put("work/a.tmp", "a");
    let scheduled = Cell::new(0);
    let guards = CleanGuards { delete_locked_on_restart: true, ..delete_now() };
    let result = run_locked(&s, &guards, &[], Lock::Busy, &|_| {
        scheduled.set(scheduled.get() + 1);
        Ok(())
    });
    assert_eq!(scheduled.get(), 0);
    assert!(result.scheduled_for_restart.is_empty());
}

#[test]
fn a_file_that_is_really_held_open_is_skipped_and_the_rest_still_go() {
    // A real lock, not a simulated one: Windows refuses a second open with no sharing.
    let s = Scratch::new("lock-real");
    s.put("work/free.tmp", "free");
    let busy = s.put("work/busy.tmp", "busy");
    let _held = std::fs::OpenOptions::new().read(true).share_mode(0).open(&busy).unwrap();
    let store = s.store();
    let paths = [s.s("work")];
    let result = execute(&target(&paths), "Temp", &CleanGuards::default(), &Hooks::new(&store), &mut |_, _| {});
    assert_eq!(result.skipped.len(), 1);
    assert_eq!(result.skipped[0].path, busy.display().to_string());
    assert!(busy.exists());
    assert!(!s.path().join("work").join("free.tmp").exists(), "the free file was quarantined");
    assert!(result.quarantine_batch.is_some());
}

#[test]
fn a_file_only_marked_read_only_is_not_locked_and_goes() {
    for guards in [delete_now(), CleanGuards::default()] {
        let s = Scratch::new("lock-readonly");
        let file = s.put("work/ro.tmp", "x");
        let mut perms = std::fs::metadata(&file).unwrap().permissions();
        perms.set_readonly(true);
        std::fs::set_permissions(&file, perms).unwrap();
        let store = s.store();
        let paths = [s.s("work")];
        let result = execute(&target(&paths), "Temp", &guards, &Hooks::new(&store), &mut |_, _| {});
        assert!(result.skipped.is_empty(), "{:?}", result.skipped);
        assert!(!file.exists());
        assert_eq!(result.freed_bytes + result.moved_bytes, 1);
    }
}

// -------------------------------------------------------- overwrite

fn spy_remove<'a>(
    calls: &'a RefCell<Vec<(usize, u32)>>,
) -> impl Fn(&[Candidate], u32) -> (Vec<MovedFile>, Vec<FailedFile>) + 'a {
    move |candidates: &[Candidate], passes: u32| {
        calls.borrow_mut().push((candidates.len(), passes));
        remove_permanently(candidates, passes)
    }
}

#[test]
fn delete_now_with_overwrite_overwrites_each_file_before_removing_it() {
    let s = Scratch::new("ow1");
    let a = s.put("a.tmp", "aaaa");
    let b = s.put("b.tmp", "bb");
    let calls = RefCell::new(Vec::new());
    let spy = spy_remove(&calls);
    let store = s.store();
    let hooks = Hooks { remove: &spy, ..Hooks::new(&store) };
    let guards = CleanGuards { overwrite_passes: 3, ..delete_now() };
    let paths = [s.s("")];
    let t = DeleteTarget { exclude_names: &["quarantine-root".to_owned(), "stats.json".to_owned()], ..target(&paths) };
    let result = execute(&t, "Temp", &guards, &hooks, &mut |_, _| {});
    assert_eq!(*calls.borrow(), vec![(2, 3)], "both files, three passes");
    assert!(!a.exists() && !b.exists());
    assert_eq!(result.freed_bytes, 6);
    assert!(result.skipped.is_empty());
}

#[test]
fn delete_now_is_a_plain_delete_when_the_overwrite_setting_is_off() {
    let s = Scratch::new("ow2");
    s.put("w/a.tmp", "aaaa");
    let calls = RefCell::new(Vec::new());
    let spy = spy_remove(&calls);
    let store = s.store();
    let hooks = Hooks { remove: &spy, ..Hooks::new(&store) };
    let paths = [s.s("w")];
    let result =
        execute(&target(&paths), "Temp", &CleanGuards { overwrite_passes: 0, ..delete_now() }, &hooks, &mut |_, _| {});
    assert_eq!(*calls.borrow(), vec![(1, 0)]);
    assert_eq!(result.freed_bytes, 4);
}

#[test]
fn never_overwrites_a_file_the_exclusions_hold_back_nor_one_touched_recently() {
    let s = Scratch::new("ow3");
    let keep = s.put("w/keep/important.dat", "precious");
    let fresh = s.put("w/fresh.tmp", "brand new");
    let calls = RefCell::new(Vec::new());
    let spy = spy_remove(&calls);
    let store = s.store();
    let hooks = Hooks { remove: &spy, ..Hooks::new(&store) };
    let guards = CleanGuards {
        overwrite_passes: 1,
        exclude_folders: vec![s.s("w/keep")],
        skip_recent_hours: 24.0,
        ..delete_now()
    };
    let paths = [s.s("w")];
    let result = execute(&target(&paths), "Temp", &guards, &hooks, &mut |_, _| {});
    assert!(calls.borrow().is_empty(), "nothing was handed to be overwritten");
    assert!(keep.exists() && fresh.exists());
    assert_eq!(result.freed_bytes, 0);
    let mut expected = vec![fresh.display().to_string(), keep.display().to_string()];
    expected.sort();
    assert_eq!(skipped_paths(&result), expected);
}

#[test]
fn overwrite_never_touches_what_quarantine_keeps() {
    // Quarantine keeps the file so the person can get it back; overwriting it
    // first would wreck exactly the copy they are promised.
    let s = Scratch::new("ow-q");
    let original = s.put("w/a.tmp", "precious bytes");
    let store = s.store();
    let guards = CleanGuards { overwrite_passes: 3, ..CleanGuards::default() };
    let paths = [s.s("w")];
    let result = execute(&target(&paths), "Temp", &guards, &Hooks::new(&store), &mut |_, _| {});
    assert!(!original.exists());
    let batch = PathBuf::from(result.quarantine_batch.clone().expect("a batch"));
    let kept: Vec<_> = std::fs::read_dir(&batch)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("file-"))
        .collect();
    assert_eq!(kept.len(), 1);
    assert_eq!(std::fs::read_to_string(kept[0].path()).unwrap(), "precious bytes");
}

// -------------------------------------------------- the other destinations

#[test]
fn quarantine_is_the_default_and_counts_as_moved_not_freed() {
    let s = Scratch::new("dest-q");
    s.put("w/a.tmp", "aaaa");
    s.put("w/b.tmp", "bb");
    let store = s.store();
    let paths = [s.s("w")];
    let result = execute(&target(&paths), "Temp", &CleanGuards::default(), &Hooks::new(&store), &mut |_, _| {});
    assert_eq!(result.moved_bytes, 6);
    assert_eq!(result.freed_bytes, 0, "still on the disk, in Quarantine");
    assert!(result.quarantine_batch.is_some() && !result.recycled);
    assert!(result.skipped.is_empty());
}

#[test]
fn delete_now_counts_as_freed_not_moved() {
    let s = Scratch::new("dest-d");
    s.put("w/a.tmp", "aaaa");
    let store = s.store();
    let paths = [s.s("w")];
    let result = execute(&target(&paths), "Temp", &delete_now(), &Hooks::new(&store), &mut |_, _| {});
    assert_eq!((result.freed_bytes, result.moved_bytes), (4, 0));
    assert!(result.quarantine_batch.is_none() && !result.recycled);
}

#[test]
fn the_recycle_bin_counts_what_actually_went_and_reports_the_rest() {
    let s = Scratch::new("dest-r");
    let a = s.put("w/a.tmp", "aaaa");
    let b = s.put("w/b.tmp", "bb");
    let a_path = a.display().to_string();
    let b_path = b.display().to_string();
    let store = s.store();
    // The bin took `a` and refused `b`.
    let recycle = |paths: &[String]| {
        assert_eq!(paths.len(), 2);
        RecycleOutcome {
            recycled: vec![a_path.clone()],
            failed: vec![b_path.clone()],
            error: Some("Access is denied".into()),
        }
    };
    let hooks = Hooks { recycle: &recycle, ..Hooks::new(&store) };
    let guards = CleanGuards { auto_quarantine: false, ..CleanGuards::default() };
    let paths = [s.s("w")];
    let result = execute(&target(&paths), "Temp", &guards, &hooks, &mut |_, _| {});
    assert!(result.recycled);
    assert_eq!((result.moved_bytes, result.freed_bytes), (4, 0), "summed from what actually went");
    assert_eq!(result.skipped.len(), 1);
    assert_eq!(result.skipped[0].path, b_path);
    assert!(result.skipped[0].reason.starts_with("could not be recycled"), "{}", result.skipped[0].reason);
    assert!(result.skipped[0].reason.contains("Access is denied"));
}

#[test]
fn a_file_quarantine_could_not_move_is_reported_not_silently_missing() {
    // 3.x ignores the manifest's failed list, so such a file is in neither list.
    let s = Scratch::new("dest-q-fail");
    s.put("w/ok.tmp", "ok");
    let stuck = s.put("w/stuck.tmp", "stuck");
    let _held = std::fs::OpenOptions::new().read(true).share_mode(0).open(&stuck).unwrap();
    let store = s.store();
    // The probe says it is free, as though it was freed between the check and the move.
    let probe = |_: &str| None;
    let hooks = Hooks { lock: &probe, ..Hooks::new(&store) };
    let paths = [s.s("w")];
    let result = execute(&target(&paths), "Temp", &CleanGuards::default(), &hooks, &mut |_, _| {});
    assert!(result.skipped.iter().any(|h| h.path == stuck.display().to_string()), "{:?}", result.skipped);
    assert_eq!(result.moved_bytes, 2, "only what really moved");
}

#[test]
fn delete_now_refuses_a_protected_path_even_if_a_rule_matched_it() {
    // The delete guard: a whole drive, a profile and the Quarantine are never deleted outright.
    let s = Scratch::new("dest-refuse");
    let store = s.store();
    // A candidate inside the Quarantine itself, as a too-broad rule might match.
    std::fs::create_dir_all(&store.root).unwrap();
    let inside = store.root.join("1-Some-App");
    std::fs::create_dir_all(&inside).unwrap();
    let victim = inside.join("manifest.json");
    std::fs::write(&victim, "{}").unwrap();
    let paths = [inside.display().to_string()];
    // `store.root` is under the temp folder here, so name it as the guard's Quarantine.
    let mut hooks = Hooks::new(&store);
    hooks.delete_guard.quarantine_root = store.root.display().to_string();
    let result = execute(&target(&paths), "Rule", &delete_now(), &hooks, &mut |_, _| {});
    assert!(victim.exists(), "never deleted");
    assert_eq!(result.freed_bytes, 0);
    assert_eq!(result.skipped.len(), 1);
    assert!(result.skipped[0].reason.contains("quarantine"), "{}", result.skipped[0].reason);
}

// ---------------------------------------------------- scan() with a file list

#[test]
fn lists_each_file_with_its_size_biggest_first_beside_the_totals() {
    let s = Scratch::new("scan1");
    s.put("small.tmp", "x");
    s.put("big.tmp", &"x".repeat(300));
    s.put("sub/medium.tmp", &"x".repeat(40));
    let paths = [s.s("")];
    let result = scan(&target(&paths), &CleanGuards::default(), &Cancel::never());
    assert_eq!((result.file_count, result.size_bytes), (3, 341));
    let listed: Vec<(String, u64)> =
        result.files.iter().map(|f| (f.path.rsplit('\\').next().unwrap().to_owned(), f.size_bytes)).collect();
    assert_eq!(listed, [("big.tmp".to_owned(), 300), ("medium.tmp".to_owned(), 40), ("small.tmp".to_owned(), 1)]);
}

#[test]
fn caps_the_list_at_200_but_counts_every_file() {
    let s = Scratch::new("scan2");
    for i in 0..230u64 {
        s.put(&format!("f{i:03}.tmp"), &"x".repeat(i as usize + 1));
    }
    let paths = [s.s("")];
    let result = scan(&target(&paths), &CleanGuards::default(), &Cancel::never());
    assert_eq!(result.file_count, 230);
    assert_eq!(result.size_bytes, 230 * 231 / 2);
    assert_eq!(result.files.len(), 200);
    assert_eq!(result.files[0].size_bytes, 230);
    assert_eq!(result.files.last().unwrap().size_bytes, 31, "the 30 smallest were left off");
}

#[test]
fn lists_only_what_clean_would_take_held_back_files_are_counted_as_held_not_listed() {
    let s = Scratch::new("scan3");
    s.put("keep/secret.dat", &"x".repeat(500));
    s.put("junk.tmp", &"x".repeat(10));
    let guards = CleanGuards { exclude_folders: vec![s.s("keep")], ..CleanGuards::default() };
    let paths = [s.s("")];
    let result = scan(&target(&paths), &guards, &Cancel::never());
    assert_eq!((result.file_count, result.held_count), (1, 1));
    assert_eq!(result.files.iter().map(|f| f.path.rsplit('\\').next().unwrap()).collect::<Vec<_>>(), ["junk.tmp"]);
}

#[test]
fn agrees_with_what_the_clean_will_resolve_file_for_file() {
    let s = Scratch::new("scan4");
    for i in 0..25 {
        s.put(&format!("g{i}.tmp"), &"x".repeat(i + 1));
    }
    s.put("x.keep", &"x".repeat(99));
    let guards = CleanGuards { exclude_extensions: vec![".keep".into()], ..CleanGuards::default() };
    let paths = [s.s("")];
    let previewed = scan(&target(&paths), &guards, &Cancel::never());
    let resolved = resolve_action_files(&target(&paths), &guards);
    assert_eq!(previewed.file_count as usize, resolved.files.len());
    assert_eq!(previewed.size_bytes, resolved.files.iter().map(|f| f.size_bytes).sum::<u64>());
    assert_eq!(previewed.held_count as usize, resolved.held.len());
    let a: HashSet<&str> = previewed.files.iter().map(|f| f.path.as_str()).collect();
    let b: HashSet<&str> = resolved.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(a, b);
}

#[test]
fn counts_a_file_once_when_double_star_reaches_it_twice() {
    let s = Scratch::new("scan5");
    s.put("a/b/x.tmp", "xxxx");
    let paths = [s.s(r"**\*.tmp")];
    let result = scan(&target(&paths), &CleanGuards::default(), &Cancel::never());
    assert_eq!(result.file_count, 1);
    assert_eq!(result.files.len(), 1);
}

#[test]
fn a_path_that_does_not_exist_is_an_empty_list_not_an_error() {
    let s = Scratch::new("scan6");
    let paths = [s.s("nope")];
    let result = scan(&target(&paths), &CleanGuards::default(), &Cancel::never());
    assert_eq!((result.file_count, result.size_bytes), (0, 0));
    assert!(result.files.is_empty() && result.accessible);
}

#[test]
fn a_cancelled_scan_stops_walking() {
    let s = Scratch::new("scan-cancel");
    for i in 0..50 {
        s.put(&format!("d{i}/f.tmp"), "x");
    }
    let cancel = Cancel::new();
    cancel.cancel();
    let paths = [s.s("")];
    let result = scan(&target(&paths), &CleanGuards::default(), &cancel);
    assert!(result.file_count < 50, "stopped early: {}", result.file_count);
}

// -------------------------------------------------- filesOnly and userDefined

#[test]
fn files_only_takes_the_files_a_pattern_matches_and_skips_a_folder_that_matches_it() {
    let s = Scratch::new("fo1");
    s.put("a.tmp", "aaa");
    s.put("b.tmp/inside.dat", &"x".repeat(100));
    let paths = [s.s("*.tmp")];
    let t = DeleteTarget { files_only: true, ..target(&paths) };
    let result = scan(&t, &CleanGuards::default(), &Cancel::never());
    assert_eq!((result.file_count, result.size_bytes), (1, 3));
    assert_eq!(result.files[0].path, s.s("a.tmp"));
}

#[test]
fn files_only_given_a_folder_takes_nothing() {
    let s = Scratch::new("fo2");
    s.put("a.tmp", "aaa");
    let paths = [s.s("")];
    let t = DeleteTarget { files_only: true, ..target(&paths) };
    assert_eq!(scan(&t, &CleanGuards::default(), &Cancel::never()).file_count, 0);
}

#[test]
fn files_only_given_a_file_takes_that_file() {
    let s = Scratch::new("fo3");
    s.put("one.log", "abcd");
    let paths = [s.s("one.log")];
    let t = DeleteTarget { files_only: true, ..target(&paths) };
    assert_eq!(scan(&t, &CleanGuards::default(), &Cancel::never()).size_bytes, 4);
}

#[test]
fn without_files_only_a_folder_is_still_walked_whole_as_every_built_in_rule_expects() {
    let s = Scratch::new("fo4");
    s.put("a.tmp", "aaa");
    let paths = [s.s("")];
    assert_eq!(scan(&target(&paths), &CleanGuards::default(), &Cancel::never()).file_count, 1);
}

#[test]
fn files_only_the_resolver_what_clean_uses_agrees() {
    let s = Scratch::new("fo5");
    s.put("d.tmp/x", "x");
    s.put("f.tmp", "f");
    let paths = [s.s("*.tmp")];
    let t = DeleteTarget { files_only: true, ..target(&paths) };
    let resolved = resolve_action_files(&t, &CleanGuards::default());
    assert_eq!(resolved.files.iter().map(|f| f.path.clone()).collect::<Vec<_>>(), [s.s("f.tmp")]);
}

fn fonts() -> String {
    format!(r"{}\Fonts", std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()))
}

#[test]
fn user_defined_holds_back_files_in_a_protected_place_with_the_reason() {
    let paths = [fonts()];
    let t = DeleteTarget { user_defined: true, ..target(&paths) };
    let result = scan(&t, &CleanGuards::default(), &Cancel::never());
    assert_eq!(result.file_count, 0);
    assert!(result.held_count > 0);
}

#[test]
fn user_defined_is_what_separates_it_from_a_curated_rule() {
    // Same folder, no flag: counted (the curated rules legitimately clean under Windows).
    let paths = [fonts()];
    assert!(scan(&target(&paths), &CleanGuards::default(), &Cancel::never()).file_count > 0);
}

#[test]
fn user_defined_the_resolver_holds_them_too_so_clean_cannot_take_what_preview_refused() {
    let paths = [fonts()];
    let t = DeleteTarget { user_defined: true, ..target(&paths) };
    let resolved = resolve_action_files(&t, &CleanGuards::default());
    assert!(resolved.files.is_empty());
    assert!(!resolved.held.is_empty());
    assert!(resolved.held[0].reason.contains("protected"), "{}", resolved.held[0].reason);
}

#[test]
fn user_defined_leaves_ordinary_files_alone() {
    let s = Scratch::new("ud4");
    s.put("mine.txt", "mine");
    let paths = [s.s("")];
    let t = DeleteTarget { user_defined: true, ..target(&paths) };
    let result = scan(&t, &CleanGuards::default(), &Cancel::never());
    assert_eq!((result.file_count, result.held_count), (1, 0));
}

#[test]
fn user_defined_still_honours_the_users_exclusions_and_the_recent_files_guard() {
    let s = Scratch::new("ud5");
    s.put("keep/k.txt", "k");
    s.put("new.txt", "n");
    let guards = CleanGuards { exclude_folders: vec![s.s("keep")], skip_recent_hours: 24.0, ..CleanGuards::default() };
    let paths = [s.s("")];
    let t = DeleteTarget { user_defined: true, ..target(&paths) };
    let result = scan(&t, &guards, &Cancel::never());
    assert_eq!((result.file_count, result.held_count), (0, 2));
}

// ----------------------------------------- Preview equals Clean (the property)

/// A small deterministic generator, so a failure can be replayed.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

#[test]
fn preview_equals_clean_for_random_trees_and_guards() {
    for seed in 1..=12u64 {
        let mut rng = Lcg(seed);
        let s = Scratch::new(&format!("prop-{seed}"));
        let exts = ["tmp", "log", "keep", "dat", "iso"];
        let dirs = ["", "a/", "a/b/", "c/", "keepdir/", "KeepDir/sub/"];
        let n = 20 + rng.below(30);
        let mut now_old = Vec::new();
        for i in 0..n {
            let dir = dirs[rng.below(dirs.len() as u64) as usize];
            let ext = exts[rng.below(exts.len() as u64) as usize];
            let p = s.put(&format!("w/{dir}f{i}.{ext}"), &"x".repeat(1 + rng.below(200) as usize));
            // Half of the files are old; the rest are fresh.
            if rng.below(2) == 0 {
                let f = std::fs::OpenOptions::new().write(true).open(&p).unwrap();
                f.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(72 * 3600)).unwrap();
                now_old.push(p);
            }
        }
        let guards = CleanGuards {
            exclude_extensions: if rng.below(2) == 0 { vec![".keep".into()] } else { vec![] },
            exclude_folders: if rng.below(2) == 0 { vec![s.s("w/keepdir")] } else { vec![] },
            skip_recent_hours: if rng.below(2) == 0 { 24.0 } else { 0.0 },
            removal: Removal::Delete,
            ..CleanGuards::default()
        };
        let paths = [s.s("w")];
        let previewed = scan(&target(&paths), &guards, &Cancel::never());
        let resolved = resolve_action_files(&target(&paths), &guards);
        assert_eq!(previewed.file_count as usize, resolved.files.len(), "seed {seed}");
        assert_eq!(previewed.size_bytes, resolved.files.iter().map(|f| f.size_bytes).sum::<u64>(), "seed {seed}");
        assert_eq!(previewed.held_count as usize, resolved.held.len(), "seed {seed}");

        // And Clean removes exactly those files, no others.
        let before: HashSet<String> = walk_all(s.path().join("w"));
        let store = s.store();
        let result = execute(&target(&paths), "Rule", &guards, &Hooks::new(&store), &mut |_, _| {});
        let after: HashSet<String> = walk_all(s.path().join("w"));
        let removed: HashSet<String> = before.difference(&after).cloned().collect();
        let expected: HashSet<String> = resolved.files.iter().map(|f| f.path.to_lowercase()).collect();
        assert_eq!(removed, expected, "seed {seed}: Clean took a different set than Preview listed");
        assert_eq!(result.freed_bytes, previewed.size_bytes, "seed {seed}");
        assert_eq!(result.skipped.len(), resolved.held.len(), "seed {seed}");
    }
}

fn walk_all(root: PathBuf) -> HashSet<String> {
    let mut out = HashSet::new();
    let mut stack = vec![root];
    while let Some(dir) = stack.pop() {
        let Ok(read) = std::fs::read_dir(&dir) else { continue };
        for entry in read.flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.insert(p.display().to_string().to_lowercase());
            }
        }
    }
    out
}
