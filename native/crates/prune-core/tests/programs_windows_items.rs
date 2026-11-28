//! Windows features and updates, and the collation the columns sort by,
//! ported from 3.x's windowsComponents.test.js and sortPrograms.test.js.

use std::cmp::Ordering;

use prune_core::programs::collate::{Mode, compare};
use prune_core::programs::model::Source;
use prune_core::programs::windows_items::*;

#[test]
fn features_are_rows_sorted_by_name_and_the_ones_windows_depends_on_are_protected() {
    let rows = feature_rows(&[
        ("NetFx4-AdvSrvs".into(), ".NET Framework 4.8 Advanced Services".into()),
        ("TelnetClient".into(), "Telnet Client".into()),
        ("Windows-Defender-Default-Definitions".into(), String::new()),
        ("bad name!".into(), "ignored".into()),
    ]);
    let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(
        names,
        [".NET Framework 4.8 Advanced Services", "Telnet Client", "Windows-Defender-Default-Definitions"]
    );
    assert_eq!(rows[1].id, "feature:TelnetClient");
    assert!(rows[0].feature_protected && rows[2].feature_protected && !rows[1].feature_protected);
    assert!(rows.iter().all(|r| r.source == Source::Feature && r.publisher == "Microsoft"));
}

#[test]
fn feature_names_follow_3xs_pattern_and_protection_ignores_case() {
    assert!(is_protected_feature("netfx4"));
    assert!(is_protected_feature("WINDOWS-DEFENDER-Foo"));
    assert!(!is_protected_feature("NetFx3"));
    let rows = feature_rows(&[
        ("-leading".into(), "x".into()),
        ("a.b_c-d".into(), String::new()),
        (String::new(), "x".into()),
        ("tr\u{e9}s".into(), "x".into()),
    ]);
    assert_eq!(rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["feature:a.b_c-d"]);
    assert_eq!(rows[0].name, "a.b_c-d", "no caption: the name stands in");
}

#[test]
fn updates_are_named_by_windows_own_word_and_listed_newest_first() {
    let rows = update_rows(&[
        ("KB5127648".into(), "Security Update".into(), Some("2026-08-01".into())),
        ("kb5127694".into(), String::new(), Some("2026-10-14".into())),
        ("Kb5127700".into(), "Mixed".into(), Some("2026-10-20".into())),
        ("KB12".into(), "too short".into(), None),
        ("Q123456".into(), "not a KB".into(), None),
    ]);
    assert_eq!(
        rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(),
        ["Mixed KB5127700", "KB5127694", "Security Update KB5127648"]
    );
    assert_eq!(rows[1].id, "update:KB5127694");
    assert_eq!(rows[0].id, "update:KB5127700", "mixed-case prefix, as 3.x's /i");
    assert_eq!(rows[2].install_date.as_deref(), Some("2026-08-01"));
}

#[test]
fn update_ids_take_six_to_eight_digits_and_a_missing_date_goes_last() {
    let rows = update_rows(&[
        ("KB123456".into(), "A".into(), None),
        ("KB123456789".into(), "nine digits".into(), Some("2026-01-01".into())),
        ("KB12345678".into(), "B".into(), Some("2020-01-01".into())),
        ("KB12345a".into(), "letter".into(), None),
        ("KB123457".into(), "C".into(), Some("2026-03-03".into())),
    ]);
    assert_eq!(
        rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        ["update:KB123457", "update:KB12345678", "update:KB123456"]
    );
}

#[test]
fn installed_on_comes_as_month_day_year_or_as_a_hex_filetime() {
    assert_eq!(parse_installed_on("8/19/2026").as_deref(), Some("2026-08-19"));
    assert_eq!(parse_installed_on("10/2/2026 12:00:00 AM").as_deref(), Some("2026-10-02"));
    assert_eq!(parse_installed_on("garbage"), None);
    assert_eq!(parse_installed_on("13/40/2026"), None);
    // 2026-08-19 12:00 UTC.
    let ticks = 116_444_736_000_000_000u64 + 1_787_140_800 * 10_000_000;
    assert_eq!(parse_installed_on(&format!("0x{ticks:016x}")).as_deref(), Some("2026-08-19"));
}

