//! Deep Clean end to end on a throwaway tree, against Prune 3.x's own code:
//! what `prune-cli clean` moves, 3.x puts back byte for byte, and what 3.x's
//! command line moves, 4.0 puts back.
//!
//! One rule per kind of action that works on files, a temp rule file, a temp
//! settings file, a temp Quarantine and a registry key made for the test. Never
//! the real rules, folders or Quarantine. Skipped where Node is not installed.
#![cfg(windows)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use prune_core::clean::actions::Hooks;
use prune_core::clean::cancel::Cancel;
use prune_core::clean::engine::execute_rule;
use prune_core::clean::guards::CleanGuards;
use prune_core::clean::rules::parse_rules;
use prune_core::removal::quarantine::Store;
use rusqlite::Connection;
use serde_json::{Value, json};

/// The cases that make registry keys take turns.
static REGISTRY: Mutex<()> = Mutex::new(());

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(3).unwrap().to_path_buf()
}

fn node_installed() -> bool {
    Command::new("node").arg("--version").output().is_ok_and(|o| o.status.success())
}

fn reg(args: &[&str]) -> std::process::Output {
    Command::new(prune_core::system::system_program("reg.exe").unwrap()).args(args).output().unwrap()
}

struct World {
    dir: PathBuf,
    key: String,
    _turn: std::sync::MutexGuard<'static, ()>,
}

impl Drop for World {
    fn drop(&mut self) {
        reg(&["delete", &self.key, "/f"]);
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn db(path: &Path, sql: &str) {
    Connection::open(path).unwrap().execute_batch(sql).unwrap();
}

fn column(path: &Path, sql: &str) -> Vec<String> {
    let conn = Connection::open(path).unwrap();
    let mut q = conn.prepare(sql).unwrap();
    q.query_map([], |r| r.get::<_, String>(0)).unwrap().map(Result::unwrap).collect()
}

/// Every file (with its bytes) and folder under `dir`.
fn snapshot(dir: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    let mut all = BTreeMap::new();
    let mut left = vec![dir.to_path_buf()];
    while let Some(folder) = left.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            let name = path.strip_prefix(dir).unwrap().to_string_lossy().into_owned();
            if path.is_dir() {
                all.insert(name, None);
                left.push(path);
            } else {
                all.insert(name, Some(std::fs::read(&path).unwrap()));
            }
        }
    }
    all
}

const VACUUMED: &str = "big.db";
const RULE_IDS: [&str; 7] = ["e_files", "e_deep", "e_cookie", "e_history", "e_json", "e_vacuum", "e_registry"];

