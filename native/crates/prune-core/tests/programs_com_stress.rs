//! The loader runs every lookup at once, and several of them touch COM: WIC
//! decodes and WMI and Task Scheduler queries start and end an apartment per
//! call, the shell's type-icon lookup runs in an STA, and icon extraction and
//! signature checks run on worker threads with no COM of their own. When one
//! thread's CoUninitialize ends the last apartment, Windows unloads COM DLLs,
//! and a thread still running their code dies with an access violation (the
//! crash fixed in 871cb08). This runs all of them together, over and over.
//!
//! It is a test binary of its own on purpose: in a process where something
//! else has left an apartment open (a WinRT call that never uninitializes), the
//! race cannot happen and the test would pass for the wrong reason.

#![cfg(windows)]

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use prune_core::programs::loader::KeepMta;
use prune_core::programs::model::Program;
use prune_core::programs::{
    extensions, icons, package_icons, registry, signatures, store, unregistered, windows_items,
};

/// Passes each worker makes at least; every worker keeps going until all have.
const ROUNDS: usize = 30;

fn write_png(path: &std::path::Path) {
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut encoder = png::Encoder::new(file, 48, 48);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let pixels: Vec<u8> = (0..48 * 48).flat_map(|_| [200u8, 40, 40, 255]).collect();
    encoder.write_header().unwrap().write_image_data(&pixels).unwrap();
}

/// The Store rows, read on a thread that then ends its WinRT apartment, so
/// nothing in this process keeps COM alive but the workers themselves.
fn store_rows() -> Vec<Program> {
    std::thread::spawn(|| {
        let rows = store::list_store_apps();
        // SAFETY: balances the RoInitialize `read_packages` made on this thread.
        unsafe { windows::Win32::System::WinRT::RoUninitialize() };
        rows
    })
    .join()
    .unwrap()
}

/// A name, the passes it makes at least, and one pass (given its number).
type Worker<'a> = (&'a str, usize, &'a (dyn Fn(usize) + Sync));

/// Runs every worker at once, each at least its number of passes, all of them
/// until every one has: the overlap lasts the whole run.
fn run_at_once(phase: &str, workers: Vec<Worker>) {
    let finished = AtomicUsize::new(0);
    let started = Instant::now();
    let passes: Vec<usize> = std::thread::scope(|scope| {
        let handles: Vec<_> = workers
            .iter()
            .map(|&(_, at_least, work)| {
                let (finished, count) = (&finished, workers.len());
                scope.spawn(move || {
                    let mut round = 0;
                    loop {
                        work(round);
                        round += 1;
                        if round == at_least {
                            finished.fetch_add(1, Ordering::SeqCst);
                        }
                        if round >= at_least && finished.load(Ordering::SeqCst) == count {
                            return round;
                        }
                    }
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    eprintln!("{phase}: {:.1?}", started.elapsed());
    for ((name, _, _), n) in workers.iter().zip(&passes) {
        eprintln!("{n:>6} passes  {name}");
    }
}

// Machine-dependent (it needs Store apps, browser extensions, WMI and Task
// Scheduler answering) and about 60 s long in a debug build, so it is not in
// the default suite: Task 25 runs it with `cargo test -p prune-core --test
// programs_com_stress -- --ignored`.
#[test]
#[ignore = "COM stress, about 60 s, needs a desktop with Store apps"]
fn everything_that_touches_com_survives_running_at_once() {
    let dir = std::env::temp_dir().join(format!("prune-com-stress-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let png = dir.join("a.png");
    write_png(&png);

    let list = registry::list_installed_programs();
    let mut packages = store_rows();
    packages.extend(extensions::list_browser_extensions());
    assert!(!list.is_empty());

    // Phase A: ONE thread starting and ending short apartments (one per WIC
    // decode) around the threads that have none, so the last apartment ends
    // as often as possible: the shape that crashed every run before 871cb08.
    // Two such threads overlap and keep an apartment open almost all the time;
    // with that, undoing 871cb08's fix passed 3 of 3 runs of this test.
    let program_icons = || assert!(!icons::resolve_program_icons(&list).is_empty());
    let package_icons = || assert!(!package_icons::resolve_package_icons(&packages).is_empty());
    let decode = || (0..20).for_each(|_| assert!(package_icons::decode_raster(&png).is_some()));
    let type_icons = || (0..10).for_each(|_| assert!(icons::file_type_icon(".cmd").is_some()));
    // A different slice of the list each pass, nothing remembered, so every pass hashes files.
    let signatures = |round: usize| {
        let chunk = list.chunks(12).nth(round % list.len().div_ceil(12)).unwrap_or(&[]);
        signatures::resolve_signatures(chunk, &mut HashMap::new());
    };
    run_at_once(
        "short apartments",
        vec![
            ("program icons", ROUNDS, &|_| program_icons()),
            ("type icons", ROUNDS, &|_| type_icons()),
            ("signatures", ROUNDS, &signatures),
            ("apartments", ROUNDS, &|round| {
                if round % 4 == 0 {
                    package_icons();
                }
                decode();
            }),
        ],
    );
    // Phase B: everything the loader runs, the long WMI and Task Scheduler
    // apartments included (fewer passes: a WMI query takes over a second).
    run_at_once(
        "the loader's mix",
        vec![
            ("program icons", ROUNDS, &|_| program_icons()),
            ("package icons", ROUNDS, &|_| package_icons()),
            ("decode", ROUNDS, &|_| decode()),
            ("type icons", ROUNDS, &|_| type_icons()),
            ("signatures", ROUNDS, &signatures),
            ("wmi", 10, &|_| assert!(!windows_items::list_windows_features().is_empty())),
            ("task scheduler", 10, &|_| assert!(unregistered::read_machine_use().is_some())),
        ],
    );
    // Phase C: phase A again while holding what `load_all` holds, so the
    // multithreaded apartment cannot end under the threads that have none.
    let _mta = KeepMta::hold();
    run_at_once(
        "short apartments, MTA held as the loader holds it",
        vec![
            ("program icons", ROUNDS, &|_| program_icons()),
            ("type icons", ROUNDS, &|_| type_icons()),
            ("signatures", ROUNDS, &signatures),
            ("apartments", ROUNDS, &|round| {
                if round % 4 == 0 {
                    package_icons();
                }
                decode();
            }),
        ],
    );
    let _ = std::fs::remove_dir_all(&dir);
}
