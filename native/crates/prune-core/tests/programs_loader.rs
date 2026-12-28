//! Merging the pieces as they arrive (ported from 3.x's mergeSizes,
//! mergeVersions, mergeInstallDates and usePrograms tests), and the whole
//! staged load against this machine and against 3.x.

use std::collections::HashMap;
use std::sync::Mutex;

use prune_core::programs::loader::*;
use prune_core::programs::model::*;

fn p(id: &str) -> Program {
    Program { id: id.into(), name: id.into(), ..Program::default() }
}

#[test]
fn a_declared_value_is_never_overwritten_and_a_blank_is_filled_and_marked() {
    let mut list = vec![
        Program {
            size_bytes: Some(5),
            version: "1.0".into(),
            install_date: Some("2026-01-01".into()),
            ..p("declared")
        },
        p("blank"),
    ];
    merge_measured_sizes(&mut list, &HashMap::from([("declared".into(), 9), ("blank".into(), 9)]));
    merge_binary_versions(
        &mut list,
        &HashMap::from([("declared".into(), "2.0".into()), ("blank".into(), "2.0".into())]),
    );
    merge_install_dates(
        &mut list,
        &HashMap::from([("declared".into(), "2027-01-01".into()), ("blank".into(), "2027-01-01".into())]),
    );
    assert_eq!(
        (list[0].size_bytes, list[0].version.as_str(), list[0].install_date.as_deref()),
        (Some(5), "1.0", Some("2026-01-01"))
    );
    assert!(!list[0].size_measured && !list[0].version_from_binary && !list[0].install_date_approximate);
    assert_eq!(
        (list[1].size_bytes, list[1].version.as_str(), list[1].install_date.as_deref()),
        (Some(9), "2.0", Some("2027-01-01"))
    );
    assert!(list[1].size_measured && list[1].version_from_binary && list[1].install_date_approximate);
}

#[test]
fn the_order_answers_land_in_cannot_matter() {
    let store = Program { source: Source::Store, package_full_name: Some("S_1".into()), ..p("store:S_1") };
    let stages = || {
        vec![
            Stage::Sizes(HashMap::from([("a".into(), 7)])),
            Stage::Store(vec![store.clone()]),
            Stage::List(vec![p("a")]),
            Stage::NonRemovable(HashMap::from([("S_1".into(), false)])),
            Stage::Signatures(HashMap::from([(
                "a".into(),
                Signature { status: SigStatus::Valid, signer: Some("V".into()) },
            )])),
        ]
    };
    let mut forward = Table::default();
    stages().into_iter().for_each(|s| forward.apply(s));
    let mut backward = Table::default();
    stages().into_iter().rev().for_each(|s| backward.apply(s));
    assert_eq!(forward.lists().programs, backward.lists().programs);
    let lists = forward.lists();
    assert_eq!(lists.programs.len(), 2);
    assert_eq!((lists.programs[0].size_bytes, lists.programs[0].signature.is_some()), (Some(7), true));
    assert_eq!(lists.programs[1].non_removable, Some(false));
}

#[test]
fn until_windows_has_said_a_store_app_is_not_removable() {
    let store = Program { source: Source::Store, package_full_name: Some("S_1".into()), ..p("store:S_1") };
    let mut table = Table::default();
    table.apply(Stage::List(vec![]));
    table.apply(Stage::Store(vec![store]));
    assert_eq!(table.lists().programs[0].non_removable, Some(true));
}

#[test]
fn only_a_failed_list_fails_the_screen() {
    let mut table = Table::default();
    assert!(table.loading());
    table.apply(Stage::Failed("icons", "no icons".into()));
    assert!(table.error.is_none() && table.loading());
    // The list's failure carries its message to the screen (3.x shows the
    // request's own error text).
    table.apply(Stage::Failed("list", "Access is denied.".into()));
    assert_eq!(table.error.as_deref(), Some("Access is denied."));
    assert!(!table.loading());
}

#[test]
fn an_empty_list_is_an_answer_not_a_failure() {
    // The loader sends an empty read as the empty list alone: the screen's
    // "no programs" state with Retry, never the error state first.
    let mut table = Table::default();
    table.apply(Stage::List(Vec::new()));
    assert!(!table.loading() && table.error.is_none());
    assert!(table.lists().programs.is_empty());
    // The loader's own source sends no failure for it.
    let src = include_str!("../src/programs/loader.rs");
    assert!(!src.contains("No installed programs were found"), "the empty list is not reported as a failure");
}