#[test]
fn a_date_that_does_not_exist_is_no_date() {
    // PowerShell's [datetime] cast throws on these, and 3.x's catch leaves null.
    assert_eq!(parse_installed_on("2/31/2026"), None);
    assert_eq!(parse_installed_on("2/29/2026"), None);
    assert_eq!(parse_installed_on("2/29/2028").as_deref(), Some("2028-02-29"));
    assert_eq!(parse_installed_on("2/29/2100"), None);
    assert_eq!(parse_installed_on("4/31/2026"), None);
    assert_eq!(parse_installed_on("0/5/2026"), None);
}

#[test]
fn collation_follows_the_columns_localecompare_options() {
    // Application / Company: sensitivity 'base', so case and accents do not separate.
    assert_eq!(compare("alpha", "ALPHA", Mode::Base), Ordering::Equal);
    assert_eq!(compare("Zeta", "alpha", Mode::Base), Ordering::Greater);
    assert_eq!(compare("Älpha", "Alpha", Mode::Base), Ordering::Equal);
    // Version: digit runs are numbers, not text.
    assert_eq!(compare("1.9", "1.10", Mode::Numeric), Ordering::Less);
    assert_eq!(compare("2026.08.19", "2026.08.9", Mode::Numeric), Ordering::Greater);
    assert_eq!(compare("1.9", "1.10", Mode::Default), Ordering::Greater, "as text, 9 sorts after 1");
}

/// Windows' own `CompareStringEx` ordered punctuation, hyphens and ligatures
/// differently from `localeCompare` (136 of 3,201 real names moved), so the
/// columns use the ICU collator `localeCompare` runs on. The expectations
/// below are Node's own answers.
#[cfg(windows)]
#[test]
fn punctuation_ligatures_and_spaces_order_as_localecompare_does() {
    let mut words = [
        "x-y",
        "xy",
        "x y",
        "_x",
        "-x",
        "#1",
        "(x)",
        "Chocolatey Core",
        "Chocolatey .NET",
        "ChocolateyX",
        "oe",
        "\u{153}",
        "ss",
        "\u{df}",
        "a",
        "A",
    ];
    words.sort_by(|a, b| compare(a, b, Mode::Default));
    assert_eq!(
        words,
        [
            "_x",
            "-x",
            "(x)",
            "#1",
            "a",
            "A",
            "Chocolatey .NET",
            "Chocolatey Core",
            "ChocolateyX",
            "oe",
            "\u{153}",
            "ss",
            "\u{df}",
            "x y",
            "x-y",
            "xy"
        ]
    );
    assert_eq!(compare("a", "A", Mode::Default), Ordering::Less, "lower case first when only case differs");
    assert_eq!(compare("A", "a", Mode::Default), Ordering::Greater);
    assert_eq!(compare("ss", "\u{df}", Mode::Base), Ordering::Equal);
    assert_eq!(compare("7-Zip", "7zip", Mode::Base), Ordering::Less);
    assert_eq!(compare("7-Zip", "7 Zip", Mode::Base), Ordering::Greater);
}

#[cfg(windows)]
#[test]
fn matches_3x_on_this_machine() {
    let Some(dir) = std::env::var_os("PRUNE_3X_DIR").map(std::path::PathBuf::from) else { return };
    let read = |f: &str| -> serde_json::Value { serde_json::from_slice(&std::fs::read(dir.join(f)).unwrap()).unwrap() };

    let features = list_windows_features();
    let theirs = read("windows-features.json");
    let want = theirs["features"].as_array().unwrap();
    assert_eq!(
        features.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(),
        want.iter().map(|f| f["id"].as_str().unwrap()).collect::<Vec<_>>()
    );
    for (f, w) in features.iter().zip(want) {
        assert_eq!(
            (f.name.as_str(), f.feature_protected),
            (w["name"].as_str().unwrap(), w["protected"].as_bool().unwrap())
        );
    }

    let updates = list_windows_updates();
    let theirs = read("windows-updates.json");
    let want = theirs["updates"].as_array().unwrap();
    assert_eq!(updates.len(), want.len());
    for (u, w) in updates.iter().zip(want) {
        assert_eq!((u.id.as_str(), u.name.as_str()), (w["id"].as_str().unwrap(), w["name"].as_str().unwrap()));
        assert_eq!(u.install_date.as_deref(), w["installDate"].as_str(), "{}", u.id);
    }
}
