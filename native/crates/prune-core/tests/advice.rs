//! What "Recommended" picks, from what Prune already read.
use prune_core::advice::{downloads_copies, opened_from, unopened};
use prune_core::disk::duplicates::{Copy, Group};
use prune_core::programs::model::{Program, Source};

const DOWNLOADS: &str = r"C:\Users\Pat\Downloads";

fn group(paths: &[&str]) -> Group {
    let files = paths.iter().map(|p| Copy { path: (*p).into(), size: 10, modified: None }).collect();
    Group { digest: paths[0].into(), size: 10, files }
}

#[test]
fn a_copy_in_downloads_goes_when_another_is_kept_elsewhere() {
    let g = group(&[r"C:\Users\Pat\Pictures\a.jpg", r"c:\users\pat\downloads\a.jpg"]);
    assert_eq!(downloads_copies(&[g], DOWNLOADS), vec![r"c:\users\pat\downloads\a.jpg".to_owned()]);
}

#[test]
fn one_copy_stays_when_all_are_in_downloads() {
    let g = group(&[
        r"C:\Users\Pat\Downloads\setup (1).exe",
        r"C:\Users\Pat\Downloads\setup.exe",
        r"C:\Users\Pat\Downloads\old\setup.exe",
    ]);
    let ticked = downloads_copies(&[g], DOWNLOADS);
    assert_eq!(ticked.len(), 2);
    assert!(!ticked.contains(&r"C:\Users\Pat\Downloads\setup.exe".to_owned()), "the plainest name stays");
}

#[test]
fn nothing_outside_downloads_is_ticked_and_a_look_alike_folder_is_outside() {
    let g = group(&[r"C:\Users\Pat\Pictures\a.jpg", r"C:\Users\Pat\Downloads2\a.jpg"]);
    assert!(downloads_copies(&[g], DOWNLOADS).is_empty());
    assert!(downloads_copies(&[group(&[r"C:\a", r"C:\b"])], "").is_empty());
}

fn rot13(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'a'..='z' => (((c as u8 - b'a' + 13) % 26) + b'a') as char,
            'A'..='Z' => (((c as u8 - b'A' + 13) % 26) + b'A') as char,
            _ => c,
        })
        .collect()
}

/// A Windows record of an opening: 72 bytes, the time at byte 60.
fn record(ms: u64) -> Vec<u8> {
    let mut data = vec![0_u8; 72];
    let filetime = (ms + 11_644_473_600_000) * 10_000;
    data[60..68].copy_from_slice(&filetime.to_le_bytes());
    data
}

#[test]
fn windows_own_record_of_an_opening_is_read() {
    let name = rot13(r"{6D809377-6AF0-444B-8957-A3773F02200E}\Acme\Studio\studio.exe");
    let (path, ms) = opened_from(&name, &record(1_700_000_000_000), r"C:\Program Files").expect("an opening");
    assert_eq!(path, r"c:\program files\acme\studio\studio.exe");
    assert_eq!(ms, 1_700_000_000_000);
    assert!(opened_from(&name, &record(0)[..16], r"C:\Program Files").is_none(), "a short record says nothing");
    assert!(opened_from(&rot13("UEME_CTLSESSION"), &record(5), r"C:\Program Files").is_none(), "not a program");
    let mut never = record(1);
    never[60..68].fill(0);
    assert!(opened_from(&name, &never, r"C:\Program Files").is_none(), "never opened is not a date");
}

const DAY: u64 = 86_400_000;
const NOW: u64 = 1_800_000_000_000;

fn program(id: &str, folder: &str) -> Program {
    Program {
        id: id.into(),
        name: id.into(),
        install_location: Some(folder.into()),
        source: Source::Registry,
        ..Program::default()
    }
}

#[test]
fn a_program_is_unused_only_on_evidence() {
    let programs = [
        program("old", r"C:\Program Files\Old"),
        program("fresh", r"C:\Program Files\Fresh"),
        program("silent", r"C:\Program Files\Silent"),
        program("running", r"C:\Program Files\Running"),
        program("shared", r"C:\Program Files"),
    ];
    let opened = [
        (r"c:\program files\old\old.exe".to_owned(), NOW - 400 * DAY),
        (r"c:\program files\fresh\a.exe".to_owned(), NOW - 400 * DAY),
        (r"c:\program files\fresh\b.exe".to_owned(), NOW - 2 * DAY),
        (r"c:\program files\running\r.exe".to_owned(), NOW - 400 * DAY),
    ];
    let busy = [r"C:\Program Files\Running\agent.exe".to_owned()];
    let found = unopened(&programs, &opened, &busy, NOW);
    // "silent" has no record: that is not evidence. "shared" is not its own folder.
    assert_eq!(found, vec![("old".to_owned(), NOW - 400 * DAY)]);
}
