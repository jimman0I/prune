//! The category icons (3.x `cleanerCategoryIcons.test.js`). The last test reads
//! real icons from whatever is installed here and writes nothing.
use std::collections::BTreeSet;

use prune_core::clean::category_icons::{category_icons, icon_map, parse_map, pick_sources};
use prune_core::clean::rules::load_builtin;

#[test]
fn the_first_path_that_exists_is_used_and_a_category_with_none_is_left_out() {
    let map = parse_map(
        r#"{"_comment":"words","A":["C:\\no.exe","C:\\two.exe","C:\\three.ico"],"B":["C:\\no.exe"],"C":7,"D":[5,"C:\\three.ico"]}"#,
    );
    assert_eq!(map.keys().collect::<Vec<_>>(), ["A", "B", "D"]);
    let found = pick_sources(&map, &|p| p != r"C:\no.exe");
    assert_eq!(
        found.into_iter().collect::<Vec<_>>(),
        [("A".to_owned(), r"C:\two.exe".to_owned()), ("D".to_owned(), r"C:\three.ico".to_owned())]
    );
    assert!(parse_map("not json").is_empty() && parse_map("[]").is_empty());
}

#[test]
fn every_category_has_an_entry_and_every_entry_a_category() {
    let categories: BTreeSet<String> = load_builtin().unwrap().into_iter().map(|r| r.category).collect();
    assert_eq!(icon_map().into_keys().collect::<BTreeSet<_>>(), categories);
}

#[test]
fn every_path_uses_a_variable_that_is_understood() {
    let all = pick_sources(&icon_map(), &|p| {
        assert!(!p.contains('%'), "{p}");
        false
    });
    assert!(all.is_empty());
}

#[cfg(windows)]
#[test]
fn windows_own_categories_have_an_icon_here() {
    let icons = category_icons();
    assert!(!icons.is_empty());
    for (category, icon) in icons {
        assert_eq!(icon.rgba.len(), (icon.width * icon.height * 4) as usize, "{category}");
    }
}
