//! Other accounts, install-monitor records and the hidden list, ported from
//! 3.x's otherAccounts.test.js, installTraces.test.js and hiddenPrograms.test.js.

#[path = "support/gone.rs"]
mod gone;

use std::collections::HashSet;

use prune_core::programs::accounts::*;
use prune_core::programs::hidden::*;
use prune_core::programs::model::{Program, Source};
use serde_json::json;

fn row(sid: &str, path: &str, me: bool) -> ProfileRow {
    ProfileRow { sid: sid.into(), path: path.into(), loaded: false, me }
}

#[test]
fn only_real_other_accounts_with_a_profile_are_listed() {
    let rows = [
        row("S-1-5-18", r"C:\Windows\system32\config\systemprofile", false),
        row("S-1-5-21-1-2-3-1001", r"C:\Users\me", true),
        row("S-1-5-21-1-2-3-1002", r"C:\Users\guest\", false),
        row("S-1-5-21-1-2-3-1003", "", false),
        row("S-1-5-80-1-2", r"C:\Users\svc", false),
    ];
    let others = other_profiles(&rows);
    assert_eq!(others.len(), 1);
    assert_eq!((others[0].sid.as_str(), others[0].name.as_str()), ("S-1-5-21-1-2-3-1002", "guest"));
}

#[cfg(windows)]
#[test]
fn this_machines_profile_list_excludes_the_current_user() {
    let rows = read_profile_rows();
    assert!(rows.iter().any(|r| r.me), "the signed-in account is in ProfileList and is recognised");
    assert!(list_other_profiles().iter().all(|p| !rows.iter().any(|r| r.me && r.sid == p.sid)));
    if let Some(dir) = std::env::var_os("PRUNE_3X_DIR") {
        let theirs: serde_json::Value =
            serde_json::from_slice(&std::fs::read(std::path::Path::new(&dir).join("other-accounts.json")).unwrap())
                .unwrap();
        let mut a: Vec<String> = list_other_profiles().into_iter().map(|p| p.sid).collect();
        let mut b: Vec<String> =
            theirs["profiles"].as_array().unwrap().iter().map(|p| p["sid"].as_str().unwrap().to_owned()).collect();
        a.sort();
        b.sort();
        assert_eq!(a, b);
    }
}

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("prune-traces-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    gone::when_over(&dir);
    dir
}

#[test]
fn traces_are_read_without_their_file_lists_and_matched_by_key_before_name() {
    let dir = scratch("list");
    let write =
        |id: &str, body: serde_json::Value| std::fs::write(dir.join(format!("{id}.json")), body.to_string()).unwrap();
    write(
        "0123456789abcdef",
        json!({"id":"0123456789abcdef","program":{"name":"Thing","registryKey":r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Thing"},"files":[{"path":"C:\\x"}]}),
    );
    write("fedcba9876543210", json!({"id":"fedcba9876543210","program":{"name":"Portable"}}));
    std::fs::write(dir.join("not-a-trace.json"), "{}").unwrap();
    std::fs::write(dir.join("0123456789abcde.json"), "{}").unwrap();
    std::fs::write(dir.join("aaaaaaaaaaaaaaaa.json"), "{broken").unwrap();
    let mut traces = list_traces(&dir);
    traces.sort_by(|a, b| a.id.cmp(&b.id));
    assert_eq!(traces.len(), 2);

    let by_key = Program {
        id: "Thing".into(),
        name: "Another Name".into(),
        registry_key: Some(r"HKLM:\software\microsoft\windows\currentversion\uninstall\thing".into()),
        ..Program::default()
    };
    assert_eq!(trace_for_program(&by_key, &traces).map(|t| t.id.as_str()), Some("0123456789abcdef"));
    // With a key, a name alone never matches: two versions can share one.
    let same_name_other_key =
        Program { name: "Portable".into(), registry_key: Some(r"HKLM:\other".into()), ..Program::default() };
    assert!(trace_for_program(&same_name_other_key, &traces).is_none());
    let no_key = Program { name: " portable ".into(), ..Program::default() };
    assert_eq!(trace_for_program(&no_key, &traces).map(|t| t.id.as_str()), Some("fedcba9876543210"));
    assert!(list_traces(&dir.join("missing")).is_empty());
}

#[test]
fn the_hidden_list_is_bounded_distinct_and_never_throws() {
    assert_eq!(normalize_hidden_programs(Some(&json!([" reg:a ", "reg:a", "", 5, null, "reg:b"]))), ["reg:a", "reg:b"]);
    assert!(normalize_hidden_programs(Some(&json!("reg:a"))).is_empty());
    assert!(normalize_hidden_programs(Some(&json!({"a": 1}))).is_empty());
    assert!(normalize_hidden_programs(None).is_empty());
    assert_eq!(normalize_hidden_programs(Some(&json!(["x".repeat(1025)]))).len(), 0);
}

#[test]
fn a_hide_key_is_the_most_stable_identity_a_row_has() {
    let reg = Program { id: "7-Zip#2".into(), registry_key: Some(r"HKLM:\SOFTWARE\Foo".into()), ..Program::default() };
    assert_eq!(program_hide_key(&reg).as_deref(), Some(r"reg:hklm:\software\foo"));
    let store = Program {
        id: "store:X_1.0_x64__abc".into(),
        source: Source::Store,
        package_name: Some("Microsoft.Paint".into()),
        ..Program::default()
    };
    assert_eq!(program_hide_key(&store).as_deref(), Some("store:microsoft.paint"));
    let ext = Program { id: "extension:brave:Default:abc#2".into(), ..Program::default() };
    assert_eq!(program_hide_key(&ext).as_deref(), Some("id:extension:brave:default:abc"));
    assert_eq!(program_hide_key(&Program::default()), None);
    let hidden: HashSet<String> = ["reg:hklm:\\software\\foo".to_owned()].into();
    assert!(is_program_hidden(&reg, &hidden) && !is_program_hidden(&store, &hidden));
}

#[test]
fn parity_hidden_key_length_counts_utf16_units_and_the_list_stops_at_5000() {
    // 3.x measures `key.length` (UTF-16 units): 512 emoji is 1024 units, 513 is 1026.
    assert_eq!(normalize_hidden_programs(Some(&json!(["\u{1F600}".repeat(512)]))).len(), 1);
    assert!(normalize_hidden_programs(Some(&json!(["\u{1F600}".repeat(513)]))).is_empty());
    assert_eq!(normalize_hidden_programs(Some(&json!(["x".repeat(1024)]))).len(), 1);
    let many: Vec<String> = (0..6000).map(|n| format!("reg:{n}")).collect();
    assert_eq!(normalize_hidden_programs(Some(&json!(many))).len(), 5000);
}

#[test]
fn parity_traces_are_newest_first_and_keys_compare_like_3x() {
    let dir = scratch("order");
    let write = |id: &str, at: u64, key: &str| {
        std::fs::write(
            dir.join(format!("{id}.json")),
            json!({"id":id,"createdAt":at,"program":{"name":id,"registryKey":key}}).to_string(),
        )
        .unwrap()
    };
    write("1111111111111111", 10, r"HKEY_CURRENT_USER\Software\A\");
    write("2222222222222222", 30, r"HKCU:/Software//B");
    write("3333333333333333", 20, r"HKEY_LOCAL_MACHINE\Software\C");
    let traces = list_traces(&dir);
    assert_eq!(
        traces.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(),
        ["2222222222222222", "3333333333333333", "1111111111111111"]
    );
    let program = |k: &str| Program { registry_key: Some(k.into()), ..Program::default() };
    assert_eq!(
        trace_for_program(&program(r"hkcu:\software\a"), &traces).map(|t| t.id.as_str()),
        Some("1111111111111111")
    );
    assert_eq!(
        trace_for_program(&program(r"HKCU\Software\B\\"), &traces).map(|t| t.id.as_str()),
        Some("2222222222222222")
    );
    assert_eq!(
        trace_for_program(&program(r"HKLM:\SOFTWARE\C"), &traces).map(|t| t.id.as_str()),
        Some("3333333333333333")
    );
    assert!(trace_for_program(&program(r"HKLM:\SOFTWARE\D"), &traces).is_none());
}

#[test]
fn parity_a_json_null_trace_is_no_trace_and_a_hide_key_strips_only_the_last_numeric_suffix() {
    let dir = scratch("null");
    std::fs::write(dir.join("0000000000000000.json"), "null").unwrap();
    assert!(list_traces(&dir).is_empty());
    let id = |s: &str| program_hide_key(&Program { id: s.into(), ..Program::default() });
    assert_eq!(id("A#2#3").as_deref(), Some("id:a#2"));
    assert_eq!(id("A#").as_deref(), Some("id:a#"));
    assert_eq!(id("A#x").as_deref(), Some("id:a#x"));
}
