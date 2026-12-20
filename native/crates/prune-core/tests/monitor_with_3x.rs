//! Install traces between 4.0 and Prune 3.x's own code
//! (`native/perf/traces-with-3x.mjs`): what 4.0 writes, 3.x lists, reads,
//! exports and imports, and what 3.x writes, 4.0 reads and imports. Skipped
//! where Node is not installed.
#![cfg(windows)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use prune_core::monitor::tracefile::{build_trace_file, import_trace_file};
use prune_core::monitor::traces::{Store, Trace, TraceFile, TraceProgram, TraceRegistry, new_trace_id};
use serde_json::Value;

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn dir(tag: &str) -> Dir {
    static N: AtomicU64 = AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!(
        "PruneTest-3x-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    Dir(p)
}

fn node() -> Option<&'static str> {
    Command::new("node").arg("--version").output().ok().filter(|o| o.status.success()).map(|_| "node")
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(3).unwrap().to_path_buf()
}

fn run(node: &str, args: &[&str]) -> Value {
    let out = Command::new(node)
        .arg(repo().join(r"native\perf\traces-with-3x.mjs"))
        .args(args)
        .current_dir(repo())
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    serde_json::from_str(String::from_utf8_lossy(&out.stdout).trim()).unwrap()
}

fn mine() -> Trace {
    Trace {
        id: new_trace_id(),
        version: 1,
        created_at: 1_700_000_000_000,
        duration_ms: 1234,
        installer: r"C:\dl\four-oh-setup.exe".into(),
        program: Some(TraceProgram {
            name: "FourOh App".into(),
            publisher: Some("Four Oh".into()),
            version: Some("4.0".into()),
            install_location: Some(r"C:\Program Files\FourOh".into()),
            uninstall_string: None,
            key: r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\FourOh".into(),
            registry_key: Some(r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\FourOh".into()),
        }),
        files: vec![TraceFile { path: r"C:\Program Files\FourOh".into(), is_directory: true, size_bytes: Some(99) }],
        registry: vec![
            TraceRegistry {
                path: r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\FourOh".into(),
                value_name: None,
            },
            TraceRegistry {
                path: r"HKEY_CURRENT_USER\SOFTWARE\Microsoft\Windows\CurrentVersion\Run".into(),
                value_name: Some("FourOh".into()),
            },
        ],
        ..Trace::default()
    }
}

#[test]
fn what_four_oh_writes_three_x_lists_reads_and_exports() {
    let Some(node) = node() else { return };
    let d = dir("read");
    let store = Store { root: d.0.join("install-traces") };
    let t = mine();
    store.save(&t).unwrap();
    let answer = run(node, &["read", &store.root.display().to_string()]);
    assert_eq!(answer["allPass"], true, "3.x's own sanitizer accepts 4.0's trace");
    assert_eq!(answer["exported"], 1);
    let listed = answer["listed"].as_array().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0]["id"], t.id.as_str());
    assert_eq!(listed[0]["programName"], "FourOh App");
    assert_eq!(listed[0]["registryKey"], t.program.as_ref().unwrap().registry_key.as_deref().unwrap());
    assert_eq!((listed[0]["fileCount"].as_u64(), listed[0]["registryCount"].as_u64()), (Some(1), Some(2)));
}

#[test]
fn what_three_x_writes_four_oh_reads() {
    let Some(node) = node() else { return };
    let d = dir("write");
    let root = d.0.join("install-traces");
    let id = run(node, &["write", &root.display().to_string()])["id"].as_str().unwrap().to_owned();
    let store = Store { root };
    let t = store.get(&id).expect("4.0 reads a trace 3.x saved");
    assert_eq!(t.program.as_ref().unwrap().name, "ThreeX App");
    assert_eq!(t.files[0].size_bytes, Some(77));
    let list = store.list();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].program_name.as_deref(), Some("ThreeX App"));
}

#[test]
fn a_trace_file_four_oh_exports_three_x_imports() {
    let Some(node) = node() else { return };
    let d = dir("exp");
    let store = Store { root: d.0.join("mine") };
    store.save(&mine()).unwrap();
    let file = build_trace_file(&store, None, 0, "4.0.0").unwrap();
    let path = d.0.join("from-4.prunetraces");
    fs::write(&path, file.to_string()).unwrap();
    let theirs = d.0.join("theirs");
    let summary = run(node, &["import", &theirs.display().to_string(), &path.display().to_string()]);
    assert_eq!((summary["imported"].as_u64(), summary["rejected"].as_u64()), (Some(1), Some(0)), "{summary}");
    assert_eq!(Store { root: theirs }.list().len(), 1);
}

#[test]
fn a_trace_file_three_x_exports_four_oh_imports() {
    let Some(node) = node() else { return };
    let d = dir("imp");
    let theirs = d.0.join("theirs");
    run(node, &["write", &theirs.display().to_string()]);
    let path = d.0.join("from-3.prunetraces");
    assert_eq!(run(node, &["export", &theirs.display().to_string(), &path.display().to_string()])["traces"], 1);
    let store = Store { root: d.0.join("mine") };
    let summary = import_trace_file(&fs::read_to_string(&path).unwrap(), &store, Some(&[]), 9).unwrap();
    assert_eq!((summary.imported, summary.rejected, summary.not_installed), (1, 0, Some(1)));
    assert_eq!(store.list()[0].program_name.as_deref(), Some("ThreeX App"));
}
