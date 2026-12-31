//! The Deep Clean rule model and the embedded rule set (3.x `cleanerRules.js`'s
//! `normalizeRule` and `loadCleanerRules`, and `data/cleaners.json` itself).

use std::collections::{BTreeMap, HashSet};

use prune_core::clean::guards::is_excluded;
use prune_core::clean::rules::{Action, Rule, embedded_rules, load_builtin, normalize, parse_rules};
use serde_json::json;

fn rule(value: serde_json::Value) -> Rule {
    normalize(value).expect("a well-formed rule")
}

// ------------------------------------------------------------ normalizeRule

#[test]
fn synthesizes_a_delete_action_from_a_legacy_paths_rule_other_fields_carried_through_as_is() {
    let r = rule(json!({ "id": "x", "paths": ["%APPDATA%\\X\\Cache"] }));
    assert_eq!(r.id, "x");
    assert_eq!(
        r.actions,
        vec![Action::Delete {
            paths: vec!["%APPDATA%\\X\\Cache".into()],
            exclude_names: vec![],
            files_only: false,
            user_defined: false,
        }]
    );
}

#[test]
fn synthesizes_a_shell_action_from_a_legacy_command_rule() {
    let r = rule(json!({ "id": "dns", "command": "ipconfig /flushdns" }));
    assert_eq!(r.actions, vec![Action::Shell { command: "ipconfig /flushdns".into() }]);
}

#[test]
fn passes_an_already_actions_shaped_rule_through_untouched() {
    let r = rule(json!({ "id": "y", "actions": [{ "type": "sqlite.vacuum", "path": "%APPDATA%\\Y\\db" }] }));
    assert_eq!(r.actions, vec![Action::SqliteVacuum { path: "%APPDATA%\\Y\\db".into() }]);
}

#[test]
fn treats_an_empty_actions_array_as_already_normalized_not_as_missing() {
    let r = rule(json!({ "id": "z", "actions": [] }));
    assert!(r.actions.is_empty());
}

#[test]
fn throws_naming_the_rule_id_when_a_rule_has_none_of_actions_command_paths() {
    let err = normalize(json!({ "id": "malformed" })).unwrap_err();
    assert!(err.to_string().contains("malformed"), "{err}");
}

#[test]
fn actions_win_over_legacy_fields_as_in_3x() {
    // `normalizeRule` returns early for a rule that has `actions`.
    let r = rule(json!({ "id": "w", "paths": ["C:\\a"], "actions": [{ "type": "shell", "command": "x" }] }));
    assert_eq!(r.actions, vec![Action::Shell { command: "x".into() }]);
}

#[test]
fn a_legacy_rules_exclude_names_travel_into_its_delete_action() {
    let r = rule(json!({ "id": "j", "paths": ["C:\\a"], "excludeNames": ["keep.me"] }));
    let Action::Delete { exclude_names, .. } = &r.actions[0] else { panic!("{:?}", r.actions) };
    assert_eq!(exclude_names, &vec!["keep.me".to_owned()]);
}

// -------------------------------------------------------------- action kinds

#[test]
fn every_action_kind_the_engine_knows_parses_with_its_3x_fields() {
    let r = rule(json!({ "id": "all", "actions": [
        { "type": "shell", "command": "ipconfig /flushdns" },
        { "type": "delete", "paths": ["C:\\a"], "excludeNames": ["n"], "filesOnly": true, "userDefined": true },
        { "type": "sqlite.vacuum", "path": "p" },
        { "type": "winreg", "key": "HKCU\\Software\\X", "value": "V" },
        { "type": "winreg", "key": "HKCU\\Software\\Y" },
        { "type": "json", "path": "p", "address": "a/b" },
        { "type": "cookie", "path": "p" },
        { "type": "chrome.autofill", "path": "p" },
        { "type": "chrome.keywords", "path": "p" },
        { "type": "chrome.history", "path": "p" },
        { "type": "mozilla.url.history", "path": "p" },
        { "type": "mozilla.favicons", "path": "p" },
        { "type": "deepscan", "root": "~", "patterns": ["a$"] },
        { "type": "wipe.freespace" }
    ]}));
    let kinds: Vec<&str> = r.actions.iter().map(Action::kind).collect();
    assert_eq!(
        kinds,
        [
            "shell",
            "delete",
            "sqlite.vacuum",
            "winreg",
            "winreg",
            "json",
            "cookie",
            "chrome.autofill",
            "chrome.keywords",
            "chrome.history",
            "mozilla.url.history",
            "mozilla.favicons",
            "deepscan",
            "wipe.freespace"
        ]
    );
    assert_eq!(
        r.actions[1],
        Action::Delete {
            paths: vec!["C:\\a".into()],
            exclude_names: vec!["n".into()],
            files_only: true,
            user_defined: true
        }
    );
    assert_eq!(r.actions[3], Action::Winreg { key: "HKCU\\Software\\X".into(), value: Some("V".into()) });
    assert_eq!(r.actions[4], Action::Winreg { key: "HKCU\\Software\\Y".into(), value: None });
}

