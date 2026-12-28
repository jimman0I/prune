//! The two things that stop a cleaner taking a file it should not (3.x
//! `cleanGuards.js`, `exclusionInput.js`, `services/pathGuard.js`) and how the
//! saved settings become them (`cleanGuardsFrom`).

use prune_core::clean::guards::{
    CleanGuards, DEFAULT_EXCLUDED, HoldOptions, Removal, hold_reason, is_excluded, is_too_recent, matches_extension,
    normalize_path, partition, to_exclude_pattern,
};
use prune_core::clean::path_guard::PathGuard;
use prune_core::settings::Settings;
use serde_json::json;

fn s(list: &[&str]) -> Vec<String> {
    list.iter().map(|x| (*x).to_owned()).collect()
}

// ----------------------------------------------------------- normalizePath

#[test]
fn normalize_path_lowercases_forward_slashes_and_wraps_in_separators() {
    assert_eq!(normalize_path(r"C:\Windows\Temp"), "/c:/windows/temp/");
}

#[test]
fn normalize_path_does_not_care_about_trailing_separators() {
    assert_eq!(normalize_path(r"C:\Games\"), normalize_path(r"C:\Games"));
}

#[test]
fn normalize_path_is_empty_for_nothing_usable() {
    assert_eq!(normalize_path(""), "");
    assert_eq!(normalize_path("   "), "");
}

#[test]
fn a_blank_exclusion_cannot_match_everything() {
    assert_eq!(to_exclude_pattern(""), None);
    assert_eq!(to_exclude_pattern("  "), None);
    assert_eq!(to_exclude_pattern(r"C:\Games").as_deref(), Some("/c:/games/"));
}

// ------------------------------------------------------------- isExcluded

#[test]
fn the_default_list_is_3xs_sixteen_fragments_and_the_pins_file() {
    assert_eq!(DEFAULT_EXCLUDED.len(), 17);
    assert_eq!(DEFAULT_EXCLUDED[0], "/system volume information/");
    assert_eq!(DEFAULT_EXCLUDED[15], "/i386/");
}

#[test]
fn refuses_anything_under_each_default_by_default() {
    for pattern in DEFAULT_EXCLUDED {
        let folder = pattern.trim_start_matches('/').trim_end_matches('/').replace('/', r"\");
        assert!(is_excluded(&format!(r"C:\{folder}\something.tmp"), &[], &[]), "{pattern}");
    }
}

#[test]
fn protects_a_system_volume_information_file_no_rule_should_reach() {
    assert!(is_excluded(r"C:\System Volume Information\{guid}{guid}", &[], &[]));
}

#[test]
fn protects_an_antivirus_quarantine_which_holds_live_samples() {
    assert!(is_excluded(r"C:\Program Files\Norton\Quarantine\sample.vir", &[], &[]));
}

#[test]
fn leaves_an_ordinary_cache_file_alone() {
    assert!(!is_excluded(r"C:\Users\jim\AppData\Local\Temp\thing.tmp", &[], &[]));
    assert!(!is_excluded(r"C:\Users\jim\AppData\Local\Brave\Cache\data_1", &[], &[]));
}

#[test]
fn honours_a_folder_the_user_added() {
    assert!(is_excluded(r"C:\Games\save.dat", &s(&[r"C:\Games"]), &[]));
}

#[test]
fn does_not_let_a_user_folder_match_one_that_merely_starts_the_same() {
    // "C:\Games" must not exclude "C:\GamesBackup".
    assert!(!is_excluded(r"C:\GamesBackup\save.dat", &s(&[r"C:\Games"]), &[]));
}

#[test]
fn matches_a_user_folder_however_either_side_spelled_the_separators() {
    assert!(is_excluded("C:/Games/sub/save.dat", &s(&[r"C:\Games\"]), &[]));
}

#[test]
fn adds_the_user_list_to_the_defaults_rather_than_replacing_them() {
    assert!(is_excluded(r"C:\System Volume Information\x", &s(&[r"C:\Games"]), &[]));
}

#[test]
fn ignores_a_blank_entry_in_the_user_list() {
    assert!(!is_excluded(r"C:\Users\jim\AppData\Local\Temp\x", &s(&["", "   "]), &[]));
}

#[test]
fn says_no_to_a_path_it_cannot_read() {
    assert!(!is_excluded("", &[], &[]));
}

// ------------------------------------------------------ matchesExtension

#[test]
fn matches_a_file_by_its_extension() {
    assert!(matches_extension(r"D:\Games\disc.iso", &s(&[".iso"])));
    assert!(matches_extension(r"D:\Games\disc.ISO", &s(&[".iso"])));
}

#[test]
fn does_not_match_a_different_extension() {
    assert!(!matches_extension(r"D:\Games\disc.isolated", &s(&[".iso"])));
    assert!(!matches_extension(r"D:\Games\notiso", &s(&[".iso"])));
}

#[test]
fn matches_only_the_last_extension() {
    // "backup.iso.tmp" is a .tmp file.
    assert!(!matches_extension(r"C:\x\backup.iso.tmp", &s(&[".iso"])));
    assert!(matches_extension(r"C:\x\backup.tmp.iso", &s(&[".iso"])));
}

#[test]
fn handles_a_dotfile_with_no_extension() {
    assert!(!matches_extension(r"C:\x\.gitignore", &s(&[".gitignore"])));
}

#[test]
fn copes_with_an_empty_list_or_path() {
    assert!(!matches_extension(r"C:\x\a.iso", &[]));
    assert!(!matches_extension("", &s(&[".iso"])));
}

#[test]
fn an_excluded_file_type_excludes_the_file_whatever_the_folder() {
    assert!(is_excluded(r"C:\anywhere\disc.iso", &[], &s(&[".iso"])));
}

// ------------------------------------------------------------ isTooRecent

const NOW: u64 = 1_788_523_200_000; // 2026-09-04T12:00:00Z
const HOUR: u64 = 3_600_000;

#[test]
fn holds_back_a_file_written_an_hour_ago() {
    assert!(is_too_recent(NOW - HOUR, 24.0, NOW));
}

#[test]
fn releases_a_file_older_than_the_window() {
    assert!(!is_too_recent(NOW - 25 * HOUR, 24.0, NOW));
}

#[test]
fn treats_zero_hours_as_the_guard_being_off() {
    assert!(!is_too_recent(NOW - HOUR / 100, 0.0, NOW));
}

#[test]
fn does_not_hold_back_a_file_whose_age_is_unknown() {
    assert!(!is_too_recent(0, 24.0, NOW));
}

#[test]
fn ignores_a_nonsense_window() {
    assert!(!is_too_recent(NOW - HOUR, f64::NAN, NOW));
    assert!(!is_too_recent(NOW - HOUR, -5.0, NOW));
}

// ------------------------------------------------ partitionCleanableFiles

fn file(path: &str, mtime_ms: u64) -> prune_core::clean::glob::FoundFile {
    prune_core::clean::glob::FoundFile { path: path.to_owned(), size_bytes: 1, mtime_ms }
}

fn opts<'a>(folders: &'a [String], hours: f64) -> HoldOptions<'a> {
    HoldOptions {
        exclude_folders: folders,
        exclude_extensions: &[],
        skip_recent_hours: hours,
        protect: None,
        now_ms: NOW,
    }
}

#[test]
fn lets_ordinary_junk_through() {
    let old = NOW - 100 * HOUR;
    let (cleanable, held) = partition(&[file(r"C:\Temp\a.tmp", old)], &opts(&[], 24.0));
    assert_eq!(cleanable.len(), 1);
    assert!(held.is_empty());
}

#[test]
fn gives_a_reason_for_everything_it_holds_back() {
    let old = NOW - 100 * HOUR;
    let folders = s(&[r"C:\Games"]);
    let (cleanable, held) = partition(
        &[file(r"C:\Temp\old.tmp", old), file(r"C:\Temp\fresh.tmp", NOW - 60_000), file(r"C:\Games\save.dat", old)],
        &opts(&folders, 24.0),
    );
    assert_eq!(cleanable.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), [r"C:\Temp\old.tmp"]);
    assert_eq!(held.len(), 2);
    assert_eq!(
        (held[0].path.as_str(), held[0].reason.as_str()),
        (r"C:\Temp\fresh.tmp", "modified in the last 24 hours")
    );
    assert_eq!((held[1].path.as_str(), held[1].reason.as_str()), (r"C:\Games\save.dat", "in an excluded folder"));
}

#[test]
fn reports_an_exclusion_ahead_of_an_age_because_it_is_the_stronger_reason() {
    let folders = s(&[r"C:\Games"]);
    let (_, held) = partition(&[file(r"C:\Games\fresh.dat", NOW - 60_000)], &opts(&folders, 24.0));
    assert_eq!(held[0].reason, "in an excluded folder");
}

#[test]
fn the_reason_tells_a_folder_from_a_file_type() {
    let o = HoldOptions {
        exclude_folders: &[],
        exclude_extensions: &s(&[".iso"]),
        skip_recent_hours: 0.0,
        protect: None,
        now_ms: NOW,
    };
    assert_eq!(hold_reason(r"C:\x\disc.iso", 0, &o).as_deref(), Some("an excluded file type"));
}

#[test]
fn holds_nothing_back_when_both_guards_are_off() {
    let (cleanable, held) = partition(&[file(r"C:\Temp\fresh.tmp", NOW - 60_000)], &opts(&[], 0.0));
    assert_eq!(cleanable.len(), 1);
    assert!(held.is_empty());
}

#[test]
fn still_protects_the_defaults_when_the_caller_passes_no_options_at_all() {
    let (cleanable, held) =
        partition(&[file(r"C:\System Volume Information\x", NOW - 100 * HOUR)], &HoldOptions::none());
    assert!(cleanable.is_empty());
    assert_eq!(held.len(), 1);
}

#[test]
fn copes_with_no_files() {
    let (cleanable, held) = partition(&[], &HoldOptions::none());
    assert!(cleanable.is_empty() && held.is_empty());
}

#[test]
fn a_rule_nobody_curated_also_keeps_out_of_the_protected_places() {
    let guard = PathGuard::for_tests();
    let o = HoldOptions { protect: Some(&guard), ..HoldOptions::none() };
    assert_eq!(hold_reason(r"C:\Windows\System32\x.dll", 0, &o).as_deref(), Some("protected: That is Windows itself."));
    assert_eq!(hold_reason(r"D:\Junk\x.tmp", 0, &o), None);
    // A curated rule is not held there: it legitimately cleans under Windows.
    assert_eq!(hold_reason(r"C:\Windows\Temp\x.tmp", 0, &HoldOptions::none()), None);
}

// -------------------------------------------------------------- pathGuard

fn guarded(path: &str) -> bool {
    PathGuard::for_tests().reason(path).is_some()
}

#[test]
fn allows_an_ordinary_user_folder() {
    assert!(!guarded(r"C:\Users\jim\AppData\Local\SomeGame\ShaderCache"));
    assert!(!guarded(r"D:\Games\Something"));
    assert!(!guarded(r"C:\ProgramData\SomeVendor\cache"));
}

#[test]
fn refuses_a_drive_root() {
    for p in [r"C:\", "C:", r"D:\", r"c:\", "Z:/"] {
        assert!(guarded(p), "{p}");
    }
}

#[test]
fn refuses_windows_and_everything_under_it() {
    assert!(guarded(r"C:\Windows"));
    assert!(guarded(r"C:\Windows\System32"));
    assert!(guarded(r"C:\windows\system32\drivers"));
}

#[test]
fn refuses_the_program_installation_trees() {
    assert!(guarded(r"C:\Program Files"));
    assert!(guarded(r"C:\Program Files\KeePassXC"));
    assert!(guarded(r"C:\Program Files (x86)\Steam"));
}

#[test]
fn refuses_the_users_root_and_a_whole_profile_but_not_inside_one() {
    assert!(guarded(r"C:\Users"));
    assert!(guarded(r"C:\Users\jim"));
    assert!(!guarded(r"C:\Users\jim\Downloads"));
}

#[test]
fn refuses_the_quarantine_folder_and_anything_containing_it() {
    let g = PathGuard::for_tests();
    assert!(g.reason(&g.quarantine_root).is_some());
    assert!(guarded(r"C:\Users\jim\AppData\Local\Prune"));
    assert!(g.reason(&format!(r"{}\1234-App", g.quarantine_root)).is_some());
}

#[test]
fn refuses_a_relative_path_or_one_that_climbs() {
    assert!(guarded("Downloads"));
    assert!(guarded(r"C:\Users\jim\..\..\Windows"));
    assert!(guarded(r"..\..\thing"));
}

#[test]
fn refuses_anything_that_is_not_a_usable_string() {
    assert!(guarded(""));
    assert!(guarded("   "));
}

#[test]
fn is_not_fooled_by_a_prefix_that_is_not_a_path_boundary() {
    assert!(!guarded(r"C:\Windows Update Logs"));
    assert!(!guarded(r"C:\Program Files Custom\thing"));
}

#[test]
fn ignores_a_trailing_separator_either_way() {
    assert!(guarded(r"C:\Windows\"));
    assert!(!guarded(r"C:\Users\jim\Downloads\"));
}

#[test]
fn treats_forward_slashes_the_same_as_backslashes() {
    assert!(guarded("C:/Windows/System32"));
    assert!(guarded("C:/Users/jim"));
}

#[test]
fn says_why_in_words_a_person_can_act_on() {
    let g = PathGuard::for_tests();
    assert!(g.reason(r"C:\Windows\System32").unwrap().contains("Windows"));
    assert!(g.reason(r"C:\Program Files\App").unwrap().to_lowercase().contains("uninstall"));
    assert!(g.reason(r"C:\").unwrap().contains("whole drive"));
    assert_eq!(g.reason(r"D:\Games\Something"), None);
}

#[test]
fn gives_the_most_specific_reason_when_several_apply() {
    let g = PathGuard::for_tests();
    // The quarantine lives inside the profile, so each of these is also "holds
    // the quarantine"; answering C:\Users with that is true and useless.
    assert!(g.reason(r"C:\Users").unwrap().contains("every user account"));
    assert!(g.reason(r"C:\Users\jim").unwrap().contains("whole user profile"));
    assert!(g.reason(r"C:\Users\jim\AppData\Local\Prune").unwrap().contains("quarantine"));
}

#[test]
fn a_path_is_still_protected_when_the_windows_and_program_files_roots_are_blanked() {
    // Deep Clean's delete guard: Windows' Temp, Prefetch and logs and program
    // caches are ordinary targets and sit under those, but a whole drive, a whole
    // profile and the quarantine are never allowed.
    let g = PathGuard::for_tests().without_windows_and_program_files();
    assert_eq!(g.reason(r"C:\Windows\Temp\x.tmp"), None);
    assert_eq!(g.reason(r"C:\Program Files\Vendor\cache\x"), None);
    assert!(g.reason(r"C:\").is_some());
    assert!(g.reason(r"C:\Users\x").is_some());
    assert!(g.reason(&g.quarantine_root).is_some());
    assert!(g.reason(r"C:\Users\jim\..\..\Windows").is_some(), "a climbing path is refused whatever the roots");
}

// ------------------------------------------------------------ cleanGuardsFrom

fn from(settings: serde_json::Value, over: Option<&str>) -> CleanGuards {
    let parsed: Settings = serde_json::from_value(settings).unwrap();
    CleanGuards::from_settings(&parsed, over)
}

#[test]
fn nothing_saved_is_the_safe_reversible_behaviour() {
    let g = from(json!({}), None);
    assert!(g.exclude_folders.is_empty() && g.exclude_extensions.is_empty() && g.cookie_keep_list.is_empty());
    assert_eq!(g.skip_recent_hours, 0.0);
    assert!(g.auto_quarantine);
    assert_eq!(g.removal, Removal::Quarantine);
    assert_eq!(g.overwrite_passes, 0);
    assert_eq!(g.wipe_drive, None);
    assert_eq!(g.wipe_passes, 1);
    assert!(!g.delete_locked_on_restart);
    assert_eq!(g, CleanGuards::default());
}

#[test]
fn carries_the_users_lists_and_the_recent_window() {
    let g = from(
        json!({ "excludeFolders": [r"C:\Games"], "excludeExtensions": [".iso"], "cookieKeepList": ["example.com"], "skipRecentHours": 24 }),
        None,
    );
    assert_eq!(g.exclude_folders, s(&[r"C:\Games"]));
    assert_eq!(g.exclude_extensions, s(&[".iso"]));
    assert_eq!(g.cookie_keep_list, s(&["example.com"]));
    assert_eq!(g.skip_recent_hours, 24.0);
}

#[test]
fn a_list_that_is_not_a_list_is_empty_and_non_strings_are_dropped() {
    let g = from(json!({ "excludeFolders": "C:\\Games", "excludeExtensions": [".iso", 7, null, {"a":1}] }), None);
    assert!(g.exclude_folders.is_empty());
    assert_eq!(g.exclude_extensions, s(&[".iso"]));
}

#[test]
fn the_recent_window_is_a_positive_finite_number_else_zero() {
    for bad in [json!(0), json!(-3), json!("soon"), json!(null), json!([1, 2]), json!({})] {
        assert_eq!(from(json!({ "skipRecentHours": bad }), None).skip_recent_hours, 0.0);
    }
    // 3.x reads it with Number(), so `true` is 1 (a guard of one hour, the safe side)
    // and a numeric string counts.
    assert_eq!(from(json!({ "skipRecentHours": true }), None).skip_recent_hours, 1.0);
    assert_eq!(from(json!({ "skipRecentHours": "6" }), None).skip_recent_hours, 6.0);
    assert_eq!(from(json!({ "skipRecentHours": 0.5 }), None).skip_recent_hours, 0.5);
}

#[test]
fn only_an_explicit_false_turns_quarantine_off() {
    assert!(!from(json!({ "autoQuarantine": false }), None).auto_quarantine);
    for kept in [json!(true), json!(null), json!("false"), json!(0)] {
        assert!(from(json!({ "autoQuarantine": kept }), None).auto_quarantine);
    }
}

#[test]
fn delete_now_only_comes_from_exactly_that_string() {
    assert_eq!(from(json!({ "deepCleanRemoval": "delete" }), None).removal, Removal::Delete);
    for safe in [json!("quarantine"), json!("Delete"), json!("permanent"), json!(true), json!(null)] {
        assert_eq!(from(json!({ "deepCleanRemoval": safe }), None).removal, Removal::Quarantine);
    }
}

#[test]
fn override_can_only_make_a_run_safer() {
    // The confirm bar may ask for either, for this run only.
    assert_eq!(from(json!({ "deepCleanRemoval": "quarantine" }), Some("delete")).removal, Removal::Delete);
    assert_eq!(from(json!({ "deepCleanRemoval": "delete" }), Some("quarantine")).removal, Removal::Quarantine);
    // A stray value is the saved setting, never a way to something worse.
    assert_eq!(from(json!({ "deepCleanRemoval": "quarantine" }), Some("permanent")).removal, Removal::Quarantine);
    assert_eq!(from(json!({ "deepCleanRemoval": "quarantine" }), Some("")).removal, Removal::Quarantine);
    assert_eq!(from(json!({ "deepCleanRemoval": "delete" }), Some("junk")).removal, Removal::Delete);
    // And it never touches the Recycle Bin choice.
    assert!(!from(json!({ "autoQuarantine": false }), Some("delete")).auto_quarantine);
}

#[test]
fn overwrite_passes_are_zero_unless_the_switch_is_exactly_true() {
    assert_eq!(from(json!({ "overwriteBeforeDelete": false, "overwritePasses": 3 }), None).overwrite_passes, 0);
    assert_eq!(from(json!({ "overwriteBeforeDelete": "true", "overwritePasses": 3 }), None).overwrite_passes, 0);
    assert_eq!(from(json!({ "overwriteBeforeDelete": true, "overwritePasses": 3 }), None).overwrite_passes, 3);
    assert_eq!(from(json!({ "overwriteBeforeDelete": true, "overwritePasses": 1 }), None).overwrite_passes, 1);
    // Anything else is the cheap one: a setting that silently becomes a
    // multi-hour job is worse than one that quietly does less.
    assert_eq!(from(json!({ "overwriteBeforeDelete": true, "overwritePasses": 7 }), None).overwrite_passes, 1);
    assert_eq!(from(json!({ "overwriteBeforeDelete": true }), None).overwrite_passes, 1);
    assert_eq!(from(json!({ "overwriteBeforeDelete": true, "overwritePasses": "3" }), None).overwrite_passes, 3);
}

#[test]
fn the_wipe_drive_is_a_bare_letter_or_nothing() {
    assert_eq!(from(json!({ "wipeDrive": "d:" }), None).wipe_drive.as_deref(), Some("D:"));
    assert_eq!(from(json!({ "wipeDrive": " E: " }), None).wipe_drive.as_deref(), Some("E:"));
    for bad in [json!(r"D:\"), json!("D:\\Wipe"), json!("DD:"), json!(""), json!(5), json!(null)] {
        assert_eq!(from(json!({ "wipeDrive": bad }), None).wipe_drive, None);
    }
    assert_eq!(from(json!({ "wipePasses": 3 }), None).wipe_passes, 3);
    assert_eq!(from(json!({ "wipePasses": 2 }), None).wipe_passes, 1);
}

#[test]
fn delete_locked_files_at_restart_only_for_exactly_true() {
    assert!(from(json!({ "deleteLockedFilesOnRestart": true }), None).delete_locked_on_restart);
    for off in [json!("true"), json!(1), json!(null), json!(false)] {
        assert!(!from(json!({ "deleteLockedFilesOnRestart": off }), None).delete_locked_on_restart);
    }
}

#[test]
fn the_hand_edited_file_cannot_smuggle_a_destructive_value_past_a_switch() {
    // The regression test's own case: strings where a boolean must be exactly true.
    let g = from(
        json!({ "overwriteBeforeDelete": "true", "deleteLockedFilesOnRestart": "true", "deepCleanRemoval": "DELETE" }),
        None,
    );
    assert_eq!(g.overwrite_passes, 0);
    assert!(!g.delete_locked_on_restart);
    assert_eq!(g.removal, Removal::Quarantine);
}

#[test]
fn no_cleaner_may_take_the_file_that_holds_the_quick_access_pins() {
    let recent = r"C:\Users\me\AppData\Roaming\Microsoft\Windows\Recent\AutomaticDestinations";
    assert!(is_excluded(&format!(r"{recent}\f01b4d95cf55d32a.automaticDestinations-ms"), &[], &[]));
    assert!(!is_excluded(&format!(r"{recent}\9b9cdc69c1c24e2b.automaticDestinations-ms"), &[], &[]));
}