#[test]
fn chocolatey_rows_follow_the_store_and_the_registry_programs_are_tagged() {
    let choco = Program { source: Source::Chocolatey, ..p("chocolatey:x") };
    let mut table = Table::default();
    table.apply(Stage::List(vec![p("py")]));
    table.apply(Stage::Chocolatey { rows: vec![choco], managed: HashMap::from([("py".into(), "python314".into())]) });
    let lists = table.lists();
    assert_eq!(lists.programs.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), ["py", "chocolatey:x"]);
    assert_eq!(lists.programs[0].chocolatey_id.as_deref(), Some("python314"));
}

#[test]
fn blanks_are_what_3x_calls_blank() {
    // 3.x: `if (program.installDate) return program`, an empty date is a blank;
    // an empty answer fills nothing; `managed[program.id] ?` skips an empty id.
    let mut list = vec![Program { install_date: Some(String::new()), ..p("a") }, p("b")];
    merge_install_dates(&mut list, &HashMap::from([("a".into(), "2026-07-20".into()), ("b".into(), String::new())]));
    merge_binary_versions(&mut list, &HashMap::from([("b".into(), String::new())]));
    tag_chocolatey_managed(&mut list, &HashMap::from([("b".into(), String::new())]));
    assert_eq!((list[0].install_date.as_deref(), list[0].install_date_approximate), (Some("2026-07-20"), true));
    assert_eq!(
        (list[1].install_date.as_deref(), list[1].version.as_str(), list[1].chocolatey_id.as_deref()),
        (None, "", None)
    );
    assert!(!list[1].install_date_approximate && !list[1].version_from_binary);
}

#[test]
fn a_programs_own_icon_wins_over_a_package_icon() {
    // 3.x: `{ ...packageIcons, ...programIcons }`.
    use prune_core::programs::icons::{IconImage, RowIcon};
    let own = IconImage { width: 1, height: 1, rgba: vec![1, 2, 3, 4] };
    let mut table = Table::default();
    table.apply(Stage::PackageIcons(HashMap::from([
        ("a".into(), RowIcon::Svg(b"<svg/>".to_vec())),
        ("b".into(), RowIcon::Svg(b"<svg/>".to_vec())),
    ])));
    table.apply(Stage::ProgramIcons(HashMap::from([("a".into(), own.clone())])));
    assert_eq!(table.icon_for("a"), Some(IconRef::Raster(&own)));
    assert_eq!(table.icon_for("b"), Some(IconRef::Svg(b"<svg/>")));
    assert_eq!(table.icon_for("c"), None);
}

#[test]
fn a_later_answer_replaces_the_earlier_and_merges_happen_in_3xs_order() {
    let mut table = Table::default();
    table.apply(Stage::List(vec![p("a")]));
    table.apply(Stage::Sizes(HashMap::from([("a".into(), 1)])));
    table.apply(Stage::Sizes(HashMap::from([("a".into(), 2)])));
    assert_eq!(table.lists().programs[0].size_bytes, Some(2));
    // A refreshed list keeps everything else that has arrived.
    table.apply(Stage::List(vec![p("a"), p("b")]));
    let lists = table.lists();
    assert_eq!(
        (lists.programs.len(), lists.programs[0].size_bytes, lists.programs[0].size_measured),
        (2, Some(2), true)
    );
}

#[test]
fn the_side_lists_are_their_own_and_other_accounts_stay_empty() {
    let mut table = Table::default();
    table.apply(Stage::List(vec![p("a")]));
    table.apply(Stage::Extensions(vec![p("ext")]));
    table.apply(Stage::Unregistered(vec![p("u")]));
    table.apply(Stage::WindowsItems(vec![p("feature"), p("update")]));
    let lists = table.lists();
    assert_eq!(lists.programs.len(), 1);
    assert_eq!(
        (lists.extensions.len(), lists.unregistered.len(), lists.windows_items.len(), lists.other_users.len()),
        (1, 1, 2, 0)
    );
}

/// A program recorded a moment ago gets its Monitored badge from this read.
#[cfg(windows)]
#[test]
fn a_refresh_reads_the_recorded_installs_again() {
    let dir = std::env::temp_dir().join(format!("prune-refresh-{}", std::process::id()));
    let traces = dir.join("install-traces");
    std::fs::create_dir_all(&traces).unwrap();
    let one = r#"{"id":"aaaaaaaaaaaaaaaa","createdAt":1,"program":{"name":"Acme"}}"#;
    std::fs::write(traces.join("aaaaaaaaaaaaaaaa.json"), one).unwrap();
    let found = Mutex::new(None);
    prune_core::programs::loader::load_refresh(Some(dir.join("folder-sizes.json")), traces, &|stage| {
        if let Stage::Traces(t) = stage {
            *found.lock().unwrap() = Some(t.len());
        }
    });
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(found.into_inner().unwrap(), Some(1));
}

