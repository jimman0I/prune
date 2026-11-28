//! Real sizes for the programs whose registry entry has no EstimatedSize
//! (`services/programSizes.js`): 43 of 132 on the machine this was written
//! on. Three sources, most trusted first: Steam's or Epic's own record of
//! the game, then the program's InstallLocation measured on disk, then the
//! folder its uninstaller lives in, but only when no other program shares
//! that folder.

use std::collections::HashMap;

use super::folder_sizes::{FolderSizeStore, exclusion_key};
use super::launchers::{
    LauncherApp, SteamApp, match_launcher_app, parse_steam_app_id, read_epic_apps, read_gog_apps, read_steam_apps,
    steam_root_from,
};
use super::model::Program;
use super::paths::{is_strictly_inside, size_source_for};

/// 3.x tests `installLocation` for truthiness: an empty string is none.
fn has_location(program: &Program) -> bool {
    program.install_location.as_deref().is_some_and(|l| !l.is_empty())
}

/// A folder to measure, and which nested folders belong to other rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderJob {
    pub folder: String,
    pub nested: Vec<String>,
    /// Which folders are left out is part of what was measured.
    pub exclusions: String,
}

/// What to do for each program, decided without touching the disk.
#[derive(Debug, Default)]
pub struct Plan {
    /// Sizes a launcher stated outright.
    pub direct: HashMap<String, u64>,
    /// `(program id, folder)`: the program takes the folder's measured size.
    pub assign: Vec<(String, String)>,
    pub jobs: Vec<FolderJob>,
}

pub fn plan_sizes(programs: &[Program], steam: &HashMap<String, SteamApp>, launchers: &[LauncherApp]) -> Plan {
    // How many programs would fall back to each folder. A folder several
    // entries share is a launcher's directory, and measuring it hands every
    // one of them the same wrong number. A Steam app is sized from its
    // manifest, so it must not count toward the folder's share.
    let mut fallback_users: HashMap<String, usize> = HashMap::new();
    for program in programs.iter().filter(|p| !has_location(p)) {
        if program.uninstall_string.as_deref().and_then(parse_steam_app_id).is_some() {
            continue;
        }
        if let Some(folder) = size_source_for(program) {
            *fallback_users.entry(folder).or_default() += 1;
        }
    }

    // Every folder that belongs to something, so a measure can leave out the
    // ones that are not its own (Steam's own entry must not count every game).
    let mut all_folders: Vec<String> = programs.iter().filter_map(size_source_for).collect();
    all_folders.extend(steam.values().filter_map(|a| a.path.clone()));
    all_folders.extend(launchers.iter().map(|a| a.install_location.clone()).filter(|l| !l.is_empty()));

    let mut plan = Plan::default();
    for program in programs {
        if program.size_bytes.is_some() {
            continue;
        }
        if let Some(app_id) = program.uninstall_string.as_deref().and_then(parse_steam_app_id) {
            // Steam knows exactly, and the folder route would be wrong anyway.
            if let Some(size) = steam.get(&app_id).and_then(|a| a.size_bytes) {
                plan.direct.insert(program.id.clone(), size);
            }
            continue;
        }
        let launcher = match_launcher_app(program, launchers);
        if let Some(size) = launcher.and_then(|l| l.size_bytes) {
            plan.direct.insert(program.id.clone(), size);
            continue;
        }
        let Some(folder) = launcher.map(|l| l.install_location.clone()).or_else(|| size_source_for(program)) else {
            continue;
        };
        // The shared-folder refusal applies only to a folder guessed from the
        // uninstaller: a launcher naming the game's own directory is a record.
        if launcher.is_none() && !has_location(program) && fallback_users.get(&folder).copied().unwrap_or(0) > 1 {
            continue;
        }
        if !plan.jobs.iter().any(|j| j.folder == folder) {
            let nested: Vec<String> =
                all_folders.iter().filter(|o| **o != folder && is_strictly_inside(o, &folder)).cloned().collect();
            let mut keys: Vec<String> = nested.iter().map(|n| exclusion_key(n)).collect();
            keys.sort();
            plan.jobs.push(FolderJob { folder: folder.clone(), nested, exclusions: keys.join("|") });
        }
        plan.assign.push((program.id.clone(), folder));
    }
    plan
}

#[derive(Debug, Default)]
pub struct SizeOutcome {
    pub sizes: HashMap<String, u64>,
    /// Folders shown from a size more than a day old, to measure again once
    /// the window has settled (`refreshStaleSizes`).
    pub stale: Vec<FolderJob>,
}

fn measure_all(jobs: &[FolderJob]) -> Vec<u64> {
    #[cfg(windows)]
    return super::walk::measure_many(&jobs.iter().map(|j| (j.folder.clone(), j.nested.clone())).collect::<Vec<_>>());
    #[cfg(not(windows))]
    vec![0; jobs.len()]
}

/// `{ programId: bytes }` for the programs the registry gave no size.
pub fn resolve_sizes(programs: &[Program], store: &mut FolderSizeStore) -> SizeOutcome {
    let steam = read_steam_apps(steam_root_from(programs).as_deref());
    let mut launchers = read_epic_apps();
    launchers.extend(read_gog_apps());
    let plan = plan_sizes(programs, &steam, &launchers);

    let mut outcome = SizeOutcome { sizes: plan.direct.clone(), stale: Vec::new() };
    let mut known: HashMap<String, u64> = HashMap::new();
    let mut to_measure = Vec::new();
    for job in &plan.jobs {
        match store.lookup(&job.folder, &job.exclusions) {
            Some(kept) => {
                known.insert(job.folder.clone(), kept.bytes);
                if !kept.fresh {
                    outcome.stale.push(job.clone());
                }
            }
            None => to_measure.push(job.clone()),
        }
    }
    for (job, bytes) in to_measure.iter().zip(measure_all(&to_measure)) {
        store.set(&job.folder, &job.exclusions, bytes);
        known.insert(job.folder.clone(), bytes);
    }
    store.save();

    for (id, folder) in &plan.assign {
        // Zero means the folder is gone or empty, which would read as "this
        // program is free"; it usually means the entry is stale.
        if let Some(bytes) = known.get(folder).copied().filter(|b| *b > 0) {
            outcome.sizes.insert(id.clone(), bytes);
        }
    }
    outcome
}

/// Measures again the folders shown from an out-of-date size, and keeps the
/// new figures for the next launch. Returns how many were refreshed.
pub fn refresh_stale(jobs: &[FolderJob], store: &mut FolderSizeStore) -> usize {
    for (job, bytes) in jobs.iter().zip(measure_all(jobs)) {
        store.set(&job.folder, &job.exclusions, bytes);
    }
    store.save();
    jobs.len()
}
