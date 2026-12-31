//! Fresh PC setup: tweaks that can be taken back, and the preinstalled apps it
//! knows. Registry writes go under a throwaway `HKCU\Software\PruneTest-*` key
//! (the machine's too), and the hosts file is a temporary one.
use std::path::PathBuf;

use prune_core::fresh_setup::{
    Group, Journal, TWEAKS, apply_at, extras, is_done_at, needs_admin, recommended_app, undo_at,
};

struct Base(String, PathBuf);

impl Base {
    fn new(name: &str) -> Base {
        let key = format!("Software\\PruneTest-{:x}-{name}\\", std::process::id());
        let hosts = std::env::temp_dir().join(format!("prune-hosts-{}-{name}", std::process::id()));
        std::fs::write(&hosts, "127.0.0.1 localhost\r\n# mine").unwrap();
        Base(key, hosts)
    }

    fn hosts(&self) -> String {
        std::fs::read_to_string(&self.1).unwrap()
    }
}

impl Drop for Base {
    fn drop(&mut self) {
        let key = format!("HKCU\\{}", self.0.trim_end_matches('\\'));
        let _ = prune_core::removal::regexe::delete_key(&key);
        let _ = std::fs::remove_file(&self.1);
        let _ = std::fs::remove_file(self.1.with_extension("prune-backup"));
    }
}

#[test]
fn every_tweak_applies_and_comes_back_off() {
    let base = Base::new("fresh");
    let mut journal = Journal::default();
    for tweak in &TWEAKS {
        assert!(!is_done_at(&base.0, &base.1, tweak.id), "{}", tweak.id);
        apply_at(&base.0, &base.1, tweak.id, &mut journal).unwrap();
        assert!(is_done_at(&base.0, &base.1, tweak.id) && journal.applied(tweak.id), "{}", tweak.id);
    }
    // Some share a value; the last one applied is taken back first.
    for tweak in TWEAKS.iter().rev() {
        undo_at(&base.0, &base.1, tweak.id, &mut journal).unwrap();
        assert!(!is_done_at(&base.0, &base.1, tweak.id) && !journal.applied(tweak.id), "{}", tweak.id);
    }
    assert_eq!(base.hosts().trim_end(), "127.0.0.1 localhost\r\n# mine");
}

fn reg(args: &[&str]) -> String {
    let out = std::process::Command::new("reg").args(args).output().unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn mouse(base: &Base) -> String {
    format!("HKCU\\{}Control Panel\\Mouse", base.0)
}

fn speed(base: &Base) -> Option<String> {
    let said = reg(&["query", &mouse(base), "/v", "MouseSpeed"]);
    said.lines().find(|l| l.contains("MouseSpeed")).and_then(|l| l.split_whitespace().last()).map(str::to_owned)
}

#[test]
fn what_was_there_comes_back() {
    let base = Base::new("before");
    reg(&["add", &mouse(&base), "/v", "MouseSpeed", "/d", "1", "/f"]);
    let mut journal = Journal::default();
    apply_at(&base.0, &base.1, "mouse", &mut journal).unwrap();
    assert_eq!(speed(&base).as_deref(), Some("0"));
    undo_at(&base.0, &base.1, "mouse", &mut journal).unwrap();
    assert_eq!(speed(&base).as_deref(), Some("1"));
}

#[test]
fn a_value_of_another_kind_is_left_alone() {
    let base = Base::new("kind");
    reg(&["add", &mouse(&base), "/v", "MouseSpeed", "/t", "REG_BINARY", "/d", "0102", "/f"]);
    let mut journal = Journal::default();
    assert!(apply_at(&base.0, &base.1, "mouse", &mut journal).is_err());
    assert!(!journal.applied("mouse"));
    assert_eq!(speed(&base).as_deref(), Some("0102"));
}

#[test]
fn the_hosts_block_keeps_a_copy_and_takes_out_only_its_own_lines() {
    let base = Base::new("hosts");
    let mut journal = Journal::default();
    apply_at(&base.0, &base.1, "adobeStats", &mut journal).unwrap();
    let text = base.hosts();
    assert!(text.starts_with("127.0.0.1 localhost\r\n# mine\r\n# Prune:"), "{text}");
    assert!(text.contains("\r\n0.0.0.0 sstats.adobe.com\r\n"), "{text}");
    for server in ["activate", "lcs-", "ims-", "licens", "auth"] {
        assert!(!text.contains(server), "nothing a paid app needs: {server}");
    }
    let copy = std::fs::read_to_string(base.1.with_extension("prune-backup")).unwrap();
    assert_eq!(copy, "127.0.0.1 localhost\r\n# mine");
    // Something added since stays.
    std::fs::write(&base.1, format!("{text}10.0.0.1 nas\r\n")).unwrap();
    undo_at(&base.0, &base.1, "adobeStats", &mut journal).unwrap();
    assert_eq!(base.hosts(), "127.0.0.1 localhost\r\n# mine\r\n10.0.0.1 nas\r\n");
}

/// What Recommended ticks is the owner's list, and never a deep change.
#[test]
fn recommended_is_the_short_safe_list() {
    let ids: Vec<&str> = TWEAKS.iter().filter(|t| t.recommended).map(|t| t.id).collect();
    let want = [
        "extensions",
        "suggestions",
        "silentApps",
        "advertising",
        "lockTips",
        "activity",
        "diagnostics",
        "delivery",
        "webSearch",
        "endTask",
    ];
    assert_eq!(ids, want);
    assert!(TWEAKS.iter().all(|t| !(t.recommended && t.group == Group::Deep)));
    assert!(recommended_app("Microsoft.BingNews_4.1_x64__8wekyb3d8bbwe"));
    assert!(!recommended_app("Microsoft.WindowsCalculator_1_x64__a"));
    assert!(!recommended_app("Microsoft.BingWeather_1_x64__a"));
    assert!(needs_admin("diagnostics") && needs_admin("adobeStats") && !needs_admin("extensions"));
    // The person's own policy keys are guarded too.
    assert!(needs_admin("webSearch"));
}

#[test]
fn only_apps_it_knows_are_listed() {
    let installed = [
        ("Microsoft.BingNews", "Microsoft.BingNews_1_x64__a", "News"),
        ("Microsoft.WindowsStore", "Microsoft.WindowsStore_1_x64__a", "Microsoft Store"),
        ("Microsoft.MicrosoftSolitaireCollection", "Sol_1", "Solitaire"),
    ];
    let found = extras(installed.into_iter());
    let names: Vec<&str> = found.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["News", "Solitaire"]);
    assert_eq!(found[1].full_name, "Sol_1");
}
