//! The crash log: a file on this PC that says where Prune fell over. Only ever
//! written in a temp folder here.
use prune_core::crash_log;

const CHILD: &str = "PRUNE_TEST_CRASH_LOG";

fn scratch(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("PruneTest-crash-{name}-{}", std::process::id()))
}

#[test]
fn a_panic_is_written_down_with_the_version_and_the_place() {
    if let Ok(file) = std::env::var(CHILD) {
        crash_log::install(file.into(), "9.9.9");
        panic!("the disk said {}", "no");
    }
    let dir = scratch("panic");
    let file = dir.join("Prune").join("crash.log");
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "a_panic_is_written_down_with_the_version_and_the_place", "--nocapture"])
        .env(CHILD, &file)
        .output()
        .unwrap();
    assert!(!out.status.success(), "the child was meant to panic");
    let said = std::fs::read_to_string(&file).unwrap();
    for part in ["Prune 9.9.9", "the disk said no", "crash_log.rs:"] {
        assert!(said.contains(part), "{part}: {said}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn it_adds_to_the_log_and_never_lets_it_grow_without_end() {
    let dir = scratch("size");
    let file = dir.join("crash.log");
    crash_log::append(&file, "first").unwrap();
    crash_log::append(&file, "second").unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "first\nsecond\n");
    for n in 0..600 {
        crash_log::append(&file, &format!("{n} {}", "x".repeat(300))).unwrap();
    }
    let said = std::fs::read_to_string(&file).unwrap();
    assert!(said.len() <= crash_log::MOST, "{}", said.len());
    assert!(said.contains("599 x"), "the newest is kept");
    assert!(!said.contains("first"), "the oldest goes");
    std::fs::remove_dir_all(dir).unwrap();
}
