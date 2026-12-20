//! The table's rules, ported from 3.x's sortPrograms.test.js,
//! recentPrograms.test.js, batchSelection.test.js, sizeBadgeTone.test.js,
//! formatBytes.test.js, iconTileLetter.test.js, programTileColor.test.js and
//! ProgramList.*.render.test.jsx.

use std::collections::HashSet;

use prune_core::programs::hidden::program_hide_key;
use prune_core::programs::model::*;
use prune_core::programs::view::*;
use prune_core::settings::SizeUnits;

fn p(id: &str, name: &str) -> Program {
    Program {
        id: id.into(),
        name: name.into(),
        publisher: "Acme".into(),
        uninstall_string: Some(r"C:\a\u.exe".into()),
        ..Program::default()
    }
}

fn sized(id: &str, bytes: Option<u64>) -> Program {
    Program { size_bytes: bytes, ..p(id, id) }
}

fn order(list: &[Program], column: SortColumn, direction: Direction, today: i64) -> Vec<String> {
    let refs: Vec<&Program> = list.iter().collect();
    sort_indices(&refs, SortState { column, direction }, today).into_iter().map(|i| list[i].id.clone()).collect()
}

const TODAY: i64 = 20_000;

#[test]
fn day_numbers_and_dates() {
    assert_eq!(day_number(1970, 1, 1), 0);
    assert_eq!(day_number(2000, 3, 1) - day_number(2000, 2, 28), 2, "2000 is a leap year");
    assert_eq!(parse_install_date("2026-08-19"), Some((2026, 8, 19)));
    // Squirrel's minutes where the month belongs, and impossible days, are no date.
    for bad in ["2026-25-15", "2026-02-30", "2026-8-19", "20260819", ""] {
        assert_eq!(parse_install_date(bad), None, "{bad}");
    }
}

#[test]
fn new_means_the_last_seven_whole_days() {
    let on = |days_ago: i64| {
        let n = TODAY - days_ago;
        // Turn a day number back into a date by search: the window only needs day numbers.
        let (mut y, mut m, mut d) = (1970, 1, 1);
        while day_number(y, m, d) < n {
            d += 1;
            if parse_install_date(&format!("{y:04}-{m:02}-{d:02}")).is_none() {
                d = 1;
                m += 1;
                if m > 12 {
                    m = 1;
                    y += 1;
                }
            }
        }
        Program { install_date: Some(format!("{y:04}-{m:02}-{d:02}")), ..p("x", "x") }
    };
    assert!(is_recently_installed(&on(0), TODAY));
    assert!(is_recently_installed(&on(7), TODAY));
    assert!(!is_recently_installed(&on(8), TODAY));
    assert!(!is_recently_installed(&p("none", "none"), TODAY), "no date is never new");
    assert!(!is_recently_installed(&Program { install_date: Some("2026-25-15".into()), ..p("bad", "bad") }, TODAY));
}

#[test]
fn unknown_sizes_sink_in_both_directions() {
    let list = [sized("small", Some(10)), sized("unknown", None), sized("big", Some(1_000)), sized("zero", Some(0))];
    assert_eq!(order(&list, SortColumn::SizeBytes, Direction::Desc, TODAY), ["big", "small", "zero", "unknown"]);
    assert_eq!(order(&list, SortColumn::SizeBytes, Direction::Asc, TODAY), ["zero", "small", "big", "unknown"]);
}

#[test]
fn names_ignore_case_versions_compare_as_numbers_and_ties_keep_their_order() {
    let named = [p("b", "banana"), p("a", "Apple"), p("c", "apple")];
    assert_eq!(
        order(&named, SortColumn::Name, Direction::Asc, TODAY),
        ["a", "c", "b"],
        "Apple and apple tie, keeping arrival order"
    );
    let versions: Vec<Program> = ["1.10", "1.9", ""]
        .iter()
        .enumerate()
        .map(|(i, v)| Program { version: (*v).into(), ..p(&i.to_string(), "x") })
        .collect();
    assert_eq!(order(&versions, SortColumn::Version, Direction::Asc, TODAY), ["1", "0", "2"]);
}

#[test]
fn the_new_column_brings_new_rows_to_the_top_newest_first_and_never_treats_undated_as_unknown() {
    let dated = |id: &str, date: &str| Program { install_date: Some(date.into()), ..p(id, id) };
    // Day 20000 is 2024-10-04.
    let list = [
        dated("old", "2020-01-01"),
        p("undated", "undated"),
        dated("newer", "2024-10-03"),
        dated("newest", "2024-10-04"),
    ];
    assert_eq!(order(&list, SortColumn::Recent, Direction::Desc, TODAY), ["newest", "newer", "old", "undated"]);
    assert_eq!(order(&list, SortColumn::Recent, Direction::Asc, TODAY), ["undated", "old", "newer", "newest"]);
}

#[test]
fn a_header_click_reverses_or_picks_the_direction_people_want() {
    let start = SortState::default();
    assert_eq!((start.column, start.direction), (SortColumn::SizeBytes, Direction::Desc));
    assert_eq!(next_sort_state(start, SortColumn::SizeBytes).direction, Direction::Asc);
    assert_eq!(next_sort_state(start, SortColumn::Name).direction, Direction::Asc);
    assert_eq!(next_sort_state(start, SortColumn::InstallDate).direction, Direction::Desc);
    assert_eq!(next_sort_state(start, SortColumn::Recent).direction, Direction::Desc);
}

