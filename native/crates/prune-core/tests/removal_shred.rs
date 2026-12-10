//! Overwrite before deleting (`lib/shredFile.test.js`), the part the
//! permanent destination uses. Deep Clean's Shred (progress, stopping, the
//! refuse guard) comes with Phase 3.
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use prune_core::removal::shred::{Stage, normalize_passes, shred_file, shred_paths};

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn dir(tag: &str) -> Dir {
    static N: AtomicU64 = AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!(
        "PruneTest-shred-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    Dir(p)
}
fn s(p: &Path) -> String {
    p.display().to_string()
}
fn no_stage(_: Stage, _: &Path) {}

#[test]
fn accepts_only_1_or_3_and_falls_back_to_1() {
    assert_eq!((normalize_passes(1), normalize_passes(3), normalize_passes(7), normalize_passes(0)), (1, 3, 1, 1));
}

#[test]
fn overwrites_the_bytes_before_the_file_goes() {
    let d = dir("zeros");
    let f = d.0.join("secret.txt");
    fs::write(&f, b"the original secret content").unwrap();
    let seen = RefCell::new(Vec::new());
    let bytes = shred_file(&s(&f), 1, &|stage, p| {
        if stage == Stage::Overwritten {
            *seen.borrow_mut() = fs::read(p).unwrap();
        }
    })
    .unwrap();
    assert_eq!(bytes, 27);
    assert_eq!(*seen.borrow(), vec![0u8; 27]);
    assert!(!f.exists());
}

#[test]
fn three_passes_overwrite_with_random_data() {
    let d = dir("random");
    let f = d.0.join("secret.bin");
    let original = vec![0xABu8; 4096];
    fs::write(&f, &original).unwrap();
    let seen = RefCell::new(Vec::new());
    shred_file(&s(&f), 3, &|stage, p| {
        if stage == Stage::Overwritten {
            *seen.borrow_mut() = fs::read(p).unwrap();
        }
    })
    .unwrap();
    let after = seen.borrow();
    assert_eq!(after.len(), 4096);
    assert_ne!(*after, original);
    assert_ne!(*after, vec![0u8; 4096], "random, not zeros");
}

#[test]
fn renames_the_file_to_a_random_name_before_removing_it() {
    let d = dir("rename");
    let f = d.0.join("named-after-something.txt");
    fs::write(&f, b"x").unwrap();
    let renamed = RefCell::new(PathBuf::new());
    shred_file(&s(&f), 1, &|stage, p| {
        if stage == Stage::Renamed {
            *renamed.borrow_mut() = p.to_path_buf();
        }
    })
    .unwrap();
    let name = renamed.borrow().file_name().unwrap().to_string_lossy().into_owned();
    assert_eq!(name.len(), 16);
    assert!(name.chars().all(|c| c.is_ascii_hexdigit()));
    assert_eq!(fs::read_dir(&d.0).unwrap().count(), 0);
}

#[test]
fn handles_an_empty_file_and_clears_the_read_only_attribute() {
    let d = dir("ro");
    let empty = d.0.join("empty.txt");
    fs::write(&empty, b"").unwrap();
    assert_eq!(shred_file(&s(&empty), 1, &no_stage).unwrap(), 0);
    let ro = d.0.join("ro.txt");
    fs::write(&ro, b"read only").unwrap();
    let mut perms = fs::metadata(&ro).unwrap().permissions();
    perms.set_readonly(true);
    fs::set_permissions(&ro, perms).unwrap();
    assert_eq!(shred_file(&s(&ro), 1, &no_stage).unwrap(), 9);
    assert!(!ro.exists());
}

#[test]
fn refuses_a_directory_and_a_missing_file() {
    let d = dir("refuse");
    assert!(shred_file(&s(&d.0), 1, &no_stage).is_err());
    assert!(d.0.exists());
    assert!(shred_file(&s(&d.0.join("nope")), 1, &no_stage).is_err());
}

#[cfg(windows)]
#[test]
fn leaves_the_file_in_place_with_its_read_only_flag_when_it_cannot_be_opened() {
    use std::os::windows::fs::OpenOptionsExt;
    let d = dir("held");
    let f = d.0.join("held.txt");
    fs::write(&f, b"keep me").unwrap();
    let mut perms = fs::metadata(&f).unwrap().permissions();
    perms.set_readonly(true);
    fs::set_permissions(&f, perms).unwrap();
    let _held = fs::OpenOptions::new().read(true).share_mode(0).open(&f).unwrap();
    assert!(shred_file(&s(&f), 1, &no_stage).is_err());
    drop(_held);
    assert_eq!(fs::read(&f).unwrap(), b"keep me");
    assert!(fs::metadata(&f).unwrap().permissions().readonly());
    let mut perms = fs::metadata(&f).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    perms.set_readonly(false);
    fs::set_permissions(&f, perms).unwrap();
}

#[test]
fn shreds_files_and_whole_folders_recursively_and_removes_the_emptied_folders() {
    let d = dir("tree");
    fs::create_dir_all(d.0.join(r"Vendor\cache\deep")).unwrap();
    fs::write(d.0.join(r"Vendor\a.bin"), [1u8; 10]).unwrap();
    fs::write(d.0.join(r"Vendor\cache\deep\b.bin"), [1u8; 5]).unwrap();
    fs::write(d.0.join("loose.txt"), [1u8; 3]).unwrap();
    let out = shred_paths(&[s(&d.0.join("Vendor")), s(&d.0.join("loose.txt"))], 1);
    assert!(out.failed.is_empty(), "{:?}", out.failed);
    assert_eq!(out.bytes, 18);
    assert_eq!(out.shredded.len(), 3);
    assert_eq!(fs::read_dir(&d.0).unwrap().count(), 0);
}

#[cfg(windows)]
#[test]
fn one_failing_file_does_not_abort_the_rest_and_its_folder_is_kept() {
    use std::os::windows::fs::OpenOptionsExt;
    let d = dir("partial");
    fs::create_dir_all(d.0.join("Vendor")).unwrap();
    fs::write(d.0.join(r"Vendor\held.bin"), [1u8; 4]).unwrap();
    fs::write(d.0.join(r"Vendor\free.bin"), [1u8; 4]).unwrap();
    let _held = fs::OpenOptions::new().read(true).share_mode(0).open(d.0.join(r"Vendor\held.bin")).unwrap();
    let out = shred_paths(&[s(&d.0.join("Vendor"))], 1);
    assert_eq!(out.failed.len(), 1);
    assert!(out.failed[0].path.ends_with("held.bin"));
    assert!(!d.0.join(r"Vendor\free.bin").exists());
    assert!(d.0.join("Vendor").exists(), "a folder still holding a file is kept");
}

#[cfg(windows)]
#[test]
fn removes_a_junction_as_a_link_and_never_overwrites_what_it_points_at() {
    let d = dir("junction");
    let target = d.0.join("target");
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("precious.txt"), b"untouched").unwrap();
    let folder = d.0.join("Vendor");
    fs::create_dir_all(&folder).unwrap();
    let cmd = prune_core::system::system_program("cmd.exe").unwrap();
    let link = s(&folder.join("link"));
    assert!(
        std::process::Command::new(cmd)
            .args(["/c", "mklink", "/J", &link, &s(&target)])
            .output()
            .unwrap()
            .status
            .success()
    );
    let out = shred_paths(&[s(&folder)], 1);
    assert!(out.failed.is_empty(), "{:?}", out.failed);
    assert!(!folder.exists());
    assert_eq!(fs::read(target.join("precious.txt")).unwrap(), b"untouched");
}

#[test]
fn a_path_that_does_not_exist_is_a_failure_entry_not_a_panic() {
    let d = dir("missing");
    let out = shred_paths(&[s(&d.0.join("nope"))], 1);
    assert_eq!(out.failed.len(), 1);
}
