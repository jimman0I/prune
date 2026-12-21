//! Restarting as administrator (3.x `relaunchAdmin.test.cjs`): what the new
//! instance reads from its command line and how it waits for the old one. The
//! Windows prompt itself is never raised by a test.

use std::cell::Cell;
use std::time::{Duration, Instant};

use prune_core::relaunch::{RELAUNCH_FLAG, parse_relaunch_arg, process_is_alive, relaunch_argument, wait_for_exit};

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn the_argument_names_the_old_process() {
    assert_eq!(RELAUNCH_FLAG, "--prune-relaunch-after");
    assert_eq!(relaunch_argument(4242), "--prune-relaunch-after=4242");
    assert_eq!(parse_relaunch_arg(&args(&["Prune.exe", &relaunch_argument(4242)])), Some(4242));
    assert_eq!(parse_relaunch_arg(&args(&["a", "b", "--prune-relaunch-after=7", "c"])), Some(7));
}

#[test]
fn only_a_plain_number_of_a_sane_length_is_a_process_id() {
    for bad in [
        "--prune-relaunch-after=",
        "--prune-relaunch-after=0",
        "--prune-relaunch-after=-5",
        "--prune-relaunch-after=12a",
        "--prune-relaunch-after=1234567890",
        "--prune-relaunch-after= 12",
        "--prune-relaunch-after=1;calc",
        "--prune-relaunch-after",
        "prune-relaunch-after=12",
    ] {
        assert_eq!(parse_relaunch_arg(&args(&["Prune.exe", bad])), None, "{bad}");
    }
    assert_eq!(parse_relaunch_arg(&[]), None);
}

#[test]
fn it_waits_until_the_process_is_gone_and_says_so() {
    let polls = Cell::new(0);
    let gone = wait_for_exit(9, Duration::from_secs(5), Duration::from_millis(1), |_| {
        polls.set(polls.get() + 1);
        polls.get() < 4
    });
    assert!(gone);
    assert_eq!(polls.get(), 4);
}

#[test]
fn it_gives_up_on_a_process_that_will_not_die_and_says_so() {
    let start = Instant::now();
    let gone = wait_for_exit(9, Duration::from_millis(60), Duration::from_millis(5), |_| true);
    assert!(!gone);
    assert!(start.elapsed() >= Duration::from_millis(60));
    // A process that is already gone is not waited for at all.
    let start = Instant::now();
    assert!(wait_for_exit(9, Duration::from_secs(5), Duration::from_secs(1), |_| false));
    assert!(start.elapsed() < Duration::from_millis(500));
}

#[cfg(windows)]
#[test]
fn a_real_process_is_alive_until_it_exits() {
    assert!(process_is_alive(std::process::id()));
    let mut child = std::process::Command::new("cmd").args(["/c", "exit", "0"]).spawn().unwrap();
    let pid = child.id();
    child.wait().unwrap();
    // The id may be reused by someone else a moment later, so wait for the
    // real answer rather than ask once.
    assert!(wait_for_exit(pid, Duration::from_secs(5), Duration::from_millis(20), process_is_alive));
}