fn lists() -> Lists {
    let mut broken = p("broken", "Broken Thing");
    broken.health = Some(Health { orphaned: true, ..Health::default() });
    let mut unsigned = p("unsigned", "Unsigned Tool");
    unsigned.signature = Some(Signature { status: SigStatus::Unsigned, signer: None });
    let mut tampered = p("tampered", "Tampered");
    tampered.signature = Some(Signature { status: SigStatus::Broken, signer: Some("X".into()) });
    let store = Program {
        source: Source::Store,
        size_bytes: Some(3),
        package_full_name: Some("S_1".into()),
        non_removable: Some(false),
        ..p("store:s", "Store App")
    };
    let choco =
        Program { source: Source::Chocolatey, chocolatey_id: Some("c".into()), ..p("chocolatey:c", "Choco Pkg") };
    let managed = Program { chocolatey_id: Some("python".into()), ..p("py", "Python") };
    Lists {
        programs: vec![
            Program { size_bytes: Some(20), publisher: "Valve".into(), ..p("steam", "Steam") },
            broken,
            unsigned,
            tampered,
            store,
            choco,
            managed,
        ],
        extensions: vec![Program { source: Source::Extension, ..p("ext", "uBlock Origin") }],
        unregistered: vec![Program { source: Source::Unregistered, ..p("unregistered:x", "OldTool") }],
        windows_items: vec![
            Program { source: Source::Feature, ..p("feature:a", "Telnet") },
            Program { source: Source::Update, ..p("update:KB1", "KB1") },
        ],
        other_users: Vec::new(),
    }
}

fn controls<'a>(filter: Filter, query: &'a str, hidden: &'a HashSet<String>) -> Controls<'a> {
    Controls { filter, query, sort: SortState::default(), show_hidden: false, hidden, today: TODAY }
}

#[test]
fn chips_count_what_they_filter_and_extensions_stay_out_of_all() {
    let l = lists();
    let c = chip_counts(&l);
    assert_eq!(
        (c.store, c.chocolatey, c.extensions, c.unregistered, c.windows, c.other_users, c.unsigned, c.broken),
        (1, 2, 1, 1, 2, 0, 2, 1)
    );
    let none = HashSet::new();
    let all = visible(&l, &controls(Filter::All, "", &none));
    assert_eq!(all.rows.len(), 7);
    assert!(!all.narrowed);
    let ext = visible(&l, &controls(Filter::Extensions, "", &none));
    assert_eq!((ext.rows.len(), ext.shown_of, ext.narrowed), (1, 1, true));
    assert_eq!(visible(&l, &controls(Filter::Chocolatey, "", &none)).rows.len(), 2);
    assert_eq!(visible(&l, &controls(Filter::Unsigned, "", &none)).rows.len(), 2);
    assert_eq!(visible(&l, &controls(Filter::Broken, "", &none)).rows.len(), 1);
}

#[test]
fn the_search_reads_the_name_and_the_publisher_and_the_total_follows_it() {
    let l = lists();
    let none = HashSet::new();
    let by_publisher = visible(&l, &controls(Filter::All, "  VALVE ", &none));
    assert_eq!(by_publisher.rows, [0]);
    assert_eq!((by_publisher.total_bytes, by_publisher.narrowed, by_publisher.in_filter), (20, true, 7));
    assert!(visible(&l, &controls(Filter::All, "zzz", &none)).rows.is_empty());
}

#[test]
fn a_hidden_program_leaves_the_rows_the_total_and_the_count_until_shown() {
    let l = lists();
    let hidden: HashSet<String> = [program_hide_key(&l.programs[0]).unwrap()].into();
    let mut c = controls(Filter::All, "", &hidden);
    let v = visible(&l, &c);
    assert_eq!((v.rows.len(), v.hidden_count, v.narrowed, v.total_bytes), (6, 1, true, 3));
    c.show_hidden = true;
    let v = visible(&l, &c);
    assert_eq!((v.rows.len(), v.total_bytes), (7, 23));
}

fn reason(program: &Program) -> Option<BatchReason> {
    batch_ineligible_reason(program)
}

#[test]
fn only_what_can_run_unattended_may_be_ticked() {
    let l = lists();
    assert_eq!(reason(&l.programs[0]), None);
    assert_eq!(reason(&l.programs[1]), Some(BatchReason::Orphaned));
    assert_eq!(reason(&l.extensions[0]), Some(BatchReason::Extension));
    assert_eq!(reason(&l.unregistered[0]), Some(BatchReason::Unregistered));
    assert_eq!(reason(&l.windows_items[0]), Some(BatchReason::Windows));
    assert_eq!(reason(&l.programs[5]), Some(BatchReason::Chocolatey));
    assert_eq!(reason(&Program { uninstall_string: None, ..p("n", "n") }), Some(BatchReason::NoCommand));
    // A Store app: only when Windows said, explicitly, that it may be removed.
    assert_eq!(reason(&l.programs[4]), None);
    let store = |non_removable, full: Option<&str>| Program {
        source: Source::Store,
        non_removable,
        package_full_name: full.map(Into::into),
        ..p("s", "s")
    };
    assert_eq!(reason(&store(Some(true), Some("x"))), Some(BatchReason::StoreProtected));
    assert_eq!(reason(&store(None, Some("x"))), Some(BatchReason::StoreUnknown));
    assert_eq!(reason(&store(Some(false), None)), Some(BatchReason::StoreNoPackage));
    assert_eq!(BatchReason::Orphaned.key(), "applications.batchReasons.orphaned");
}

