//! Quarantine's two limits: `quarantineRetention.test.js` (+ `.live`),
//! `quarantineSizeCap.test.js` (+ `.purge`) and `quarantineLimits.test.js`.
//! The rules run on manifests built here; the purges on batch folders made
//! in a scratch quarantine.
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use prune_core::removal::limits::{
    GIB, batches_over_cap, enforce, expired_batches, purge_expired, purge_oversize, quarantine_totals,
};
use prune_core::removal::quarantine::{Manifest, Store};
use prune_core::settings::Settings;
use prune_core::uninstall::options::from_settings;
use serde_json::json;

const DAY: u64 = 24 * 60 * 60 * 1000;
const NOW: u64 = 100 * DAY;

fn m(name: &str, created: Option<u64>, size: Option<u64>) -> Manifest {
    Manifest {
        program_name: name.into(),
        created_at: created,
        total_size_bytes: size,
        batch_dir: format!(r"C:\q\{}-{name}", created.unwrap_or(0)),
        ..Manifest::default()
    }
}
fn names(v: &[Manifest]) -> Vec<&str> {
    v.iter().map(|b| b.program_name.as_str()).collect()
}

// ------------------------------------------------------------ retention

#[test]
fn returns_only_what_is_older_than_the_retention_window() {
    let batches = [m("old", Some(NOW - 31 * DAY), Some(1)), m("new", Some(NOW - DAY), Some(1))];
    assert_eq!(names(&expired_batches(&batches, NOW, Some(30.0))), vec!["old"]);
}

#[test]
fn keeps_a_batch_that_is_exactly_at_the_limit() {
    assert!(expired_batches(&[m("edge", Some(NOW - 30 * DAY), Some(1))], NOW, Some(30.0)).is_empty());
}

#[test]
fn returns_nothing_when_retention_is_off() {
    assert!(expired_batches(&[m("old", Some(1), Some(1))], NOW, None).is_empty());
}

#[test]
fn ignores_a_batch_with_no_usable_timestamp_or_one_in_the_future() {
    let batches = [m("nodate", None, Some(1)), m("future", Some(NOW + DAY), Some(1))];
    assert!(expired_batches(&batches, NOW, Some(1.0)).is_empty());
}

#[test]
fn copes_with_no_batches_at_all() {
    assert!(expired_batches(&[], NOW, Some(1.0)).is_empty());
}

// ----------------------------------------------------------- size cap

#[test]
fn reads_a_cap_in_1024_based_gigabytes() {
    assert_eq!(GIB, 1024 * 1024 * 1024);
}

#[test]
fn adds_up_what_is_held_and_counts_unmeasured_batches_apart() {
    let t = quarantine_totals(&[m("A", Some(3), Some(100)), m("B", Some(2), Some(250))]);
    assert_eq!((t.total_bytes, t.batch_count, t.unknown_size_count, t.exact), (350, 2, 0, true));
    let t = quarantine_totals(&[m("A", Some(3), Some(100)), m("B", Some(2), None), m("C", Some(1), None)]);
    assert_eq!((t.total_bytes, t.unknown_size_count, t.exact), (100, 2, false));
    let t = quarantine_totals(&[]);
    assert_eq!((t.total_bytes, t.batch_count, t.unknown_size_count, t.exact), (0, 0, 0, true));
}

const CAP: Option<u64> = Some(1000);

#[test]
fn drops_nothing_while_the_quarantine_fits() {
    assert!(batches_over_cap(&[m("new", Some(3), Some(400)), m("mid", Some(2), Some(400))], CAP).is_empty());
}

#[test]
fn drops_the_oldest_first() {
    let b = [m("new", Some(5), Some(400)), m("mid", Some(4), Some(400)), m("old", Some(3), Some(400))];
    assert_eq!(names(&batches_over_cap(&b, CAP)), vec!["old"]);
}

#[test]
fn drops_everything_older_once_the_line_is_crossed() {
    let b =
        [m("a", Some(6), Some(600)), m("b", Some(5), Some(600)), m("c", Some(4), Some(10)), m("d", Some(3), Some(10))];
    assert_eq!(names(&batches_over_cap(&b, CAP)), vec!["b", "c", "d"]);
}

#[test]
fn never_drops_the_newest_batch_even_when_it_alone_is_over_the_cap() {
    let b = [m("huge", Some(5), Some(60_000)), m("old", Some(4), Some(10))];
    assert_eq!(names(&batches_over_cap(&b, CAP)), vec!["old"]);
}

#[test]
fn does_nothing_at_all_when_no_cap_is_set() {
    assert!(batches_over_cap(&[m("a", Some(3), Some(10_000)), m("b", Some(2), Some(10_000))], None).is_empty());
}