impl World {
    fn new(name: &str) -> World {
        let turn = REGISTRY.lock().unwrap_or_else(|e| e.into_inner());
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().subsec_nanos();
        let unique = format!("{:x}-{nanos:x}", std::process::id());
        let dir = std::env::temp_dir().join(format!("PruneTest-e2e-{name}-{unique}"));
        let world = World { dir, key: format!(r"HKCU\Software\PruneTest-e2e-{unique}"), _turn: turn };

        let tree = world.tree();
        for folder in ["junk/nested/deeper", "deep/a/b", "browser", "app"] {
            std::fs::create_dir_all(world.dir.join("tree").join(folder)).unwrap();
        }
        let write = |rel: &str, text: &str| std::fs::write(tree.join(rel), text).unwrap();
        write("junk/one.tmp", "one");
        write("junk/nested/two.tmp", "two two");
        write("junk/nested/deeper/three.tmp", &"3".repeat(5000));
        write("deep/a/old.bak", "old copy");
        write("deep/a/b/older.BAK", "older copy");
        write("deep/a/b/keep.txt", "stays");
        db(
            &tree.join("browser/Cookies"),
            "CREATE TABLE cookies (host_key TEXT, name TEXT, value TEXT);
             INSERT INTO cookies VALUES ('keep.example', 'a', '1'), ('gone.example', 'b', '2');",
        );
        db(
            &tree.join("browser/History"),
            "CREATE TABLE urls (id INTEGER PRIMARY KEY, url TEXT, title TEXT);
             CREATE TABLE visits (id INTEGER PRIMARY KEY, url INTEGER);
             CREATE TABLE keyword_search_terms (keyword_id INTEGER, url_id INTEGER, term TEXT);
             CREATE TABLE downloads (id INTEGER PRIMARY KEY, target_path TEXT);
             CREATE TABLE segments (id INTEGER PRIMARY KEY, name TEXT);
             CREATE TABLE segment_usage (id INTEGER PRIMARY KEY, segment_id INTEGER);
             CREATE TABLE meta (key TEXT, value TEXT);
             INSERT INTO urls VALUES (1, 'https://bookmarked.example/', 'kept'),
                                     (2, 'https://visited.example/', 'gone');
             INSERT INTO visits VALUES (1, 2);
             INSERT INTO meta VALUES ('version', '70');",
        );
        write(
            "browser/Bookmarks",
            &json!({ "roots": { "bookmark_bar": { "type": "folder", "children":
                [{ "type": "url", "url": "https://bookmarked.example/" }] } } })
            .to_string(),
        );
        write("app/prefs.json", r#"{"keep":true,"recent":{"files":["a","b"]}}"#);
        db(
            &tree.join("app").join(VACUUMED),
            "CREATE TABLE t (v TEXT);
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 2000)
             INSERT INTO t SELECT printf('%0500d', i) FROM n;
             DELETE FROM t WHERE rowid > 3;",
        );

        let sub = format!(r"{}\Sub", world.key);
        assert!(reg(&["add", &sub, "/v", "Name", "/d", "a value with spaces", "/f"]).status.success());
        assert!(reg(&["add", &sub, "/v", "Count", "/t", "REG_DWORD", "/d", "7", "/f"]).status.success());

        let at = |rel: &str| tree.join(rel.replace('/', "\\"));
        let rule =
            |id: &str, action: Value| json!({ "id": id, "category": "End to end", "name": id, "actions": [action] });
        let rules = json!([
            rule("e_files", json!({ "type": "delete", "paths": [at("junk/*")] })),
            rule("e_deep", json!({ "type": "deepscan", "root": at("deep"), "patterns": [r"\.bak$"] })),
            rule("e_cookie", json!({ "type": "cookie", "path": at("browser/Cookies") })),
            rule("e_history", json!({ "type": "chrome.history", "path": at("browser/History") })),
            rule("e_json", json!({ "type": "json", "path": at("app/prefs.json"), "address": "recent/files" })),
            rule("e_vacuum", json!({ "type": "sqlite.vacuum", "path": at("app/big.db") })),
            rule("e_registry", json!({ "type": "winreg", "key": sub })),
        ]);
        std::fs::write(world.dir.join("rules.json"), rules.to_string()).unwrap();
        let settings = json!({ "skipRecentHours": 0, "cookieKeepList": ["keep.example"] });
        // Its own folder: a deep scan skips the folder the settings live in.
        std::fs::create_dir_all(world.dir.join("prune")).unwrap();
        std::fs::write(world.settings(), settings.to_string()).unwrap();
        world
    }

    fn tree(&self) -> PathBuf {
        self.dir.join("tree")
    }

    fn settings(&self) -> PathBuf {
        self.dir.join("prune").join("settings.json")
    }

    fn store(&self) -> Store {
        Store { root: self.dir.join("quarantine"), stats: self.dir.join("stats.json") }
    }

    /// The files as they are, apart from the database that is compacted in
    /// place: its bytes change and no batch holds the old ones.
    fn files(&self) -> BTreeMap<String, Option<Vec<u8>>> {
        let mut all = snapshot(&self.tree());
        all.remove(&format!(r"app\{VACUUMED}"));
        all
    }

