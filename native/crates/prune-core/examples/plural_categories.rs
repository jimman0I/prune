//! The plural category Prune's Fluent bundles give each number, for
//! `native/tools/fix-plurals.mjs`, which must build its selects on the
//! categories Fluent applies here (intl_pluralrules' CLDR 37 data), not on
//! Node's newer ones: Romanian `few`, for one, is 0 and 2 to 19 here and also
//! 101 to 119 in Node.
//!
//!   echo [0,1,2,101] | cargo run -q -p prune-core --example plural_categories
//!
//! Reads a JSON array of numbers on stdin; prints `{ "<lang>": ["few", ...] }`
//! for every language in `i18n::LANGUAGES`. Each bundle is made as
//! `i18n.rs`'s `parse` makes it (the language code parsed as the bundle's
//! locale), and the category is the one a select picks for the number.

use std::io::Read as _;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use prune_core::i18n::LANGUAGES;
use unic_langid::LanguageIdentifier;

const PROBE: &str = "c = { $n ->\n    [zero] zero\n    [one] one\n    [two] two\n    [few] few\n    [many] many\n   *[other] other\n}\n";

fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).expect("numbers on stdin");
    let numbers: Vec<f64> = serde_json::from_str(&input).expect("a JSON array of numbers");
    let mut out = serde_json::Map::new();
    for lang in LANGUAGES {
        let langid: LanguageIdentifier = lang.parse().unwrap_or_default();
        let mut bundle = FluentBundle::new_concurrent(vec![langid]);
        bundle.add_resource(FluentResource::try_new(PROBE.to_owned()).expect("the probe parses")).expect("one message");
        let pattern = bundle.get_message("c").and_then(|m| m.value()).expect("the probe message");
        let categories = numbers
            .iter()
            .map(|&n| {
                let mut args = FluentArgs::new();
                args.set("n", FluentValue::from(n));
                let mut errors = Vec::new();
                serde_json::Value::from(bundle.format_pattern(pattern, Some(&args), &mut errors).into_owned())
            })
            .collect();
        out.insert(lang.to_owned(), serde_json::Value::Array(categories));
    }
    println!("{}", serde_json::Value::Object(out));
}