#[test]
fn a_selections_total_counts_unknown_sizes_apart() {
    let (a, b, c) = (sized("a", Some(100)), sized("b", None), sized("c", Some(50)));
    assert_eq!(batch_summary(&[&a, &b, &c]), (3, 150, 1));
}

#[test]
fn size_bands_ramp_to_amber_and_never_past_it() {
    const GB: u64 = 1 << 30;
    assert_eq!(size_tone(None), Tone::Low);
    assert_eq!(size_tone(Some(249 << 20)), Tone::Low);
    assert_eq!(size_tone(Some(250 << 20)), Tone::Moderate);
    assert_eq!(size_tone(Some(2 * GB)), Tone::High);
    assert_eq!(size_tone(Some(15 * GB)), Tone::Peak);
}

#[test]
fn sizes_read_the_way_explorer_does_and_the_people_choose() {
    let w = |b| format_bytes(Some(b), SizeUnits::Windows);
    assert_eq!(format_bytes(None, SizeUnits::Windows), "\u{2014}");
    assert_eq!(w(0), "0 B");
    assert_eq!(w(512), "512 B");
    assert_eq!(w(20_000_000_000), "18.6 GB");
    assert_eq!(w(32 * (1 << 30)), "32 GB");
    assert_eq!(w(1536), "1.5 KB");
    assert_eq!(format_bytes(Some(1_000_000_000), SizeUnits::Decimal), "1 GB");
    assert_eq!(format_bytes(Some(1_000_000_000), SizeUnits::Windows), "953.7 MB");
    assert_eq!(format_bytes(Some(1 << 30), SizeUnits::Binary), "1 GiB");
    assert_eq!(w(u64::MAX), "16777216 TB", "past the last unit the figure grows, the label does not run off");
}

#[test]
fn the_tile_letter_skips_a_vendor_word_only_when_the_publisher_confirms_it() {
    assert_eq!(tile_letter("Microsoft Visual C++ Redistributable", "Microsoft Corporation"), 'V');
    assert_eq!(tile_letter("Windows Desktop Runtime", "Microsoft Corporation"), 'W');
    assert_eq!(
        tile_letter("Discord", "Discord Inc."),
        'D',
        "named exactly after its publisher: the vendor word IS the name"
    );
    assert_eq!(tile_letter("Epic Games Launcher", "Epic Games, Inc."), 'G');
    assert_eq!(tile_letter("Unknown Thing", "Unknown Publisher"), 'U');
    assert_eq!(tile_letter("  ", ""), '?');
    assert_eq!(tile_letter("7-Zip", "Igor Pavlov"), '7');
}

#[test]
fn tile_colours_are_stable_and_every_one_is_readable() {
    let colors = tile_colors();
    assert!(colors.len() >= 14 && colors.len() <= 16);
    assert_eq!(tile_color("Steam"), tile_color("  STEAM "));
    // The 3.x test pins the hash: FNV-1a over UTF-16 units.
    let all: HashSet<[u8; 3]> =
        ["Steam", "Brave", "Warframe", "VALORANT", "MuMuPlayer", "Python"].iter().map(|n| tile_color(n)).collect();
    assert!(all.len() >= 3, "names spread over the palette");
}

#[test]
fn a_date_is_written_as_given_in_the_persons_own_format() {
    let shown = format_short_date("2026-08-19").unwrap();
    assert!(shown.contains("19") && (shown.contains("2026") || shown.contains("26")), "{shown}");
    assert_eq!(format_short_date("2026-25-15"), None);
    assert_eq!(format_short_date(""), None);
}

#[test]
fn day_numbers_turn_back_into_the_same_dates() {
    for (y, m, d) in [(1970, 1, 1), (2000, 2, 29), (2024, 10, 4), (2026, 12, 31), (1999, 3, 1)] {
        assert_eq!(parse_install_date(&date_from_day_number(day_number(y, m, d))), Some((y, m, d)));
    }
    assert_eq!(date_from_day_number(20_000), "2024-10-04");
}

/* ---- ported from 3.x: sortPrograms.test.js ---- */

fn full(id: &str, name: &str, publisher: &str, version: &str, size: Option<u64>, date: Option<&str>) -> Program {
    Program {
        id: id.into(),
        name: name.into(),
        publisher: publisher.into(),
        version: version.into(),
        size_bytes: size,
        install_date: date.map(Into::into),
        ..Program::default()
    }
}

fn three() -> [Program; 3] {
    [
        full("a", "Zebra", "Acme", "1.0", Some(100), Some("2024-01-01")),
        full("b", "apple", "Zed Corp", "2.0", None, None),
        full("c", "Mango", "Beta", "1.5", Some(5000), Some("2026-06-15")),
    ]
}

