//! Key-write-time install dates, ported from 3.x's installDates.test.js and
//! checked against what 3.x's `/api/programs/install-dates` returned.

use prune_core::programs::dates::*;

#[test]
fn only_plausible_calendar_dates_survive() {
    assert_eq!(normalize_key_date("2026-08-19").as_deref(), Some("2026-08-19"));
    assert_eq!(normalize_key_date("2026-08-19T10:00:00").as_deref(), Some("2026-08-19"));
    assert_eq!(normalize_key_date("2026-08-19 10:00").as_deref(), Some("2026-08-19"));
    assert_eq!(normalize_key_date("  2026-08-19  ").as_deref(), Some("2026-08-19"));
    // 1601 is a FILETIME with nothing in it; 1899 and 1970 are other APIs' zero.
    for bad in ["1601-01-01", "1899-12-30", "1970-01-01", "1989-12-31", "yesterday", "2026-8-19", "2026-08-19x", ""] {
        assert_eq!(normalize_key_date(bad), None, "{bad:?}");
    }
}

#[test]
fn a_filetime_is_a_local_date() {
    // 2026-08-19 12:00 UTC is the 19th everywhere from UTC-12 to UTC+11.
    let ticks = 116_444_736_000_000_000u64 + 1_787_140_800 * 10_000_000;
    assert_eq!(filetime_to_local_date(ticks).as_deref(), Some("2026-08-19"));
    assert_eq!(filetime_to_local_date(0), None);
}

#[test]
fn system_time_converts_to_the_same_ticks() {
    let t = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_787_140_800);
    assert_eq!(system_time_to_ticks(t), Some(116_444_736_000_000_000 + 1_787_140_800 * 10_000_000));
}

#[cfg(windows)]
#[test]
#[ignore = "needs PRUNE_3X_DIR"]
fn matches_3x_for_every_program_it_filled() {
    let path = std::path::PathBuf::from(std::env::var_os("PRUNE_3X_DIR").expect("set PRUNE_3X_DIR"));
    let raw = std::fs::read(path.join("install-dates.json")).unwrap();
    let theirs: serde_json::Value = serde_json::from_slice(&raw).unwrap();
    let theirs = theirs["installDates"].as_object().unwrap();
    // Only programs 3.x's own snapshot listed: one installed since (Obsidian,
    // 2026-11-28) has a date 3.x never had the chance to give.
    let snapshot: serde_json::Value =
        serde_json::from_slice(&std::fs::read(path.join("programs.json")).unwrap()).unwrap();
    let known: std::collections::HashSet<&str> =
        snapshot["programs"].as_array().unwrap().iter().filter_map(|p| p["id"].as_str()).collect();
    let mut programs = prune_core::programs::registry::list_installed_programs();
    programs.retain(|p| known.contains(p.id.as_str()));
    let ours = resolve_install_dates(&programs);
    assert_eq!(ours.len(), theirs.len(), "the same programs get a date");
    for (id, date) in theirs {
        assert_eq!(ours.get(id).map(String::as_str), date.as_str(), "{id}");
    }
}
