//! The Advanced scan's bounded search for things whose name matches
//! (`leftoverWalk.walkForLeftovers`).
//!
//! Breadth-first over every root at once, so a budget that runs out has
//! covered every root's shallow levels (where nearly all real leftovers
//! are) before it gives up on the deep ones. A matching folder is reported
//! and not entered. Links and junctions are never followed. `truncated`
//! says the search stopped on a budget, so the caller does not present a
//! partial result as complete.
use std::path::Path;

use super::modes::FileRoot;
use crate::programs::walk::read_dir;

/// The walk's budgets and the clock it measures time with (a test can
/// hand it a fake one).
#[derive(Debug, Clone, Copy)]
pub struct WalkLimits {
    pub budget_ms: u64,
    pub max_entries: usize,
    pub now: fn() -> u64,
}

fn real_now() -> u64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

impl Default for WalkLimits {
    /// 3.x's defaults: 20 seconds and 300,000 entries.
    fn default() -> Self {
        WalkLimits { budget_ms: 20_000, max_entries: 300_000, now: real_now }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkMatch {
    pub path: String,
    pub is_directory: bool,
    /// The root it was found under.
    pub root: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WalkOutcome {
    pub matches: Vec<WalkMatch>,
    pub truncated: bool,
    pub visited: usize,
}

fn is_shortcut(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.ends_with(".lnk") || lower.ends_with(".url")
}

/// `is_match(name, full path, is directory)`; `skip_descent(name)` keeps
/// the walk out of a folder it must never enter.
pub fn walk_for_leftovers(
    roots: &[FileRoot],
    is_match: &dyn Fn(&str, &str, bool) -> bool,
    skip_descent: &dyn Fn(&str) -> bool,
    limits: &WalkLimits,
) -> WalkOutcome {
    let now = limits.now;
    let started = now();
    let mut out = WalkOutcome::default();
    let mut seen = std::collections::HashSet::new();
    let mut level: Vec<(String, u32, &FileRoot)> = roots.iter().map(|r| (r.path.clone(), r.depth, r)).collect();

    while !level.is_empty() && !out.truncated {
        let mut next = Vec::new();
        for (path, depth_left, root) in &level {
            if now().saturating_sub(started) > limits.budget_ms || out.visited >= limits.max_entries {
                out.truncated = true;
                break;
            }
            let Some(entries) = read_dir(Path::new(path)) else { continue };
            for entry in entries {
                if out.visited >= limits.max_entries {
                    out.truncated = true;
                    break;
                }
                out.visited += 1;
                if entry.is_link {
                    continue;
                }
                let full = format!(r"{}\{}", path.trim_end_matches('\\'), entry.name);
                let shortcut = root.shortcuts && is_shortcut(&entry.name);
                if !(entry.is_dir || shortcut) {
                    continue;
                }
                if is_match(&entry.name, &full, entry.is_dir) {
                    if seen.insert(full.to_lowercase()) {
                        out.matches.push(WalkMatch { path: full, is_directory: entry.is_dir, root: root.path.clone() });
                    }
                    continue;
                }
                if entry.is_dir && *depth_left > 1 && !skip_descent(&entry.name) {
                    next.push((full, depth_left - 1, *root));
                }
            }
            if out.truncated {
                break;
            }
        }
        level = next;
    }
    out
}