#[test]
fn a_deep_scan_without_a_root_starts_at_the_profile() {
    // 3.x: `action.root || '~'`.
    let r = rule(json!({ "id": "d", "actions": [{ "type": "deepscan", "patterns": ["x"] }] }));
    assert_eq!(r.actions[0], Action::Deepscan { root: "~".into(), patterns: vec!["x".into()] });
}

#[test]
fn an_unknown_action_type_names_the_rule_never_a_silent_skip() {
    let err = normalize(json!({ "id": "odd", "actions": [{ "type": "format.drive" }] })).unwrap_err();
    let text = err.to_string();
    assert!(text.contains("odd") && text.contains("format.drive"), "{text}");
}

#[test]
fn an_action_missing_its_target_names_the_rule() {
    let err = normalize(json!({ "id": "bare", "actions": [{ "type": "delete" }] })).unwrap_err();
    assert!(err.to_string().contains("bare"), "{err}");
}

#[test]
fn the_flags_default_off_and_the_fields_keep_3x_names_when_written_back() {
    let r = rule(json!({ "id": "r", "name": "N", "category": "C", "description": "D",
        "is_safe": true, "recommended": true, "confirmEveryTime": true, "requiresProgram": "Steam",
        "paths": ["C:\\a"] }));
    assert!(r.is_safe && r.recommended && r.confirm_every_time && !r.risky);
    assert_eq!(r.requires_program.as_deref(), Some("Steam"));
    assert!(!r.user_defined && !r.imported);
    let back = serde_json::to_value(&r).unwrap();
    assert_eq!(back["id"], "r");
    assert_eq!(back["is_safe"], true);
    assert_eq!(back["confirmEveryTime"], true);
    assert_eq!(back["requiresProgram"], "Steam");
    assert_eq!(back["actions"][0]["type"], "delete");
    assert_eq!(back["actions"][0]["paths"][0], "C:\\a");
    // What is off is not written, as 3.x's data does not write it.
    assert!(back.get("risky").is_none() || back["risky"] == false);
}

// ----------------------------------------------------------- the rule data

fn builtin() -> Vec<Rule> {
    // Not through the override variable: the embedded data itself.
    embedded_rules().expect("the built-in rules parse")
}

#[test]
fn embedded_rules_match_3x_data() {
    let rules = builtin();
    assert_eq!(rules.len(), 142);
    let categories: HashSet<&str> = rules.iter().map(|r| r.category.as_str()).collect();
    assert_eq!(categories.len(), 48);
    let ids: HashSet<&str> = rules.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids.len(), rules.len(), "ids are unique");

    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for r in &rules {
        for a in &r.actions {
            *kinds.entry(a.kind()).or_default() += 1;
        }
    }
    // 95 legacy `paths` rules and 12 explicit delete actions are all deletes once normalized.
    let expected: BTreeMap<&str, usize> = [
        ("delete", 116),
        ("winreg", 40),
        ("cookie", 15),
        ("deepscan", 5),
        ("chrome.history", 3),
        ("chrome.autofill", 3),
        ("chrome.keywords", 3),
        ("shell", 1),
        ("wipe.freespace", 1),
        ("recyclebin.empty", 1),
    ]
    .into_iter()
    .collect();
    assert_eq!(kinds, expected);

    assert_eq!(rules.iter().filter(|r| r.risky).count(), 41);
    assert_eq!(rules.iter().filter(|r| r.requires_program.is_some()).count(), 9);
    let asked: Vec<&str> = rules.iter().filter(|r| r.confirm_every_time).map(|r| r.id.as_str()).collect();
    assert_eq!(asked, ["system_empty_space"]);
}

#[test]
fn every_rule_has_a_name_a_category_and_a_description() {
    for r in builtin() {
        assert!(!r.name.trim().is_empty(), "{} has no name", r.id);
        assert!(!r.category.trim().is_empty(), "{} has no category", r.id);
        assert!(!r.description.trim().is_empty(), "{} has no description", r.id);
        assert!(!r.actions.is_empty(), "{} has nothing to do", r.id);
    }
}

