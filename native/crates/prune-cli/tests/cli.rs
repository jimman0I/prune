//! The command line, end to end (3.x `cli.test.js`: `list`, `preview`, `clean`,
//! `--report`, `programs`, usage and `selectRules`).
//!
//! Each case runs the real program against a temp folder, a temp rule file, a
//! temp settings file and a temp Quarantine. It is never pointed at the real
//! rules, and only ever cleans files made a moment before.
#![cfg(windows)]

use std::path::PathBuf;
use std::process::Command;

use serde_json::{Value, json};

struct Fixture(PathBuf);

impl Fixture {
    fn new(name: &str) -> Fixture {
        let dir = std::env::temp_dir().join(format!("PruneTest-{}-cli-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let f = Fixture(dir);
        for (dir, files) in [("cache", &["a.bin", "b.bin"][..]), ("logs", &["x.log"]), ("other", &["o.dat"])] {
            std::fs::create_dir_all(f.work(dir)).unwrap();
            for name in files {
                std::fs::write(f.work(dir).join(name), format!("{dir}/{name}")).unwrap();
            }
        }
        let rule = |id: &str, name: &str, folder: &str, extra: Value| {
            let mut rule = json!({ "id": id, "category": "Fixture", "name": name, "description": "A rule.",
                                   "is_safe": true, "recommended": true, "paths": [f.work(folder)] });
            rule.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
            rule
        };
        let rules = json!([
            rule("fx_cache", "Fixture cache", "cache", json!({})),
            rule("fx_logs", "Fixture logs", "logs", json!({ "risky": true })),
            rule("fx_other", "Fixture other", "other", json!({ "recommended": false })),
            rule("fx_gone", "Fixture gone", "does-not-exist", json!({})),
            { "id": "fx_wipe", "category": "Fixture", "name": "Fixture wipe", "description": "Asks every time.",
              "confirmEveryTime": true, "recommended": false, "actions": [{ "type": "wipe.freespace" }] },
        ]);
        std::fs::write(f.path("cleaners.json"), rules.to_string()).unwrap();
        // The fixture's files are brand new; the default 24-hour guard would hold them.
        f.settings(json!({ "skipRecentHours": 0, "deepCleanRemoval": "quarantine" }));
        f
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
    fn work(&self, name: &str) -> PathBuf {
        self.0.join("work").join(name)
    }
    fn settings(&self, value: Value) {
        std::fs::write(self.path("settings.json"), value.to_string()).unwrap();
    }
    fn left(&self, name: &str) -> usize {
        std::fs::read_dir(self.work(name)).map_or(0, Iterator::count)
    }

    fn run(&self, args: &[&str]) -> Ran {
        let done = Command::new(env!("CARGO_BIN_EXE_prune-cli"))
            .args(args)
            .env("UNREVO_CLEANERS_PATH", self.path("cleaners.json"))
            .env("UNREVO_SETTINGS_PATH", self.path("settings.json"))
            .env("UNREVO_QUARANTINE_ROOT", self.path("quarantine"))
            .env_remove("UNREVO_REPORT_PATH")
            .env_remove("UNREVO_STATS_PATH")
            .output()
            .unwrap();
        Ran {
            code: done.status.code().unwrap(),
            out: String::from_utf8(done.stdout).unwrap(),
            err: String::from_utf8(done.stderr).unwrap(),
        }
    }

    fn report(&self) -> Value {
        std::fs::read_to_string(self.path("scheduled-clean-report.json"))
            .map_or(Value::Null, |t| serde_json::from_str(&t).unwrap())
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Ran {
    code: i32,
    out: String,
    err: String,
}

impl Ran {
    fn json(&self) -> Value {
        serde_json::from_str(&self.out).unwrap_or_else(|e| panic!("{e}: {} / {}", self.out, self.err))
    }
    fn ids(&self) -> Vec<String> {
        self.json()["rules"].as_array().unwrap().iter().map(|r| r["id"].as_str().unwrap().into()).collect()
    }
}

#[test]
fn list_names_every_rule() {
    let f = Fixture::new("list");
    let ran = f.run(&["list", "--json"]);
    assert_eq!(
        (ran.code, ran.ids()),
        (0, ["fx_cache", "fx_logs", "fx_other", "fx_gone", "fx_wipe"].map(str::to_owned).to_vec())
    );
    let rows = ran.json()["rules"].clone();
    assert_eq!(
        (&rows[0]["name"], &rows[0]["category"], &rows[0]["recommended"], &rows[0]["risky"]),
        (&json!("Fixture cache"), &json!("Fixture"), &json!(true), &json!(false))
    );
    assert_eq!((&rows[1]["risky"], &rows[4]["confirmEveryTime"]), (&json!(true), &json!(true)));
    let table = f.run(&["list"]);
    assert!(table.out.contains("fx_logs   Fixture / Fixture logs  [recommended]  [loses data]"), "{}", table.out);
}

#[test]
fn preview_measures_and_touches_nothing() {
    let f = Fixture::new("preview");
    let ran = f.run(&["preview", "--rules", "fx_cache,fx_other", "--json"]);
    let out = ran.json();
    assert_eq!((ran.code, ran.ids()), (0, ["fx_cache", "fx_other"].map(str::to_owned).to_vec()));
    let first = &out["rules"][0];
    let size = ("cache/a.bin".len() + "cache/b.bin".len()) as u64;
    assert_eq!((&first["fileCount"], &first["present"], &first["sizeBytes"]), (&json!(2), &json!(true), &json!(size)));
    assert_eq!(out["totalBytes"], json!(size + "other/o.dat".len() as u64));
    assert_eq!(f.left("cache"), 2);
    // With no selection, every rule; one with nothing to measure says null.
    let all = f.run(&["preview", "--json"]);
    assert_eq!((all.code, all.ids().len()), (0, 5));
    assert_eq!(all.json()["rules"][4]["sizeBytes"], json!(null));
}

#[test]
fn the_recommended_preset_leaves_out_what_loses_data_is_unticked_or_is_not_here() {
    let f = Fixture::new("preset");
    assert_eq!(f.run(&["preview", "--preset", "recommended", "--json"]).ids(), ["fx_cache"]);
    // Named as well, the two make one selection with no rule twice.
    let both = f.run(&["preview", "--preset=recommended", "--rules", "fx_logs,fx_cache", "--json"]);
    assert_eq!(both.ids(), ["fx_cache", "fx_logs"]);
    let named = f.run(&["preview", "--rules", "fx_other,fx_cache", "--json"]);
    assert_eq!(named.ids(), ["fx_other", "fx_cache"], "named rules keep the order given");
    let except = f.run(&["preview", "--rules", "fx_cache,fx_other", "--except", "fx_other", "--json"]);
    assert_eq!(except.ids(), ["fx_cache"]);
}

#[test]
fn preview_honours_the_exclusions_and_the_size_units() {
    let f = Fixture::new("units");
    f.settings(json!({ "skipRecentHours": 0, "excludeFolders": [f.work("cache")] }));
    let held = f.run(&["preview", "--rules", "fx_cache", "--json"]).json()["rules"][0].clone();
    assert_eq!((&held["fileCount"], &held["heldCount"]), (&json!(0), &json!(2)));
    // 2048 + 11 bytes.
    std::fs::write(f.work("cache").join("a.bin"), "x".repeat(2048)).unwrap();
    for (units, total) in [("windows", "2 KB"), ("binary", "2 KiB"), ("decimal", "2.1 KB")] {
        f.settings(json!({ "skipRecentHours": 0, "sizeUnits": units }));
        let out = f.run(&["preview", "--rules", "fx_cache"]).out;
        assert!(out.contains(&format!("Total: {total}")), "{out}");
    }
}

#[test]
fn clean_refuses_to_guess_and_touches_nothing() {
    let f = Fixture::new("refuse");
    for (args, says) in [
        (&["clean"][..], "--preset recommended"),
        (&["clean", "--rules", "fx_cache,nope"], "nope"),
        (&["clean", "--rules", "fx_cache", "--except", "nada"], "nada"),
        (&["clean", "--rules", "fx_cache,fx_wipe"], "fx_wipe"),
        (&["clean", "--preset", "everything"], "Unknown preset"),
        (&["clean", "--rules", "fx_cache", "--delete-now", "--quarantine"], "cannot be used together"),
    ] {
        let mut with_report = args.to_vec();
        with_report.push("--report");
        let ran = f.run(&with_report);
        assert_eq!(ran.code, 2, "{args:?}");
        assert!(ran.err.contains(says), "{args:?}: {}", ran.err);
    }
    assert_eq!((f.left("cache"), f.report()), (2, Value::Null));
    let json = f.run(&["clean", "--json"]);
    assert!(serde_json::from_str::<Value>(&json.err).unwrap()["error"].is_string());
}

#[test]
fn clean_moves_to_quarantine_by_default_and_deletes_when_told() {
    let f = Fixture::new("clean");
    let moved = f.run(&["clean", "--rules", "fx_cache", "--json"]);
    let out = moved.json();
    assert_eq!((moved.code, &out["mode"], &out["freedBytes"]), (0, &json!("quarantine"), &json!(0)));
    assert!(out["movedBytes"].as_u64().unwrap() > 0);
    assert_eq!(f.left("cache"), 0);
    assert!(std::fs::read_dir(f.path("quarantine")).unwrap().count() > 0);

    let freed = f.run(&["clean", "--rules", "fx_other", "--delete-now", "--json"]).json();
    assert_eq!((&freed["mode"], &freed["movedBytes"], &freed["freedBytes"]), (&json!("delete"), &json!(0), &json!(11)));

    f.settings(json!({ "skipRecentHours": 0, "deepCleanRemoval": "delete" }));
    let by_setting = f.run(&["clean", "--rules", "fx_logs", "--json"]).json();
    assert_eq!(&by_setting["mode"], &json!("delete"));
    assert_eq!(f.left("logs"), 0, "a rule that loses data runs when it is named");
}

#[test]
fn the_preset_cleans_only_what_the_app_would_tick() {
    let f = Fixture::new("recommended");
    let ran = f.run(&["clean", "--preset", "recommended"]);
    assert_eq!((ran.code, f.left("cache"), f.left("logs"), f.left("other")), (0, 0, 1, 1));
    assert!(ran.out.contains("Fixture cache: moved"), "{}", ran.out);
    assert!(ran.out.contains("Freed "), "{}", ran.out);
}

/// The scheduled clean is this preset, and a search of the whole user folder
/// takes many seconds for a few small files.
#[test]
fn the_preset_never_searches_by_name_but_a_named_rule_does() {
    let f = Fixture::new("searches");
    std::fs::write(f.work("other").join("Thumbs.db"), "x").unwrap();
    let mut rules: Value = serde_json::from_str(&std::fs::read_to_string(f.path("cleaners.json")).unwrap()).unwrap();
    rules.as_array_mut().unwrap().push(json!({
        "id": "fx_search", "category": "Fixture", "name": "Fixture search", "description": "Looks by name.",
        "recommended": true, "actions": [{ "type": "deepscan", "root": f.work("other"), "patterns": ["^Thumbs\\.db$"] }],
    }));
    std::fs::write(f.path("cleaners.json"), rules.to_string()).unwrap();
    assert_eq!(f.run(&["preview", "--preset", "recommended", "--json"]).ids(), ["fx_cache"]);
    assert_eq!(f.run(&["preview", "--rules", "fx_search", "--json"]).json()["rules"][0]["fileCount"], json!(1));
}

#[test]
fn a_report_is_left_only_when_asked_and_keeps_earlier_runs() {
    let f = Fixture::new("report");
    f.run(&["clean", "--rules", "fx_logs"]);
    assert_eq!(f.report(), Value::Null);
    f.run(&["clean", "--rules", "fx_cache", "--report"]);
    f.run(&["clean", "--rules", "fx_other", "--delete-now", "--report"]);
    let runs = f.report()["runs"].clone();
    assert_eq!(runs.as_array().unwrap().len(), 2);
    assert_eq!(
        (&runs[0]["mode"], &runs[0]["rulesCleaned"], &runs[0]["freedBytes"]),
        (&json!("quarantine"), &json!(1), &json!(0))
    );
    assert!(runs[0]["movedBytes"].as_u64().unwrap() > 0);
    assert_eq!(
        (&runs[1]["mode"], &runs[1]["freedBytes"], &runs[1]["ok"]),
        (&json!("delete"), &json!(11), &json!(true))
    );
}

#[test]
fn a_rule_that_fails_is_reported_and_the_exit_code_says_so() {
    let f = Fixture::new("fails");
    // A command that names a path is refused before anything is started.
    let rules = json!([{ "id": "fx_bad", "category": "F", "name": "Bad",
                         "actions": [{ "type": "shell", "command": "C:/no-such-program" }] }]);
    std::fs::write(f.path("cleaners.json"), rules.to_string()).unwrap();
    let ran = f.run(&["clean", "--rules", "fx_bad", "--report", "--json"]);
    assert_eq!(ran.code, 1, "{}", ran.out);
    assert!(ran.json()["rules"][0]["error"].is_string());
    let run = f.report()["runs"][0].clone();
    assert_eq!(
        (&run["ok"], &run["rulesFailed"], &run["errors"][0]["id"]),
        (&json!(false), &json!(1), &json!("fx_bad"))
    );
}

#[test]
fn a_rule_file_that_cannot_be_read_is_said_not_replaced_by_the_real_rules() {
    let f = Fixture::new("broken");
    std::fs::write(f.path("cleaners.json"), r#"[{"id":"fx_broken","name":"No actions"}]"#).unwrap();
    let ran = f.run(&["preview"]);
    assert_eq!(ran.code, 1);
    assert!(ran.err.contains("fx_broken"), "{}", ran.err);
}

#[test]
fn usage_and_bad_options() {
    let f = Fixture::new("usage");
    let none = f.run(&[]);
    assert_eq!(none.code, 2);
    assert!(none.err.contains("Usage: prune-cli"));
    for help in [&["help"][..], &["--help"], &["clean", "--help"]] {
        let ran = f.run(help);
        assert_eq!(ran.code, 0, "{help:?}");
        assert!(ran.out.contains("Usage: prune-cli"));
    }
    for bad in [
        &["shred"][..],
        &["list", "extra"],
        &["list", "--nope"],
        &["preview", "--rules"],
        &["preview", "--rules", "--json"],
        &["list", "--json=1"],
        &["preview", "--report"],
    ] {
        assert_eq!(f.run(bad).code, 2, "{bad:?}");
    }
    assert_eq!(f.left("cache"), 2);
}

#[test]
fn the_flags_name_the_files_to_use() {
    let f = Fixture::new("flags");
    let settings = f.path("other-settings.json");
    std::fs::write(&settings, r#"{"skipRecentHours":0}"#).unwrap();
    let quarantine = f.path("other-quarantine");
    let ran = f.run(&[
        "clean",
        "--rules",
        "fx_cache",
        &format!("--settings={}", settings.display()),
        "--quarantine-dir",
        quarantine.to_str().unwrap(),
        "--report",
    ]);
    assert_eq!((ran.code, f.left("cache")), (0, 0), "{}", ran.err);
    assert!(quarantine.is_dir() && !f.path("quarantine").exists());
    assert!(f.path("scheduled-clean-report.json").is_file(), "beside the settings it was given");
}

/// Reads the programs this PC really has, so it asserts their shape and the
/// pattern's rule, never which ones are here (a build machine can have none).
#[test]
fn programs_lists_what_is_installed() {
    let f = Fixture::new("programs");
    let list = |args: &[&str]| -> Vec<Value> {
        let ran = f.run(&[&["programs", "--json"], args].concat());
        assert_eq!(ran.code, 0, "{}", ran.err);
        ran.json()["programs"].as_array().unwrap().clone()
    };
    let name = |row: &Value| row["name"].as_str().unwrap().to_owned();
    let all = list(&[]);
    for row in &all {
        assert_eq!(row["source"], json!("registry"));
        assert!(row.get("installLocation").is_none() && row.get("uninstallCommand").is_none());
    }
    if let Some(first) = all.first().map(name) {
        let exact = list(&["--match", &first.to_uppercase()]);
        assert!(!exact.is_empty() && exact.iter().all(|r| name(r).to_lowercase() == first.to_lowercase()));
    }
    for row in list(&["--install-location", "--uninstall-command"]) {
        assert!(row.get("installLocation").is_some() && row.get("uninstallCommand").is_some());
    }
    assert!(list(&["--match", "zzz-no-such-program-*"]).is_empty());
    let text = f.run(&["programs", "--match=zzz-no-such-program-*"]);
    assert_eq!((text.code, text.out.trim_end()), (0, "0 programs."));
    let with_store = list(&["--store-apps"]);
    assert!(with_store.iter().all(|r| r["source"] == json!("registry") || r["source"] == json!("store")));
}

#[test]
fn the_program_options_are_refused_elsewhere() {
    let f = Fixture::new("program-options");
    for flag in [&["--match", "x"][..], &["--install-location"], &["--uninstall-command"], &["--store-apps"]] {
        let ran = f.run(&[&["list"], flag].concat());
        assert_eq!(ran.code, 2);
        assert!(ran.err.contains("is only for programs"), "{}", ran.err);
    }
}