#[test]
fn sorts_by_name_ignoring_case_by_size_by_date_and_by_publisher() {
    let l = three();
    assert_eq!(order(&l, SortColumn::Name, Direction::Asc, TODAY), ["b", "c", "a"]);
    assert_eq!(order(&l, SortColumn::SizeBytes, Direction::Desc, TODAY), ["c", "a", "b"]);
    assert_eq!(order(&l, SortColumn::InstallDate, Direction::Desc, TODAY), ["c", "a", "b"]);
    assert_eq!(order(&l, SortColumn::Publisher, Direction::Asc, TODAY), ["a", "c", "b"]);
}

#[test]
fn unknown_values_stay_at_the_end_in_both_directions_for_every_column() {
    let l = three();
    for direction in [Direction::Asc, Direction::Desc] {
        assert_eq!(order(&l, SortColumn::SizeBytes, direction, TODAY).last().unwrap(), "b");
        assert_eq!(order(&l, SortColumn::InstallDate, direction, TODAY).last().unwrap(), "b");
    }
    // A blank version and a missing architecture are unknown too.
    let blank = [Program { version: String::new(), ..p("v0", "x") }, Program { version: "1".into(), ..p("v1", "y") }];
    for direction in [Direction::Asc, Direction::Desc] {
        assert_eq!(order(&blank, SortColumn::Version, direction, TODAY), ["v1", "v0"]);
        let arch = [p("none", "n"), Program { architecture: Some(Arch::Bits64), ..p("x64", "m") }];
        assert_eq!(order(&arch, SortColumn::Architecture, direction, TODAY), ["x64", "none"]);
    }
}

#[test]
fn sorting_never_changes_the_list_it_is_given() {
    let l = three();
    let before: Vec<String> = l.iter().map(|x| x.id.clone()).collect();
    let _ = order(&l, SortColumn::Name, Direction::Desc, TODAY);
    assert_eq!(l.iter().map(|x| x.id.clone()).collect::<Vec<_>>(), before);
}

// Fixed clock: 3 September 2026. The window is seven whole days, so 27/08 is still new and 26/08 is not.
fn sept_3() -> i64 {
    day_number(2026, 9, 3)
}

fn dated(id: &str, date: Option<&str>) -> Program {
    Program { install_date: date.map(Into::into), ..p(id, id) }
}

#[test]
fn the_new_column_against_a_fixed_clock() {
    let list = [
        dated("old", Some("2025-01-04")),
        dated("newer", Some("2026-09-02")),
        dated("undated", None),
        dated("newest", Some("2026-09-03")),
    ];
    assert_eq!(order(&list, SortColumn::Recent, Direction::Desc, sept_3()), ["newest", "newer", "old", "undated"]);
    assert_eq!(order(&list, SortColumn::Recent, Direction::Asc, sept_3()), ["undated", "old", "newer", "newest"]);
    // A missing date is not-new rather than unknown: it is below the dated ones.
    let two = [dated("undated", None), dated("old", Some("2020-01-01"))];
    assert_eq!(order(&two, SortColumn::Recent, Direction::Desc, sept_3()), ["old", "undated"]);
}

#[test]
fn a_header_click_in_every_direction() {
    let by = |column, direction| SortState { column, direction };
    assert_eq!(
        next_sort_state(by(SortColumn::Name, Direction::Asc), SortColumn::SizeBytes),
        by(SortColumn::SizeBytes, Direction::Desc)
    );
    assert_eq!(
        next_sort_state(by(SortColumn::SizeBytes, Direction::Desc), SortColumn::Name),
        by(SortColumn::Name, Direction::Asc)
    );
    assert_eq!(
        next_sort_state(by(SortColumn::Name, Direction::Asc), SortColumn::Recent),
        by(SortColumn::Recent, Direction::Desc)
    );
    assert_eq!(
        next_sort_state(by(SortColumn::Name, Direction::Asc), SortColumn::Name),
        by(SortColumn::Name, Direction::Desc)
    );
    assert_eq!(
        next_sort_state(by(SortColumn::Name, Direction::Desc), SortColumn::Name),
        by(SortColumn::Name, Direction::Asc)
    );
    for column in [SortColumn::Version, SortColumn::Architecture, SortColumn::Publisher] {
        assert_eq!(next_sort_state(SortState::default(), column).direction, Direction::Asc);
    }
}

/* ---- ported from 3.x: recentPrograms.test.js ---- */

#[test]
fn a_week_on_a_fixed_clock() {
    let new = |date: &str| is_recently_installed(&dated("x", Some(date)), sept_3());
    assert!(new("2026-09-02"));
    assert!(!new("2026-07-20"));
    // The split seen on the owner's machine: 27/08 to 02/09 new, 17/08 and last year not.
    let flagged: Vec<&str> =
        [("brave", "2026-09-02"), ("spotify", "2026-08-27"), ("wuthering", "2026-08-17"), ("steam", "2025-07-20")]
            .into_iter()
            .filter(|(_, date)| new(date))
            .map(|(id, _)| id)
            .collect();
    assert_eq!(flagged, ["brave", "spotify"]);
    // Whole days: the 27th is the first day in, the 26th the first out.
    assert!(new("2026-08-27"));
    assert!(!new("2026-08-26"));
    assert_eq!(RECENT_DAYS, 7);
}