#[test]
fn sorts_before_deciding() {
    let b = [m("old", Some(3), Some(600)), m("new", Some(5), Some(600))];
    assert_eq!(names(&batches_over_cap(&b, CAP)), vec!["old"]);
}

#[test]
fn never_lets_an_unmeasured_batch_push_a_measured_one_out() {
    let b = [m("new", Some(5), Some(900)), m("unknown", Some(4), None), m("old", Some(3), Some(900))];
    assert_eq!(names(&batches_over_cap(&b, CAP)), vec!["old"]);
}

#[test]
fn leaves_a_batch_with_no_usable_date_at_the_back() {
    let b = [m("new", Some(5), Some(600)), m("nodate", None, Some(600))];
    assert_eq!(names(&batches_over_cap(&b, CAP)), vec!["nodate"]);
}

// ----------------------------------------------------- purges, on disk

struct Q(PathBuf, Store);
impl Drop for Q {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn quarantine(tag: &str) -> Q {
    static N: AtomicU64 = AtomicU64::new(0);
    let base = std::env::temp_dir().join(format!(
        "PruneTest-lim-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("quarantine")).unwrap();
    let store = Store { root: base.join("quarantine"), stats: base.join("stats.json") };
    Q(base, store)
}
/// A batch folder with a manifest, as 3.x writes one.
fn put(q: &Q, name: &str, created: u64, size: u64) -> PathBuf {
    let dir = q.1.root.join(format!("{created}-{name}"));
    fs::create_dir_all(&dir).unwrap();
    let manifest = json!({ "programName": name, "createdAt": created, "batchDir": dir.display().to_string(), "files": [], "totalSizeBytes": size });
    fs::write(dir.join("manifest.json"), manifest.to_string()).unwrap();
    dir
}

#[test]
fn retention_deletes_only_the_batches_past_the_window() {
    let q = quarantine("ret");
    let old = put(&q, "Old", NOW - 40 * DAY, 10);
    let new = put(&q, "New", NOW - DAY, 10);
    let out = purge_expired(&q.1, Some(30.0), NOW);
    assert!(out.ok);
    assert_eq!(names(&out.purged), vec!["Old"]);
    assert!(!old.exists() && new.exists());
}

#[test]
fn retention_deletes_nothing_at_all_when_off() {
    let q = quarantine("ret-off");
    let old = put(&q, "Old", 1, 10);
    assert!(purge_expired(&q.1, None, NOW).purged.is_empty());
    assert!(old.exists());
}

#[test]
fn retention_leaves_a_folder_with_no_manifest_alone() {
    let q = quarantine("nomanifest");
    let stray = q.1.root.join("1-Stray");
    fs::create_dir_all(&stray).unwrap();
    purge_expired(&q.1, Some(1.0), NOW);
    assert!(stray.exists());
}

#[test]
fn oversize_deletes_nothing_when_no_cap_is_set() {
    let q = quarantine("cap-off");
    let a = put(&q, "A", 5, 10 * GIB);
    let out = purge_oversize(&q.1, None, None);
    assert!(out.ok && out.purged.is_empty() && !out.still_over_cap);
    assert!(a.exists());
}

#[test]
fn oversize_deletes_the_oldest_batches_and_names_them() {
    let q = quarantine("cap");
    let kept = put(&q, "Kept", 5, GIB * 6 / 10);
    let dropped = put(&q, "Dropped", 4, GIB * 6 / 10);
    let also = put(&q, "AlsoDropped", 3, GIB * 6 / 10);
    let out = purge_oversize(&q.1, Some(GIB), None);
    assert_eq!(names(&out.purged), vec!["Dropped", "AlsoDropped"]);
    assert!(kept.exists() && !dropped.exists() && !also.exists());
    assert!(!out.still_over_cap);
}

#[test]
fn oversize_keeps_a_quarantine_sitting_exactly_on_the_cap() {
    let q = quarantine("exact");
    put(&q, "A", 5, GIB / 2);
    put(&q, "B", 4, GIB / 2);
    let out = purge_oversize(&q.1, Some(GIB), None);
    assert!(out.purged.is_empty() && !out.still_over_cap);
}

#[test]
fn oversize_reports_a_batch_already_gone_as_a_failure_not_a_success() {
    let q = quarantine("gone");
    put(&q, "Kept", 5, GIB);
    let listed = q.1.list_batches();
    let gone = put(&q, "Gone", 4, GIB);
    let mut with_gone = listed.clone();
    with_gone.push(q.1.list_batches().into_iter().find(|b| b.program_name == "Gone").unwrap());
    fs::remove_dir_all(&gone).unwrap();
    let out = purge_oversize(&q.1, Some(GIB), Some(with_gone));
    assert!(out.purged.is_empty());
    assert_eq!(out.failed.iter().map(|(b, _)| b.program_name.as_str()).collect::<Vec<_>>(), vec!["Gone"]);
    assert!(out.still_over_cap);
}

#[test]
fn oversize_says_when_the_cap_still_does_not_hold() {
    let q = quarantine("still");
    put(&q, "Huge", 5, 3 * GIB);
    let out = purge_oversize(&q.1, Some(GIB), None);
    assert!(out.purged.is_empty() && out.still_over_cap);
    assert_eq!(out.total_bytes, Some(3 * GIB));
}

#[test]
fn oversize_reports_a_failed_listing_rather_than_deleting_on_a_guess() {
    let q = quarantine("unreadable");
    let broken = Store { root: q.0.join("not-a-folder"), stats: q.1.stats.clone() };
    fs::write(&broken.root, "x").unwrap();
    let out = purge_oversize(&broken, Some(GIB), None);
    assert!(!out.ok);
    assert!(out.error.is_some());
}

// --------------------------------------------------------- both limits

fn options(retention: Option<f64>, cap_gb: Option<f64>) -> prune_core::uninstall::options::UninstallOptions {
    let mut s = Settings::default();
    if let Some(d) = retention {
        s.set_rest("quarantineRetentionDays", json!(d));
    }
    if let Some(g) = cap_gb {
        s.set_rest("quarantineMaxSizeGb", json!(g));
    }
    from_settings(&s)
}

#[test]
fn applies_age_before_size_and_says_why_each_went() {
    let q = quarantine("both");
    put(&q, "Expired", NOW - 40 * DAY, GIB);
    put(&q, "Recent", NOW - DAY, GIB * 6 / 10);
    put(&q, "Older", NOW - 2 * DAY, GIB * 6 / 10);
    let out = enforce(&q.1, &options(Some(30.0), Some(1.0)), NOW);
    let got: Vec<(String, String)> = out.purged.iter().map(|r| (r.program_name.clone(), r.reason.clone())).collect();
    assert_eq!(got, vec![("Expired".into(), "age".into()), ("Older".into(), "size".into())]);
    assert!(out.ok && !out.still_over_cap);
}

#[test]
fn runs_the_size_pass_on_what_the_age_pass_left() {
    let q = quarantine("handoff");
    put(&q, "Expired", NOW - 40 * DAY, 5 * GIB);
    put(&q, "Recent", NOW - DAY, GIB / 2);
    let out = enforce(&q.1, &options(Some(30.0), Some(1.0)), NOW);
    assert_eq!(out.purged.len(), 1, "the expired batch is not reported twice");
    assert_eq!(out.purged[0].reason, "age");
}

#[test]
fn does_nothing_at_all_when_neither_limit_is_set() {
    let q = quarantine("none");
    let a = put(&q, "A", 1, 100 * GIB);
    let out = enforce(&q.1, &options(None, None), NOW);
    assert!(out.ok && out.purged.is_empty() && out.failed.is_empty() && !out.still_over_cap);
    assert!(a.exists());
    let v = serde_json::to_value(&out).unwrap();
    assert_eq!(v["retentionDays"], serde_json::Value::Null);
    assert_eq!(v["maxBytes"], serde_json::Value::Null);
}

#[test]
fn runs_the_size_pass_even_when_the_age_pass_failed() {
    let q = quarantine("agefail");
    let broken = Store { root: q.0.join("not-a-folder"), stats: q.1.stats.clone() };
    fs::write(&broken.root, "x").unwrap();
    let out = enforce(&broken, &options(Some(30.0), Some(1.0)), NOW);
    assert!(!out.ok);
    // As 3.x: the age pass, the re-read for the size pass, and the size pass.
    assert_eq!(out.errors.len(), 3, "{:?}", out.errors);
}

#[test]
fn limits_outcome_serialises_like_3x() {
    let q = quarantine("json");
    put(&q, "Expired", NOW - 40 * DAY, 1);
    let v = serde_json::to_value(enforce(&q.1, &options(Some(30.0), None), NOW)).unwrap();
    assert_eq!(v["purged"], json!([{ "programName": "Expired", "reason": "age" }]));
    assert_eq!(v["retentionDays"], json!(30.0));
    for key in ["ok", "failed", "errors", "maxBytes", "totalBytes", "stillOverCap"] {
        assert!(v.get(key).is_some(), "{key}");
    }
}
