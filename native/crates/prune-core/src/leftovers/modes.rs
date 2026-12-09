//! How hard the leftover scan looks (`leftoverModes.js`).
//!
//! Safe reports only what the program itself names (its install location
//! and registry key). Moderate adds the name search under the roots Prune
//! has always searched. Advanced walks many more places, depth-limited,
//! matching the product name, the publisher and the distinctive words of
//! the name; it finds more and is wrong more often, which is why the review
//! tiers what it finds.
use serde_json::Value;

use super::model::ScanMode;
use crate::programs::protection::Env;

/// 3.x's `normalizeScanMode`: the three names, anything else Moderate.
pub fn normalize_scan_mode(value: &Value) -> ScanMode {
    match value.as_str() {
        Some("safe") => ScanMode::Safe,
        Some("advanced") => ScanMode::Advanced,
        _ => ScanMode::Moderate,
    }
}

/// A place the Advanced walk searches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRoot {
    pub path: String,
    /// How many levels below the root the walk may go.
    pub depth: u32,
    /// Also match `.lnk` and `.url` files (Start Menu, desktops, pins).
    pub shortcuts: bool,
    /// The person's own folders: a match here is never above possible.
    pub user_data: bool,
}

/// 3.x's `advancedFileRoots`, in its order. A root whose variable is unset
/// is dropped, and a folder reached by two variables is listed once.
pub fn advanced_file_roots(env: &Env) -> Vec<FileRoot> {
    let mut roots: Vec<FileRoot> = Vec::new();
    let mut add = |base: &Option<String>, parts: &[&str], depth: u32, shortcuts: bool, user_data: bool| {
        let Some(base) = base.as_deref().filter(|b| !b.is_empty()) else { return };
        let mut path = base.trim_end_matches(['\\', '/']).to_owned();
        for part in parts {
            path.push('\\');
            path.push_str(part);
        }
        roots.push(FileRoot { path, depth, shortcuts, user_data });
    };
    let start_menu = ["Microsoft", "Windows", "Start Menu", "Programs"];
    add(&env.program_files, &[], 3, false, false);
    add(&env.program_files_x86, &[], 3, false, false);
    add(&env.program_files, &["Common Files"], 2, false, false);
    add(&env.program_files_x86, &["Common Files"], 2, false, false);
    add(&env.program_data, &[], 3, false, false);
    add(&env.app_data, &[], 3, false, false);
    add(&env.local_app_data, &[], 3, false, false);
    add(&env.local_app_data, &["Programs"], 3, false, false);
    add(&env.user_profile, &["AppData", "LocalLow"], 3, false, false);
    add(&env.temp, &[], 1, false, false);
    add(&env.app_data, &start_menu, 3, true, false);
    add(&env.program_data, &start_menu, 3, true, false);
    add(&env.user_profile, &["Desktop"], 1, true, false);
    add(&env.public, &["Desktop"], 1, true, false);
    add(&env.app_data, &["Microsoft", "Internet Explorer", "Quick Launch"], 3, true, false);
    add(&env.app_data, &["Microsoft", "Windows", "SendTo"], 1, true, false);
    add(&env.user_profile, &["Documents"], 1, false, true);
    add(&env.user_profile, &["Documents", "My Games"], 1, false, true);
    add(&env.user_profile, &["Saved Games"], 1, false, true);

    let mut seen = std::collections::HashSet::new();
    roots.retain(|r| seen.insert(r.path.to_lowercase()));
    roots
}