#[test]
fn nothing_unreadable_is_ever_new() {
    for bad in ["nonsense", "2 September 2026", "", "2026-59-13", "2025-02-30"] {
        assert!(!is_recently_installed(&dated("x", Some(bad)), sept_3()), "{bad}");
    }
    assert!(!is_recently_installed(&dated("x", None), sept_3()));
    assert_eq!(parse_install_date("2025-02-28"), Some((2025, 2, 28)));
    assert_eq!(parse_install_date("2026-09-02"), Some((2026, 9, 2)));
    assert_eq!(parse_install_date("2024-02-29"), Some((2024, 2, 29)));
    assert_eq!(parse_install_date("2100-02-29"), None, "2100 is not a leap year");
}

/* ---- ported from 3.x: batchSelection.test.js ---- */

fn orphan() -> Program {
    Program {
        health: Some(Health {
            orphaned: true,
            reason: Some("Its uninstaller is missing.".into()),
            ..Health::default()
        }),
        ..p("b", "Dead")
    }
}

#[test]
fn a_working_program_may_be_batched_and_a_dead_or_commandless_one_may_not() {
    let ok = Program { size_bytes: Some(100), ..p("a", "Good") };
    assert!(can_batch(&ok));
    assert_eq!(batch_ineligible_reason(&ok), None);
    assert!(!can_batch(&orphan()));
    assert_eq!(batch_ineligible_reason(&orphan()), Some(BatchReason::Orphaned));
    let none = Program { uninstall_string: None, ..p("c", "No Command") };
    assert!(!can_batch(&none));
    assert_eq!(batch_ineligible_reason(&none), Some(BatchReason::NoCommand));
}

#[test]
fn a_summary_counts_totals_and_handles_nothing() {
    let (a, b) = (sized("a", Some(100)), sized("d", Some(400)));
    assert_eq!(batch_summary(&[&a, &b]), (2, 500, 0));
    assert_eq!(batch_summary(&[]), (0, 0, 0));
}

#[test]
fn a_store_app_in_a_batch() {
    let store = |non_removable: Option<bool>, full: Option<&str>| Program {
        source: Source::Store,
        non_removable,
        package_full_name: full.map(Into::into),
        ..p("store:calc", "Calculator")
    };
    let full_name = Some("Microsoft.WindowsCalculator_11.2210.0.0_x64__8wekyb3d8bbwe");
    // Never rejected for lacking an uninstall command, which it never has.
    let app = Program { uninstall_string: None, ..store(Some(false), full_name) };
    assert!(can_batch(&app));
    assert_eq!(batch_ineligible_reason(&store(Some(true), full_name)), Some(BatchReason::StoreProtected));
    assert!(!can_batch(&store(None, full_name)));
    // An empty package name is no package name, as in 3.x (`!program.packageFullName`).
    assert_eq!(batch_ineligible_reason(&store(Some(false), Some(""))), Some(BatchReason::StoreNoPackage));
    assert!(!can_batch(&store(Some(false), None)));
}

#[test]
fn every_new_kind_of_row_stays_out_of_a_batch_and_a_chocolatey_tagged_program_stays_in() {
    for source in [
        Source::Chocolatey,
        Source::Unregistered,
        Source::Feature,
        Source::Update,
        Source::OtherUser,
        Source::Extension,
    ] {
        assert!(!can_batch(&Program { source, ..p("x", "x") }), "{source:?}");
    }
    assert_eq!(
        batch_ineligible_reason(&Program { source: Source::OtherUser, ..p("x", "x") }),
        Some(BatchReason::OtherUser)
    );
    assert!(can_batch(&Program { chocolatey_id: Some("python".into()), ..p("py", "Python") }));
    // A broken extension is a broken entry first, as in 3.x's order of checks.
    assert_eq!(
        batch_ineligible_reason(&Program { source: Source::Extension, ..orphan() }),
        Some(BatchReason::Orphaned)
    );
}

#[test]
fn every_reason_names_its_catalog_key() {
    use BatchReason::*;
    let keys = [
        (Orphaned, "orphaned"),
        (Extension, "extension"),
        (StoreNoPackage, "storeNoPackage"),
        (StoreProtected, "storeProtected"),
        (StoreUnknown, "storeUnknown"),
        (NoCommand, "noCommand"),
        (Chocolatey, "chocolatey"),
        (Unregistered, "unregistered"),
        (Windows, "windows"),
        (OtherUser, "otherUser"),
    ];
    for (reason, id) in keys {
        assert_eq!(reason.key(), format!("applications.batchReasons.{id}"));
    }
}

/* ---- ported from 3.x: sizeBadgeTone.test.js ---- */

#[test]
fn every_band_edge() {
    const MB: u64 = 1 << 20;
    const GB: u64 = 1 << 30;
    assert_eq!((size_tone(Some(50 * MB)), size_tone(Some(200 * MB))), (Tone::Low, Tone::Low));
    assert_eq!((size_tone(Some(250 * MB)), size_tone(Some(GB))), (Tone::Moderate, Tone::Moderate));
    assert_eq!((size_tone(Some(2 * GB - 1)), size_tone(Some(10 * GB))), (Tone::Moderate, Tone::High));
    assert_eq!((size_tone(Some(15 * GB - 1)), size_tone(Some(80 * GB))), (Tone::High, Tone::Peak));
    assert_eq!(size_tone(Some(0)), Tone::Low);
}

