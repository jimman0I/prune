//! What "Recommended" picks, from what Prune already read.
use prune_core::advice::downloads_copies;
use prune_core::disk::duplicates::{Copy, Group};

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