#[test]
fn the_order_is_the_files_order() {
    let rules = builtin();
    assert_eq!(rules.first().map(|r| r.id.as_str()), Some("brave_cache"));
    assert_eq!(rules.last().map(|r| r.id.as_str()), Some("deepscan_thumbs_db"));
}

#[test]
fn the_jump_list_rule_keeps_the_pinned_folders_file_out_of_its_delete() {
    let rules = builtin();
    let r = rules.iter().find(|r| r.id == "recent_items_jumplists").expect("the rule exists");
    let Action::Delete { exclude_names, .. } = &r.actions[0] else { panic!("{:?}", r.actions) };
    // Windows keeps the pinned folders in the first; the second is an older list of the same kind.
    for name in ["f01b4d95cf55d32a.automaticDestinations-ms", "5f7b5f1e01b83767.automaticDestinations-ms"] {
        assert!(exclude_names.iter().any(|n| n == name), "{name} is deleted: {exclude_names:?}");
    }
}

#[test]
fn the_dns_rule_is_the_one_shell_rule() {
    let rules = builtin();
    let r = rules.iter().find(|r| r.id == "dns_cache").expect("the rule exists");
    assert_eq!(r.actions, vec![Action::Shell { command: "ipconfig /flushdns".into() }]);
}

#[test]
fn the_loader_returns_the_same_set_as_the_embedded_data_when_nothing_overrides_it() {
    // The override variable is tested on its own (tests/clean_rules_override.rs);
    // this binary never sets it.
    assert!(std::env::var_os("UNREVO_CLEANERS_PATH").is_none());
    assert_eq!(load_builtin().expect("loads").len(), 142);
}

#[test]
fn a_bad_rule_in_a_file_fails_the_whole_load_naming_it() {
    let err = parse_rules(r#"[{"id":"fine","paths":["C:\\a"]},{"id":"broken"}]"#).unwrap_err();
    assert!(err.to_string().contains("broken"), "{err}");
}

#[test]
fn a_file_that_is_not_a_list_of_rules_is_an_error_not_an_empty_set() {
    assert!(parse_rules("{}").is_err());
    assert!(parse_rules("not json").is_err());
}

// ------------------------------------------------------ recommended defaults

fn recommended(rules: &[Rule], id: &str) -> bool {
    rules.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("no rule {id}")).recommended
}

#[test]
fn every_shipped_rule_says_outright_whether_it_is_recommended() {
    // A new rule is never left unticked, or ticked, by omission.
    let raw: serde_json::Value =
        serde_json::from_str(include_str!("../../../../backend/src/data/cleaners.json")).unwrap();
    for rule in raw.as_array().unwrap() {
        assert!(rule["recommended"].is_boolean(), "{}", rule["id"]);
    }
}

#[test]
fn enough_is_recommended_to_make_a_scan_actionable() {
    let rules = load_builtin().unwrap();
    // Of the rules that could be: one that loses data never is.
    let could = rules.iter().filter(|r| !r.risky).count();
    assert!(rules.iter().filter(|r| r.recommended).count() > could / 2);
    for id in ["discord_cache", "chrome_cache", "nvidia_shader_cache", "thumbnail_cache_deep"] {
        assert!(recommended(&rules, id), "{id}");
    }
}

#[test]
fn nothing_costly_visible_slowing_or_empty_handed_is_recommended() {
    let rules = load_builtin().unwrap();
    for id in [
        // The only record of the time played that Prune can count from.
        "league_of_legends_logs",
        // A large download to get back.
        "npm_cache",
        "yarn_cache",
        "pip_cache",
        "nuget_cache",
        "gradle_cache",
        "electron_builder_cache",
        // Something the person can see goes.
        "recent_items_jumplists",
        "defender_history",
        "winrar_history",
        // The PC is slower afterwards.
        "windows_prefetch",
        "windows_font_cache",
    ] {
        assert!(!recommended(&rules, id), "{id}");
    }
    // A command frees nothing.
    for rule in rules.iter().filter(|r| matches!(r.actions.as_slice(), [Action::Shell { .. }])) {
        assert!(!rule.recommended, "{}", rule.id);
    }
}

#[test]
fn an_option_that_loses_data_is_marked_risky_and_never_recommended() {
    let rules = load_builtin().unwrap();
    assert!(rules.iter().any(|r| r.risky));
    for rule in rules.iter().filter(|r| r.risky) {
        assert!(!rule.recommended, "{}", rule.id);
    }
    let risky = |id: &str| rules.iter().find(|r| r.id == id).unwrap().risky;
    for id in ["brave_cookies", "brave_sessions", "chrome_history", "edge_form_history"] {
        assert!(risky(id), "{id}");
    }
    // The ones that simply rebuild themselves are not.
    assert!(!risky("brave_cache") && !risky("brave_favicons"));
}