    fn registry(&self) -> Option<String> {
        let out = reg(&["query", &self.key, "/s"]);
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// Runs a program with every Prune folder pointed into this world.
    fn run(&self, mut program: Command) -> Value {
        let out = program
            .current_dir(repo())
            .env("UNREVO_CLEANERS_PATH", self.dir.join("rules.json"))
            .env("UNREVO_SETTINGS_PATH", self.settings())
            .env("UNREVO_QUARANTINE_ROOT", self.dir.join("quarantine"))
            .env("UNREVO_STATS_PATH", self.dir.join("stats.json"))
            .env("UNREVO_SQLITE3_PATH", repo().join(r"electron\build\sqlite3.exe"))
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{text}\n{}", String::from_utf8_lossy(&out.stderr));
        serde_json::from_str(text.trim()).unwrap()
    }

    fn four_clean(&self) -> Value {
        let mut cli = Command::new(env!("CARGO_BIN_EXE_prune-cli"));
        cli.args(["clean", "--rules", &RULE_IDS.join(","), "--json"]);
        self.run(cli)
    }

    fn assert_cleaned(&self, out: &Value) {
        let tree = self.tree();
        assert_eq!(out["mode"], "quarantine", "{out}");
        for rule in out["rules"].as_array().unwrap() {
            assert!(rule.get("error").is_none() && rule["skippedCount"] == 0, "{rule}");
        }
        let junk = snapshot(&tree.join("junk"));
        assert!(junk.values().all(Option::is_none), "no file is left: {:?}", junk.keys());
        assert_eq!(snapshot(&tree.join("deep")).keys().filter(|k| k.to_lowercase().ends_with(".bak")).count(), 0);
        assert!(tree.join(r"deep\a\b\keep.txt").is_file());
        assert_eq!(column(&tree.join(r"browser\Cookies"), "SELECT host_key FROM cookies"), ["keep.example"]);
        assert_eq!(column(&tree.join(r"browser\History"), "SELECT url FROM urls"), ["https://bookmarked.example/"]);
        let prefs: Value = serde_json::from_slice(&std::fs::read(tree.join(r"app\prefs.json")).unwrap()).unwrap();
        assert_eq!(prefs, json!({ "keep": true, "recent": {} }));
        assert!(!self.registry().is_some_and(|r| r.contains(r"\Sub")), "the key is gone");
    }

    fn assert_data_of_the_compacted_database(&self) {
        assert_eq!(column(&self.tree().join("app").join(VACUUMED), "SELECT v FROM t").len(), 3);
    }
}

#[test]
fn three_x_restores_every_batch_four_oh_wrote_byte_for_byte() {
    if !node_installed() {
        return;
    }
    let world = World::new("forward");
    let (files, registry) = (world.files(), world.registry().unwrap());
    let big = std::fs::metadata(world.tree().join("app").join(VACUUMED)).unwrap().len();

    let out = world.four_clean();
    world.assert_cleaned(&out);
    let of = |id: &str, field: &str| {
        out["rules"].as_array().unwrap().iter().find(|r| r["id"] == id).unwrap()[field].as_u64().unwrap()
    };
    // Moved files are counted as moved; a compacted database gives space back.
    assert_eq!((of("e_files", "movedBytes"), of("e_files", "freedBytes")), (3 + 7 + 5000, 0));
    assert_eq!((of("e_deep", "movedBytes"), of("e_deep", "freedBytes")), (8 + 10, 0));
    let shrunk = big - std::fs::metadata(world.tree().join("app").join(VACUUMED)).unwrap().len();
    assert!(shrunk > 0);
    assert_eq!(of("e_vacuum", "freedBytes"), shrunk);

    let batches = world.store().list_batches();
    assert!(batches.len() >= 6, "one for each rule that can be undone: {}", batches.len());
    for batch in &batches {
        for file in &batch.files {
            assert!(Path::new(&file.quarantined_path).exists(), "{}", file.quarantined_path);
        }
    }

    let mut helper = Command::new("node");
    helper.arg(repo().join(r"native\perf\quarantine-with-3x.mjs"));
    assert_eq!(world.run(helper)["restored"], batches.len());
    assert_eq!(world.files(), files);
    assert_eq!(world.registry(), Some(registry));
    world.assert_data_of_the_compacted_database();
    assert!(world.store().list_batches().is_empty());
}

#[test]
fn four_oh_restores_every_batch_three_x_wrote() {
    if !node_installed() {
        return;
    }
    let world = World::new("backward");
    let (files, registry) = (world.files(), world.registry().unwrap());

    let mut cli = Command::new("node");
    cli.arg(repo().join(r"backend\src\cli.js")).args(["clean", "--rules", &RULE_IDS.join(","), "--json"]);
    let out = world.run(cli);
    world.assert_cleaned(&out);

    let store = world.store();
    let batches = store.list_batches();
    assert!(batches.len() >= 6, "{}", batches.len());
    for batch in &batches {
        store.restore(Path::new(&batch.batch_dir)).unwrap();
    }
    assert_eq!(world.files(), files);
    assert_eq!(world.registry(), Some(registry));
    world.assert_data_of_the_compacted_database();
}

#[test]
fn a_stopped_clean_leaves_every_finished_rule_restorable_and_starts_no_other() {
    let world = World::new("stopped");
    let (files, registry) = (world.files(), world.registry().unwrap());
    let rules = parse_rules(&std::fs::read_to_string(world.dir.join("rules.json")).unwrap()).unwrap();
    let store = world.store();
    let hooks = Hooks::new(&store);
    let guards = CleanGuards::default();
    let cancel = Cancel::new();
    let mut finished = Vec::new();
    for rule in &rules {
        if cancel.is_cancelled() {
            break;
        }
        // Stop arrives while the second rule is running: it finishes.
        if rule.id == "e_deep" {
            cancel.cancel();
            finished.push(execute_rule(rule, &guards, &hooks, &Cancel::never(), &mut |_| {}));
        } else {
            finished.push(execute_rule(rule, &guards, &hooks, &cancel, &mut |_| {}));
        }
    }
    assert_eq!(finished.len(), 2);
    assert!(finished.iter().all(|r| r.error.is_none() && r.moved_bytes > 0));
    assert_eq!(store.list_batches().len(), 2);
    for batch in store.list_batches() {
        store.restore(Path::new(&batch.batch_dir)).unwrap();
    }
    assert_eq!(world.files(), files);
    assert_eq!(world.registry(), Some(registry));
}
