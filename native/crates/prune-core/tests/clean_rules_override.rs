//! `UNREVO_CLEANERS_PATH`: 3.x's way of pointing the engine at another rule
//! set, which is how the command line's tests and the live checks run a real
//! clean against a temp folder. One test, because it changes the process
//! environment and test threads share it.

#[path = "support/gone.rs"]
mod gone;

use std::path::PathBuf;

use prune_core::clean::rules::{load_all, load_builtin, normalize};
use serde_json::json;

fn temp_file(name: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("PruneTest-{}-{}", std::process::id(), name));
    std::fs::create_dir_all(&dir).unwrap();
    gone::when_over(&dir);
    let file = dir.join("cleaners.json");
    std::fs::write(&file, text).unwrap();
    file
}

fn set(value: Option<&std::path::Path>) {
    // SAFETY: this test binary has one test, so nothing else reads the
    // environment while it changes.
    unsafe {
        match value {
            Some(p) => std::env::set_var("UNREVO_CLEANERS_PATH", p),
            None => std::env::remove_var("UNREVO_CLEANERS_PATH"),
        }
    }
}

#[test]
fn the_override_file_is_the_whole_set_and_the_users_rules_are_not_added_to_it() {
    let file = temp_file(
        "override",
        r#"[{"id":"only","category":"C","name":"N","description":"D","paths":["C:\\PruneTestNothing"]}]"#,
    );
    set(Some(&file));
    let rules = load_builtin().expect("the override loads");
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].id, "only");

    // 3.x: `if (process.env.UNREVO_CLEANERS_PATH) return JSON.parse(...)`, so
    // the user's own rules are not appended to an override.
    let user = normalize(json!({ "id": "imp_mine", "paths": ["C:\\x"], "userDefined": true })).unwrap();
    let all = load_all(vec![user]).expect("loads");
    assert_eq!(all.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["only"]);

    // An empty value counts as unset, as 3.x's truthiness test does.
    unsafe { std::env::set_var("UNREVO_CLEANERS_PATH", "") };
    assert_eq!(load_builtin().expect("loads").len(), 133);

    // Without it: the built-in rules, then the user's, in that order.
    set(None);
    let user = normalize(json!({ "id": "imp_mine", "paths": ["C:\\x"] })).unwrap();
    let all = load_all(vec![user]).expect("loads");
    assert_eq!(all.len(), 134);
    assert_eq!(all.last().map(|r| r.id.as_str()), Some("imp_mine"));

    // A missing or broken override is an error, never a silent fall back to the
    // real rules (a clean test pointed at a temp folder must not run the real set).
    set(Some(std::path::Path::new(r"C:\PruneTest-does-not-exist\cleaners.json")));
    assert!(load_builtin().is_err());
    let broken = temp_file("broken", "not json");
    set(Some(&broken));
    assert!(load_builtin().is_err());
    set(None);
}
