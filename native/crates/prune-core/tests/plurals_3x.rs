//! The plural messages against Prune 3.x itself. Opt-in: the cases come from
//! 3.x's own i18n code, which runs in Node, so this is run by
//! `node native/tools/check-plurals.mjs`, which writes them and passes their
//! path in `PRUNE_3X_PLURALS`.

use std::collections::BTreeMap;

use prune_core::i18n::{Catalog, FluentValue, count};

#[test]
#[ignore = "needs 3.x's text: run node native/tools/check-plurals.mjs"]
fn plural_messages_print_what_3x_prints() {
    let path = std::env::var("PRUNE_3X_PLURALS").expect("PRUNE_3X_PLURALS: run node native/tools/check-plurals.mjs");
    let json = std::fs::read_to_string(&path).unwrap();
    let cases: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
    let mut compared: BTreeMap<String, usize> = BTreeMap::new();
    let mut mismatches = Vec::new();
    for case in &cases {
        let field = |name: &str| case[name].as_str().unwrap_or_else(|| panic!("case without {name}: {case}"));
        let (group, lang, key, expected) = (field("group"), field("lang"), field("key"), field("expected"));
        let args: Vec<(&str, FluentValue)> = case["args"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(name, value)| {
                let value = match value {
                    serde_json::Value::Number(n) => count(n.as_u64().unwrap() as usize),
                    serde_json::Value::String(s) => FluentValue::from(s.clone()),
                    other => panic!("argument {name} is {other}"),
                };
                (name.as_str(), value)
            })
            .collect();
        // Phase 1 keeps Fluent's isolating marks around placeables in
        // right-to-left languages; 3.x never had them.
        let got = Catalog::load(lang).t(key, &args).replace(['\u{2068}', '\u{2069}'], "");
        *compared.entry(group.to_owned()).or_default() += 1;
        if got != expected {
            mismatches.push(format!("{lang} {key} {}: 3.x {expected:?}, 4.0 {got:?}", case["args"]));
        }
    }
    for (group, n) in &compared {
        println!("{group}: {n} compared");
    }
    println!("{} compared, {} mismatches", cases.len(), mismatches.len());
    for line in mismatches.iter().take(50) {
        println!("MISMATCH {line}");
    }
    assert!(!cases.is_empty(), "no cases in {path}");
    assert!(mismatches.is_empty(), "{} of {} differ from 3.x", mismatches.len(), cases.len());
}