/* ---- ported from 3.x: formatBytes.test.js ---- */

#[test]
fn bytes_in_every_mode_pinned_against_3x_output() {
    // Each expected string was produced by 3.x's own formatBytes.
    let cases: [(u64, SizeUnits, &str); 15] = [
        (999, SizeUnits::Decimal, "999 B"),
        (1000, SizeUnits::Decimal, "1 KB"),
        (1450, SizeUnits::Decimal, "1.4 KB"),
        (1_000_000_000, SizeUnits::Decimal, "1 GB"),
        (1_000_000_000_000_000, SizeUnits::Decimal, "1000 TB"),
        (1023, SizeUnits::Windows, "1023 B"),
        (1280, SizeUnits::Windows, "1.3 KB"),
        (1792, SizeUnits::Windows, "1.8 KB"),
        (2304, SizeUnits::Windows, "2.3 KB"),
        (1_048_575, SizeUnits::Windows, "1024 KB"),
        (1_125_855_926_377_513, SizeUnits::Windows, "1024 TB"),
        (1_000_000_000_000, SizeUnits::Windows, "931.3 GB"),
        (1 << 30, SizeUnits::Decimal, "1.1 GB"),
        (3 << 50, SizeUnits::Binary, "3072 TiB"),
        (2 << 10, SizeUnits::Binary, "2 KiB"),
    ];
    for (bytes, units, expected) in cases {
        assert_eq!(format_bytes(Some(bytes), units), expected, "{bytes} {units:?}");
    }
    assert_eq!(format_bytes(Some(2 << 40), SizeUnits::Windows), "2 TB");
    assert_eq!(format_bytes(Some(2000), SizeUnits::Decimal), "2 KB");
    assert_eq!(format_bytes(Some((29.4 * f64::from(1u32 << 30)) as u64), SizeUnits::Windows), "29.4 GB");
    assert_eq!(format_bytes(Some((29.4 * f64::from(1u32 << 30)) as u64), SizeUnits::Binary), "29.4 GiB");
    assert_eq!(format_bytes(Some((1.25 * 1024.0 * 1024.0) as u64), SizeUnits::Windows), "1.3 MB");
}

/* ---- ported from 3.x: iconTileLetter.test.js ---- */

#[test]
fn the_tile_letter_in_full() {
    let l = tile_letter;
    assert_eq!(l("Microsoft Visual C++ 2013 Redistributable (x64)", "Microsoft Corporation"), 'V');
    assert_eq!(l("Microsoft Windows Desktop Runtime - 9.0.19 (x64)", "Microsoft Corporation"), 'W');
    assert_eq!(l("Microsoft ASP.NET Core 9.0.19 - Shared Framework", "Microsoft Corporation"), 'A');
    assert_eq!(l("Microsoft GameInput", "Microsoft Corporation"), 'G');
    assert_eq!(l("Microsoft .NET SDK 9.0.317 (x64)", "Microsoft Corporation"), 'N', "punctuation is skipped");
    assert_eq!(l("Windows Software Development Kit", "Microsoft Corporation"), 'W');
    assert_eq!(l("PowerShell 7.6.5.0-x64", "Microsoft Corporation"), 'P');
    assert_eq!(l("SharePoint Client Components", "Microsoft Corporation"), 'S');
    assert_eq!(l("Viber", "Viber Media"), 'V');
    assert_eq!(l("Microsoft", "Microsoft Corporation"), 'M');
    assert_eq!(l("Unknown Device Driver", "Unknown Publisher"), 'U');
    assert_eq!(l("Microsoft Windows Application Compatibility Fix Database", "Unknown Publisher"), 'M');
    assert_eq!(l("GitHub CLI", "GitHub, Inc."), 'C');
    assert_eq!(l("uv", "Astral Software Inc."), 'U');
    assert_eq!(l("microsoft visual studio", "MICROSOFT CORPORATION"), 'V');
    assert_eq!(l("", "Microsoft"), '?');
    assert_eq!(l("...", ""), '?');
    assert_eq!(l("RtkAudUService", ""), 'R');
    assert_eq!(l("Discord", ""), 'D');
}

/* ---- ported from 3.x: programTileColor.test.js ---- */

fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    // Written independently of the module's own copy so this is a real check.
    let lum = |c: [u8; 3]| {
        let ch = |v: u8| {
            let v = f64::from(v) / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(c[0]) + 0.7152 * ch(c[1]) + 0.0722 * ch(c[2])
    };
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[test]
fn every_tile_colour_is_legible_and_distinct() {
    let colors = tile_colors();
    // 3.x's own list holds 16: all of the palette clears 4.5:1 against the ink.
    assert_eq!(colors.len(), 16);
    for c in &colors {
        assert!(contrast(*c, TILE_INK) >= 4.5, "{c:?}");
    }
    assert_eq!(colors.iter().collect::<HashSet<_>>().len(), colors.len());
}

#[test]
fn tile_colours_match_3x_for_the_same_names() {
    // Produced by 3.x's tileColor (FNV-1a over UTF-16 units of the trimmed, lower-cased name).
    let hex = |h: u32| [(h >> 16) as u8, (h >> 8) as u8, h as u8];
    let cases = [
        ("Steam", 0xd9b03a),
        ("Brave", 0x4a92e0),
        ("Warframe", 0xe08a3c),
        ("VALORANT", 0x3fbf95),
        ("MuMuPlayer", 0xc47a5a),
        ("Python", 0xd95f9e),
        ("7-Zip", 0xa8bf3f),
        ("\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{30d7}\u{30ed}\u{30b0}\u{30e9}\u{30e0}", 0x6d7fe0),
        ("\u{1f600} Smile", 0xc47a5a), // an astral character hashes as two UTF-16 units
        ("", 0x3bb3c4),
    ];
    for (name, color) in cases {
        assert_eq!(tile_color(name), hex(color), "{name:?}");
    }
}

#[test]
fn tile_colours_separate_a_wall_of_identical_programs() {
    let runtimes = [
        "Microsoft Windows Desktop Runtime - 9.0.19 (x64)",
        "Microsoft Windows Desktop Runtime - 8.0.30 (x64)",
        "Microsoft Windows Desktop Runtime - 8.0.30 (x86)",
        "Microsoft Windows Desktop Runtime - 6.0.36 (x64)",
        "Microsoft Windows Desktop Runtime - 5.0.16 (x64)",
    ];
    assert!(runtimes.iter().map(|n| tile_color(n)).collect::<HashSet<_>>().len() > 1);
    let versions: Vec<String> = (0..12).map(|i| format!("Microsoft Visual C++ 20{} Redistributable", 10 + i)).collect();
    assert!(versions.iter().map(|n| tile_color(n)).collect::<HashSet<_>>().len() >= 5);
    assert!(tile_colors().contains(&tile_color("x")));
}

/* ---- ported from 3.x: ProgramList.*.render.test.jsx, applicationsSummary.test.js ---- */

fn three_apps() -> Lists {
    let mb = |n: u64| Some(n * 1024 * 1024);
    let key = r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\";
    let app = |id: &str, name: &str, publisher: &str, size| Program {
        publisher: publisher.into(),
        size_bytes: size,
        registry_key: Some(format!("{key}{id}")),
        ..p(id, name)
    };
    Lists {
        programs: vec![
            app("Toolbar", "Search Toolbar", "Ads Inc", mb(3)),
            app("Editor", "Text Editor", "Writer", mb(5)),
            app("Driver", "Printer Driver", "Print Co", mb(1)),
        ],
        ..Lists::default()
    }
}

#[test]
fn a_hidden_program_narrows_the_total_like_a_filter_and_everything_hidden_is_said() {
    let l = three_apps();
    let hidden: HashSet<String> = [program_hide_key(&l.programs[0]).unwrap()].into();
    let v = visible(&l, &controls(Filter::All, "", &hidden));
    assert_eq!((v.rows.len(), v.shown_of, v.total_bytes), (2, 3, 6 << 20));
    let all_hidden: HashSet<String> = l.programs.iter().map(|x| program_hide_key(x).unwrap()).collect();
    let v = visible(&l, &controls(Filter::All, "", &all_hidden));
    assert!(v.rows.is_empty());
    assert_eq!(
        (v.hidden_count, v.in_filter),
        (3, 3),
        "hidden_count == in_filter is how the screen says everything is hidden"
    );
    // The count is taken before the search, so typing does not make it jump.
    let v = visible(&l, &controls(Filter::All, "driver", &all_hidden));
    assert_eq!(v.hidden_count, 3);
}

#[test]
fn the_search_reads_the_name_and_the_publisher() {
    let l = lists();
    let none = HashSet::new();
    assert_eq!(visible(&l, &controls(Filter::All, "tampered", &none)).rows, [3]);
    assert_eq!(
        visible(&l, &controls(Filter::All, "acme", &none)).rows.len(),
        6,
        "the publisher matches the six that have it"
    );
    let blank_publisher =
        Lists { programs: vec![Program { publisher: String::new(), ..p("x", "Plain") }], ..Lists::default() };
    assert_eq!(visible(&blank_publisher, &controls(Filter::All, "plain", &none)).rows, [0]);
}

#[test]
fn select_all_never_takes_a_hidden_or_ineligible_row_and_a_filtered_away_tick_is_not_batched() {
    let l = three_apps();
    let hidden: HashSet<String> = [program_hide_key(&l.programs[0]).unwrap()].into();
    let mut c = controls(Filter::All, "", &hidden);
    c.show_hidden = true;
    let v = visible(&l, &c);
    assert_eq!(v.rows.len(), 3, "the hidden row is shown");
    let pick = selectable(&l.programs, &v.rows, &hidden);
    let mut ids: Vec<&str> = pick.iter().map(|&i| l.programs[i].id.as_str()).collect();
    ids.sort_unstable();
    assert_eq!(ids, ["Driver", "Editor"], "Select all skips a hidden row even while it is shown");

    let mut selected = HashSet::new();
    toggle_all(&l.programs, &pick, &mut selected);
    assert!(all_selected(&l.programs, &pick, &selected));
    assert_eq!(selected.len(), 2);
    toggle_all(&l.programs, &pick, &mut selected);
    assert!(selected.is_empty() && !all_selected(&l.programs, &pick, &selected));

    // Ticked by hand, a shown hidden row counts like any other.
    selected.insert("Toolbar".to_owned());
    assert_eq!(selected_in_view(&l.programs, &v.rows, &selected), [0]);
    // Then searched away: the tick is not carried into the batch.
    let narrowed = visible(&l, &controls(Filter::All, "editor", &hidden));
    assert!(selected_in_view(&l.programs, &narrowed.rows, &selected).is_empty());
    // An empty view cannot be "all selected".
    assert!(!all_selected(&l.programs, &[], &selected));
}

#[test]
fn a_selection_filtered_away_by_a_chip_is_not_batched() {
    let mut l = three_apps();
    l.programs[2].health = Some(Health { orphaned: true, ..Health::default() });
    let none = HashSet::new();
    let selected: HashSet<String> = ["Editor".to_owned()].into();
    let all = visible(&l, &controls(Filter::All, "", &none));
    assert_eq!(selected_in_view(&l.programs, &all.rows, &selected).len(), 1);
    let broken = visible(&l, &controls(Filter::Broken, "", &none));
    assert!(selected_in_view(&l.programs, &broken.rows, &selected).is_empty());
}

#[test]
fn the_other_lists_stay_out_of_all_and_unused_shows_nothing() {
    let l = lists();
    let none = HashSet::new();
    let all = visible(&l, &controls(Filter::All, "", &none));
    assert!(all.rows.iter().all(|&i| !matches!(
        l.programs[i].source,
        Source::Extension | Source::Unregistered | Source::Feature | Source::Update
    )));
    assert_eq!(visible(&l, &controls(Filter::Unregistered, "", &none)).rows.len(), 1);
    assert_eq!(visible(&l, &controls(Filter::Windows, "", &none)).rows.len(), 2);
    assert_eq!(visible(&l, &controls(Filter::OtherUsers, "", &none)).rows.len(), 0);
    assert_eq!(chip_counts(&Lists::default()), ChipCounts::default());
    assert!(visible(&l, &controls(Filter::Unused, "", &none)).rows.is_empty());
    assert_eq!(Filter::OtherUsers.key(), "otherUsers");
}

#[test]
fn new_rows_are_counted_in_the_view_for_the_footer() {
    let mut l = three_apps();
    l.programs[0].install_date = Some("2026-09-02".into());
    l.programs[1].install_date = Some("2020-01-01".into());
    let none = HashSet::new();
    let mut c = controls(Filter::All, "", &none);
    c.today = sept_3();
    assert_eq!(visible(&l, &c).new_count, 1);
    c.query = "driver";
    assert_eq!(visible(&l, &c).new_count, 0, "only rows in view are counted");
}

#[test]
fn the_heading_follows_what_narrows_the_list() {
    let l = three_apps();
    let none = HashSet::new();
    let whole = visible(&l, &controls(Filter::All, "", &none));
    assert_eq!(heading(&whole, Filter::All), Heading::Whole);
    let searched = visible(&l, &controls(Filter::All, "editor", &none));
    assert_eq!(heading(&searched, Filter::All), Heading::Filtered { shown: 1, total: 3, bytes: 5 << 20 });
    let windows =
        Lists { windows_items: vec![Program { source: Source::Update, ..p("update:KB1", "KB1") }], ..Lists::default() };
    let w = visible(&windows, &controls(Filter::Windows, "", &none));
    assert_eq!(heading(&w, Filter::Windows), Heading::NoSize { shown: 1, total: 1 });
}

#[test]
fn text_is_trimmed_the_way_javascript_does() {
    let l = lists();
    let none = HashSet::new();
    assert_eq!(visible(&l, &controls(Filter::All, "\u{feff} steam \u{a0}", &none)).rows, [0]);
    assert_eq!(tile_color("\u{feff}Steam"), tile_color("steam"));
}

#[test]
fn hiding_a_program_adds_its_key_last_and_showing_it_takes_it_out() {
    use prune_core::programs::hidden::with_program_hidden;
    let a = Program { id: "a".into(), registry_key: Some(r"HKLM:\X\A".into()), ..Program::default() };
    let b = Program { id: "b".into(), ..Program::default() };
    let list = vec!["id:zzz".to_owned()];
    let one = with_program_hidden(&list, &a, true);
    assert_eq!(one, ["id:zzz", r"reg:hklm:\x\a"]);
    // Hiding twice is one entry, still last.
    let again = with_program_hidden(&one, &a, true);
    assert_eq!(again, one);
    let two = with_program_hidden(&one, &b, true);
    assert_eq!(two, ["id:zzz", r"reg:hklm:\x\a", "id:b"]);
    assert_eq!(with_program_hidden(&two, &a, false), ["id:zzz", "id:b"]);
    // Nothing to take out, nothing changes; a row with no key leaves the list alone.
    assert_eq!(with_program_hidden(&list, &a, false), list);
    assert_eq!(with_program_hidden(&list, &Program::default(), true), list);
}
