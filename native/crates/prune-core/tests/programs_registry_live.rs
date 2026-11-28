//! The registry read, against this PC and against what 3.x's `/api/programs`
//! returned for the same registry. Windows only; the 3.x comparison runs
//! when `PRUNE_3X_PROGRAMS` names a saved copy of that response.

#![cfg(windows)]

use std::collections::BTreeMap;

use prune_core::programs::registry::list_installed_programs;
use serde_json::Value;

#[test]
fn a_real_windows_install_lists_programs() {
    let programs = list_installed_programs();
    assert!(programs.len() > 5, "only {} programs", programs.len());
    assert!(programs.iter().all(|p| !p.name.is_empty() && !p.id.is_empty()));
    let mut ids: Vec<&str> = programs.iter().map(|p| p.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), programs.len(), "ids are not unique");
}

#[test]
fn matches_3x_row_for_row() {
    let Some(path) = std::env::var_os("PRUNE_3X_PROGRAMS") else { return };
    let theirs: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let theirs: BTreeMap<String, &Value> =
        theirs["programs"].as_array().unwrap().iter().map(|p| (p["id"].as_str().unwrap().to_owned(), p)).collect();
    let ours = list_installed_programs();

    let our_ids: Vec<&str> = ours.iter().map(|p| p.id.as_str()).collect();
    let their_ids: Vec<&str> = theirs.keys().map(String::as_str).collect();
    let mut a = our_ids.clone();
    a.sort_unstable();
    assert_eq!(a, their_ids, "the same rows");

    // A REG_SZ holding text after an embedded NUL (Roblox's DisplayName does)
    // reads, in Windows' own API, as the text before it; 3.x kept the tail.
    let c = |v: Option<&str>| v.map(|s| s.split('\0').next().unwrap_or("").to_owned());
    for p in &ours {
        let t = theirs[&p.id];
        assert_eq!(Some(p.name.clone()), c(t["name"].as_str()), "{}", p.id);
        assert_eq!(Some(p.publisher.clone()), c(t["publisher"].as_str()), "{}", p.id);
        assert_eq!(Some(p.version.clone()), c(t["version"].as_str()), "{}", p.id);
        assert_eq!(p.install_date.as_deref(), t["installDate"].as_str(), "{}", p.id);
        assert_eq!(p.size_bytes, t["sizeBytes"].as_u64(), "{}", p.id);
        assert_eq!(p.uninstall_string.as_deref(), t["uninstallString"].as_str(), "{}", p.id);
        assert_eq!(p.install_location.as_deref(), t["installLocation"].as_str(), "{}", p.id);
        assert_eq!(p.registry_key.as_deref(), t["registryKey"].as_str(), "{}", p.id);
        assert_eq!(p.display_icon.as_deref(), t["displayIcon"].as_str(), "{}", p.id);
        assert_eq!(p.architecture.map(|a| a.label()), t["architecture"].as_str(), "{}", p.id);
        assert_eq!(p.website.as_deref(), t["website"].as_str(), "{}", p.id);
        assert_eq!(p.is_orphaned(), t["health"]["orphaned"].as_bool().unwrap(), "{}", p.id);
    }
}
