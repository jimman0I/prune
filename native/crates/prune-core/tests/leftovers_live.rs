//! Every installed program's leftover scan, against what 3.x's own backend
//! returned for the same request on this PC (`native/perf/capture-3x.ps1
//! -Leftovers`). Skips silently unless `PRUNE_3X_DIR` names the capture.
//!
//! Compared per program and group: whether it ran, the items (files by path;
//! registry by canonical key and value name; tasks by folder and name;
//! services by name), each item's confidence, and the held-back, excluded
//! and truncated counts. A size that differs is printed and not failed: a
//! folder's size moves between two scans of a live machine, and deliberate
//! difference 3 (a junction inside a matched folder) is a size difference.
//! 4.0 reaches a folder's true size within the 8 s budget where 3.x's
//! per-file lstat ran out of time (Siege: 12.5 GB in 3.x, 64.7 GB in 4.0,
//! which is the folder's real total), so most size lines are 3.x short.
//!
//! One deliberate difference is allowed and printed: 4.0 holds back a folder
//! holding EITHER place Prune keeps a quarantine (`%APPDATA%\Prune` for the
//! packaged app, `%LOCALAPPDATA%\Prune` for a run from source or the CLI);
//! 3.x protects only the one it is configured with and offers the other,
//! quarantined backups included, as a leftover of Prune itself.
use std::collections::BTreeMap;
use std::path::PathBuf;

use prune_core::leftovers::model::{Anchors, ScanMode};
use prune_core::leftovers::registry::canonical_key_path;
use prune_core::leftovers::scan::{ScanRequest, ScanSources, scan_for_leftovers};
use prune_core::programs::protection::is_at_or_under;
use prune_core::programs::registry::list_installed_programs;
use serde_json::Value;

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or_default().to_owned()
}

/// item key -> (confidence, size)
type Items = BTreeMap<String, (String, Option<u64>)>;

fn items(group: &Value, kind: &str) -> Items {
    group
        .get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|i| {
            let key = match kind {
                "files" => s(i, "path").to_lowercase(),
                "registryKeys" => {
                    format!("{}||{}", canonical_key_path(&s(i, "path")), s(i, "valueName").to_uppercase())
                }
                "scheduledTasks" => format!("{}{}", s(i, "path").to_lowercase(), s(i, "name").to_lowercase()),
                _ => s(i, "name").to_lowercase(),
            };
            (key, (s(i, "confidence"), i.get("sizeBytes").and_then(Value::as_u64)))
        })
        .collect()
}

fn counts(group: &Value) -> String {
    let n = |k: &str| group.get(k).map(Value::to_string).unwrap_or_else(|| "-".into());
    format!("ok={} protected={} excluded={} truncated={}", n("ok"), n("protected"), n("excluded"), n("truncated"))
}

/// A folder that holds one of the two places Prune keeps a quarantine.
fn holds_a_quarantine(path: &str) -> bool {
    ["APPDATA", "LOCALAPPDATA"].iter().filter_map(|v| std::env::var(v).ok()).any(|base| {
        let q = format!(r"{base}\Prune\quarantine");
        is_at_or_under(&q, path)
    })
}

/// The protected count, less the folders 4.0 holds back on purpose.
fn counts_less(group: &Value, allowed: u64) -> String {
    if allowed == 0 {
        return counts(group);
    }
    let mut g = group.clone();
    let left = g.get("protected").and_then(Value::as_u64).unwrap_or(0).saturating_sub(allowed);
    match g.as_object_mut() {
        Some(o) if left == 0 => {
            o.remove("protected");
        }
        Some(o) => {
            o.insert("protected".into(), left.into());
        }
        None => {}
    }
    counts(&g)
}

fn mode_of(text: &str) -> ScanMode {
    match text {
        "safe" => ScanMode::Safe,
        "advanced" => ScanMode::Advanced,
        _ => ScanMode::Moderate,
    }
}

#[test]
fn every_programs_leftover_scan_matches_3x() {
    let Some(dir) = std::env::var_os("PRUNE_3X_DIR").map(PathBuf::from) else { return };
    let installed = list_installed_programs();
    let sources = ScanSources::system();
    let (mut programs, mut compared_items, mut size_moves) = (0, 0, 0);
    let mut differences: Vec<String> = Vec::new();

    for mode in ["safe", "moderate", "advanced"] {
        let Ok(text) = std::fs::read_to_string(dir.join(format!("leftovers-{mode}.json"))) else { continue };
        let captured: BTreeMap<String, Value> = serde_json::from_str(&text).expect("a capture parses");
        for (id, entry) in captured {
            let rq = &entry["request"];
            let anchors: Anchors = serde_json::from_value(rq["anchors"].clone()).unwrap_or_default();
            let req = ScanRequest {
                name: s(rq, "name"),
                publisher: s(rq, "publisher"),
                mode: mode_of(mode),
                anchors,
                self_id: Some(id.clone()),
                trace: None,
            };
            let ours = serde_json::to_value(scan_for_leftovers(&req, &installed, &sources)).unwrap();
            let theirs = &entry["result"];
            programs += 1;
            for group in ["files", "registryKeys", "scheduledTasks", "services"] {
                let (a, b) = (&theirs[group], &ours[group]);
                if a.is_null() && b.is_null() {
                    continue;
                }
                let at = format!("[{mode}] {id} {group}");
                let (x, y) = (items(a, group), items(b, group));
                let mut allowed = 0;
                for (key, (conf, size)) in &x {
                    compared_items += 1;
                    match y.get(key) {
                        None if group == "files" && holds_a_quarantine(key) => {
                            allowed += 1;
                            eprintln!("{at}: deliberate: 4.0 holds back {key}, which holds a Prune quarantine");
                        }
                        None => differences.push(format!("{at}: only 3.x has {key} ({conf})")),
                        Some((c, sz)) => {
                            if c != conf {
                                differences.push(format!("{at}: {key} is {conf} in 3.x, {c} in 4.0"));
                            }
                            if size != sz {
                                size_moves += 1;
                                eprintln!("{at}: size of {key}: 3.x {size:?} / 4.0 {sz:?}");
                            }
                        }
                    }
                }
                for key in y.keys().filter(|k| !x.contains_key(*k)) {
                    differences.push(format!("{at}: only 4.0 has {key} ({})", y[key].0));
                }
                if counts(a) != counts_less(b, allowed) {
                    differences.push(format!("{at}: 3.x {} / 4.0 {}", counts(a), counts(b)));
                }
            }
        }
    }
    eprintln!(
        "compared {programs} scans, {compared_items} items; {size_moves} sizes differ; {} differences",
        differences.len()
    );
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}