/// A rule whose files the built-in exclusions always hold back does nothing,
/// however often it is ticked: the Recycle Bin's was one.
#[test]
fn no_rule_asks_for_files_the_exclusions_always_hold_back() {
    let blocked: Vec<String> = builtin()
        .into_iter()
        .filter(|r| {
            r.actions.iter().any(|a| match a {
                Action::Delete { paths, .. } => paths.iter().any(|p| is_excluded(&p.replace('*', "x"), &[], &[])),
                _ => false,
            })
        })
        .map(|r| r.id)
        .collect();
    // Known and left alone: it holds live malware samples, which the exclusions
    // name on purpose.
    assert_eq!(blocked, ["defender_quarantine"]);
}

#[test]
fn every_browser_with_a_cache_rule_has_a_cookies_rule_too() {
    let rules = load_builtin().expect("loads");
    for (browser, profile) in [
        ("opera", r"%APPDATA%\Opera Software\Opera Stable"),
        ("vivaldi", r"%LOCALAPPDATA%\Vivaldi\User Data"),
        ("waterfox", r"%APPDATA%\Waterfox\Profiles"),
        ("librewolf", r"%APPDATA%\librewolf\Profiles"),
    ] {
        let id = format!("{browser}_cookies");
        let rule = rules.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("no {id}"));
        // Signing someone out is never chosen for them.
        assert!(rule.risky && !rule.recommended && !rule.is_safe, "{id}");
        let said = format!("{:?}", rule.actions);
        assert!(said.contains("Cookie") && said.contains(&profile.replace('\\', "\\\\")), "{id}: {said}");
    }
}

/// What the rules added for 4.1 name.
fn paths_of<'a>(rules: &'a [Rule], id: &str) -> Vec<&'a str> {
    let rule = rules.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("no rule {id}"));
    rule.actions
        .iter()
        .flat_map(|a| match a {
            Action::Delete { paths, .. } => paths.iter().map(String::as_str).collect(),
            _ => Vec::new(),
        })
        .collect()
}

#[test]
fn the_new_rules_name_their_folders_and_are_recommended() {
    let rules = builtin();
    for (id, path) in [
        ("amd_installer_files", r"%SYSTEMDRIVE%\AMD"),
        ("nvidia_shader_cache", r"%LOCALAPPDATALOW%\NVIDIA\DXCache"),
        ("nvidia_compute_cache", r"%APPDATA%\NVIDIA\ComputeCache"),
        ("obsidian_updater", r"%LOCALAPPDATA%\obsidian-updater"),
        ("roblox_leftovers", r"%LOCALAPPDATA%\Roblox\Downloads"),
        ("fortnite_leftovers", r"%LOCALAPPDATA%\FortniteGame\Saved\Crashes"),
        ("discord_update_files", r"%LOCALAPPDATA%\Discord\packages\*.nupkg"),
        ("amd_shader_cache", r"%LOCALAPPDATA%\AMD\VkCache"),
        ("riot_client_cache", r"%APPDATA%\riot-client-ux\GPUCache"),
    ] {
        assert!(paths_of(&rules, id).contains(&path), "{id}");
        assert!(recommended(&rules, id), "{id}");
    }
}

/// These two folders are whole browser profiles, sign-ins and all.
#[test]
fn only_the_caches_are_taken_out_of_a_browser_profile() {
    let rules = builtin();
    let web = paths_of(&rules, "fortnite_leftovers").into_iter().filter(|p| p.contains("webcache"));
    let inside: Vec<&str> = paths_of(&rules, "riot_client_cache").into_iter().chain(web).collect();
    assert!(inside.len() >= 10);
    for path in inside {
        let last = path.rsplit('\\').next().unwrap();
        assert!(["Cache", "Code Cache", "GPUCache", "DawnCache"].contains(&last), "{path}");
    }
}

#[test]
fn replays_are_offered_but_never_ticked_for_anyone() {
    let rules = builtin();
    let replays = rules.iter().find(|r| r.id == "fortnite_replays").unwrap();
    assert!(replays.risky && !replays.recommended && !replays.is_safe);
    assert_eq!(paths_of(&rules, "fortnite_replays"), [r"%LOCALAPPDATA%\FortniteGame\Saved\Demos"]);
}