#[cfg(windows)]
#[test]
fn the_whole_load_arrives_in_pieces_and_ends_like_3x() {
    let dir = std::env::temp_dir().join(format!("prune-load-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let seen = Mutex::new(Vec::new());
    let table = Mutex::new(Table::default());
    let started = std::time::Instant::now();
    load_all(Some(dir.join("folder-sizes.json")), dir.join("install-traces"), &|stage| {
        let name = format!("{stage:?}");
        let name = name.split(['(', ' ', '{']).next().unwrap_or("").to_owned();
        seen.lock().unwrap().push((name, started.elapsed()));
        table.lock().unwrap().apply(stage);
    });
    // Only folder-sizes.json is written, and in 3.x's shape (Task 3).
    let kept: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("folder-sizes.json")).unwrap()).unwrap();
    assert_eq!(kept["version"], 1);
    assert!(kept["entries"].as_object().is_some_and(
        |e| !e.is_empty() && e.values().all(|x| x["bytes"].is_u64() && x["at"].is_u64() && x["ex"].is_string())
    ));
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "nothing but folder-sizes.json is written");
    let _ = std::fs::remove_dir_all(&dir);
    let seen = seen.into_inner().unwrap();
    for (name, at) in &seen {
        eprintln!("{at:>10.1?}  {name}");
    }
    assert_eq!(seen[0].0, "List", "the list goes first and alone");
    assert!(seen.len() >= 15, "{} stages", seen.len());

    let lists = table.into_inner().unwrap().lists();
    let Some(dir3x) = std::env::var_os("PRUNE_3X_DIR").map(std::path::PathBuf::from) else { return };
    let read =
        |f: &str| -> serde_json::Value { serde_json::from_slice(&std::fs::read(dir3x.join(f)).unwrap()).unwrap() };
    // 3.x's header said "235 installed applications": registry + Store + package-only Chocolatey.
    let (programs, store, choco) = (read("programs.json"), read("store.json"), read("chocolatey.json"));
    let theirs: Vec<&str> = [&programs["programs"], &store["apps"], &choco["apps"]]
        .iter()
        .flat_map(|a| a.as_array().unwrap())
        .filter_map(|x| x["id"].as_str())
        .collect();
    // The capture ages: a Store app updated in place keeps its row under a new
    // version in its id, and a program installed since is a row 3.x never saw.
    // Store ids are compared without the version; a row only we list must be
    // dated on or after the capture day; nothing 3.x listed may be missing.
    let row = |id: &str| -> String {
        match id.strip_prefix("store:") {
            Some(full) => {
                let parts: Vec<&str> = full.split('_').collect();
                format!(
                    "store:{}",
                    parts.iter().enumerate().filter(|(i, _)| *i != 1).map(|(_, s)| *s).collect::<Vec<_>>().join("_")
                )
            }
            None => id.to_owned(),
        }
    };
    let captured = std::fs::metadata(dir3x.join("programs.json")).unwrap().modified().unwrap();
    let captured = prune_core::programs::dates::system_time_to_ticks(captured)
        .and_then(prune_core::programs::dates::filetime_to_local_date)
        .unwrap();
    let ours: std::collections::HashSet<String> = lists.programs.iter().map(|x| row(&x.id)).collect();
    let theirs_rows: std::collections::HashSet<String> = theirs.iter().map(|id| row(id)).collect();
    let missing: Vec<&String> = theirs_rows.difference(&ours).collect();
    assert!(
        missing.is_empty(),
        "3.x listed rows we do not (uninstalled since the capture? recapture with native/perf/capture-3x.ps1): {missing:?}"
    );
    let new: Vec<&Program> = lists.programs.iter().filter(|x| !theirs_rows.contains(&row(&x.id))).collect();
    for program in &new {
        let date = program.install_date.as_deref().unwrap_or("");
        eprintln!("new since the {captured} capture: {} ({}, dated {date})", program.name, program.id);
        assert!(date >= captured.as_str(), "{} is not in 3.x's capture and is dated {date:?}, before it", program.id);
    }
    assert_eq!(lists.programs.len(), theirs.len() + new.len(), "one row per program, as 3.x");
    let ours_bytes: u64 = lists.programs.iter().filter_map(|x| x.size_bytes).sum();
    eprintln!("{} programs, {} bytes", lists.programs.len(), ours_bytes);
    assert!(
        lists.programs.iter().filter(|x| x.source == Source::Registry && x.size_bytes.is_none()).count() <= 5,
        "nearly every registry row has a size once measured"
    );
}
