//! The icon beside each Deep Clean category: the program's own, taken from its
//! executable (3.x `cleanerCategoryIcons.js` with `cleanerIcons.json`).
//!
//! A category whose program is not here has none and keeps its lettered tile:
//! an ordinary outcome, not a failure.
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use serde_json::Value;

use super::expand::expand_path;
use crate::programs::icons::{IconImage, extract_many};

const EMBEDDED: &str = include_str!("../../../../../backend/src/data/cleanerIcons.json");

/// The categories only the rules added since 4.1 have (see `rules.rs`).
const ADDED: &str = include_str!("category_icons_4x.json");

/// Category → the paths to try, in order. A category with no paths, as one
/// whose program moves with every version, keeps its lettered tile.
pub fn icon_map() -> BTreeMap<String, Vec<String>> {
    let mut map = parse_map(EMBEDDED);
    map.extend(parse_map(ADDED));
    map
}

/// An entry that is not a list (the file's comment, a mistake) is left out.
pub fn parse_map(json: &str) -> BTreeMap<String, Vec<String>> {
    let Ok(Value::Object(map)) = serde_json::from_str(json) else { return BTreeMap::new() };
    let paths = |v: &Value| Some(v.as_array()?.iter().filter_map(Value::as_str).map(str::to_owned).collect());
    map.iter().filter_map(|(category, v)| Some((category.clone(), paths(v)?))).collect()
}

/// Category → the first of its paths that is on this PC.
pub fn pick_sources(map: &BTreeMap<String, Vec<String>>, exists: &dyn Fn(&str) -> bool) -> BTreeMap<String, String> {
    let first = |paths: &Vec<String>| paths.iter().map(|p| expand_path(p)).find(|p| !p.is_empty() && exists(p));
    map.iter().filter_map(|(category, paths)| Some((category.clone(), first(paths)?))).collect()
}

/// Reads the icons. Tens of milliseconds of file work: call it off the UI thread.
pub fn category_icons() -> HashMap<String, IconImage> {
    let sources = pick_sources(&icon_map(), &|p| Path::new(p).exists());
    // Two categories can share a program (Windows' own): each file is read once.
    let mut distinct: Vec<(String, i32)> = sources.values().map(|p| (p.clone(), 0)).collect();
    distinct.sort();
    distinct.dedup();
    let icons: HashMap<String, IconImage> =
        extract_many(&distinct).into_iter().filter_map(|((path, _), icon)| Some((path, icon?))).collect();
    sources.into_iter().filter_map(|(category, path)| Some((category, icons.get(&path)?.clone()))).collect()
}
