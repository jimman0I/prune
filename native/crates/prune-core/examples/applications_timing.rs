//! How long the Applications screen's lookups take on this PC, for
//! `native/perf/phase2a-applications.md`.
//!
//!   cargo run --release -p prune-core --example applications_timing -- [runs]
//!
//! Each run (default 3) prints three blocks:
//! - `alone`: every lookup by itself, one after another (sizes twice: with no
//!   `folder-sizes.json`, then with the one the first walk wrote);
//! - `together cold`: the real `loader::load_all`, as the screen starts it,
//!   with no `folder-sizes.json`: each stage's arrival time;
//! - `together fresh`: the same with the `folder-sizes.json` the cold load wrote.
//!
//! "Ready" is when the list, sizes, program icons, Store apps and package icons
//! have all arrived (every row has its name, icon and size).
//!
//! Reads the machine only. The one file written is `folder-sizes.json`, in a
//! new folder under the temp directory, removed at the end of each run.

#[cfg(windows)]
fn main() {
    use std::collections::HashMap;
    use std::time::Instant;

    use prune_core::programs::{
        dates, extensions, folder_sizes, icons, launchers, loader, package_icons, registry, running, signatures, sizes,
        store, unregistered, versions, windows_items,
    };

    fn timed<R>(name: &str, f: impl FnOnce() -> R) -> R {
        let started = Instant::now();
        let r = f();
        println!("  {name:<26} {:>7.3} s", started.elapsed().as_secs_f64());
        r
    }

    fn together(sizes_path: std::path::PathBuf) {
        let traces = sizes_path.with_file_name("install-traces");
        let started = Instant::now();
        let seen = std::sync::Mutex::new(Vec::<(String, f64)>::new());
        loader::load_all(Some(sizes_path), traces, &|stage| {
            let name = format!("{stage:?}");
            let name = name.split(['(', ' ', '{']).next().unwrap_or("").to_owned();
            seen.lock().unwrap().push((name, started.elapsed().as_secs_f64()));
        });
        let all = started.elapsed().as_secs_f64();
        let seen = seen.into_inner().unwrap();
        for (name, at) in &seen {
            println!("  {at:>7.3} s  {name}");
        }
        let at = |n: &str| seen.iter().find(|(x, _)| x == n).map_or(f64::NAN, |(_, a)| *a);
        let ready =
            ["List", "Sizes", "ProgramIcons", "Store", "PackageIcons"].iter().map(|n| at(n)).fold(0.0, f64::max);
        println!("  ready {ready:.3} s, everything {all:.3} s");
    }

    let runs: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(3);
    // Held as the loader holds it, so the lookups alone run as they do there.
    let _mta = loader::KeepMta::hold();
    for run in 1..=runs {
        let dir = std::env::temp_dir().join(format!("prune-applications-timing-{}-{run}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a temp folder");
        let kept = dir.join("folder-sizes.json");

        println!("run {run}: alone");
        let list = timed("registry list", registry::list_installed_programs);
        let measured = timed("sizes (no cache)", || {
            sizes::resolve_sizes(&list, &mut folder_sizes::FolderSizeStore::load(Some(kept.clone())))
        });
        timed("sizes (cache fresh)", || {
            sizes::resolve_sizes(&list, &mut folder_sizes::FolderSizeStore::load(Some(kept.clone())))
        });
        let program_icons = timed("program icons", || icons::resolve_program_icons(&list));
        let store_rows = timed("store apps", store::list_store_apps);
        let flags = timed("store NonRemovable", store::read_non_removable);
        let mut rows = store_rows.clone();
        rows.extend(timed("extensions", extensions::list_browser_extensions));
        let package = timed("package icons", || package_icons::resolve_package_icons(&rows));
        let signed = timed("signatures", || signatures::resolve_signatures(&list, &mut HashMap::new()));
        let found = timed("versions", || versions::resolve_versions(&list));
        let dated = timed("install dates", || dates::resolve_install_dates(&list));
        let folders = timed("not registered", || unregistered::list_unregistered_programs(&list));
        let items = timed("features + updates", || {
            let mut items = windows_items::list_windows_features();
            items.extend(windows_items::list_windows_updates());
            items
        });
        let runners = timed("running (with Steam's list)", || {
            let steam = launchers::read_steam_apps(launchers::steam_root_from(&list).as_deref());
            running::running_programs(&list, &steam)
        });
        println!(
            "  counts: {} rows, {} sizes, {} icons, {} Store apps, {} flags, {} package icons, {} signatures, \
             {} versions, {} dates, {} not registered, {} Windows items, {} running",
            list.len(),
            measured.sizes.len(),
            program_icons.len(),
            store_rows.len(),
            flags.len(),
            package.len(),
            signed.len(),
            found.len(),
            dated.len(),
            folders.len(),
            items.len(),
            runners.len()
        );
        let _ = std::fs::remove_file(&kept);

        println!("run {run}: together cold");
        together(kept.clone());
        println!("run {run}: together fresh");
        together(kept);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("applications_timing reads Windows' own lists: Windows only");
}
