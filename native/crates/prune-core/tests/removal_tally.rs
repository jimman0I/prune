//! `pathTally.test.js`: what a removed path held, and the counts a removal
//! reports.
use std::fs;
use std::path::PathBuf;

use prune_core::removal::model::{Counts, MovedFile, RegistryTarget};
use prune_core::removal::tally::{Tally, removal_counts, tally_path};

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn dir(tag: &str) -> Dir {
    let p = std::env::temp_dir().join(format!("PruneTest-tally-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    Dir(p)
}
fn s(p: &std::path::Path) -> String {
    p.display().to_string()
}

#[test]
fn measures_a_file_as_itself() {
    let d = dir("file");
    let file = d.0.join("a.txt");
    fs::write(&file, "12345").unwrap();
    assert_eq!(tally_path(&s(&file)).unwrap(), Tally { bytes: 5, files: 1, is_directory: false });
}

#[test]
fn adds_up_every_file_under_a_folder_at_any_depth() {
    let d = dir("deep");
    let folder = d.0.join("Vendor");
    fs::create_dir_all(folder.join("cache").join("deep")).unwrap();
    fs::write(folder.join("settings.ini"), "abc").unwrap();
    fs::write(folder.join("cache").join("blob.bin"), "12345").unwrap();
    fs::write(folder.join("cache").join("deep").join("x"), "1234567").unwrap();
    assert_eq!(tally_path(&s(&folder)).unwrap(), Tally { bytes: 15, files: 3, is_directory: true });
}

#[test]
fn counts_an_empty_folder_as_a_folder_with_nothing_in_it() {
    let d = dir("empty");
    let folder = d.0.join("Empty");
    fs::create_dir(&folder).unwrap();
    assert_eq!(tally_path(&s(&folder)).unwrap(), Tally { bytes: 0, files: 0, is_directory: true });
}

#[cfg(windows)]
#[test]
fn does_not_follow_a_link_out_of_the_folder() {
    let d = dir("link");
    let outside = d.0.join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("big.bin"), "1234567890").unwrap();
    let folder = d.0.join("Vendor");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("own.txt"), "ab").unwrap();
    let cmd = prune_core::system::system_program("cmd.exe").unwrap();
    let link = s(&folder.join("link"));
    assert!(
        std::process::Command::new(cmd)
            .args(["/c", "mklink", "/J", &link, &s(&outside)])
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(tally_path(&s(&folder)).unwrap(), Tally { bytes: 2, files: 1, is_directory: true });
}

#[test]
fn rejects_a_path_that_is_not_there() {
    let d = dir("nope");
    assert!(tally_path(&s(&d.0.join("nope"))).is_err());
}

fn moved(path: &str, is_directory: bool, file_count: Option<u64>) -> MovedFile {
    MovedFile { original_path: path.into(), is_directory, file_count, ..MovedFile::default() }
}

#[test]
fn counts_real_files_inside_folders_folders_keys_and_single_values_apart() {
    let files =
        vec![moved(r"C:\A", true, Some(120)), moved(r"C:\b.log", false, Some(1)), moved(r"C:\c.log", false, None)];
    let registry = vec![
        RegistryTarget::Key(r"HKCU:\Software\A".into()),
        RegistryTarget::Value { path: r"HKCU:\Software\Run".into(), value_name: "A".into() },
    ];
    assert_eq!(
        removal_counts(&files, &registry),
        Counts { folder_count: 1, file_count: 122, registry_key_count: 1, registry_value_count: 1 }
    );
}

#[test]
fn is_all_zeros_for_nothing_removed() {
    assert_eq!(removal_counts(&[], &[]), Counts::default());
}

#[test]
fn registry_targets_travel_as_3x_writes_them() {
    let key = RegistryTarget::Key(r"HKCU:\Software\A".into());
    let value = RegistryTarget::Value { path: r"HKCU:\Software\Run".into(), value_name: "A".into() };
    assert_eq!(serde_json::to_value(&key).unwrap(), serde_json::json!(r"HKCU:\Software\A"));
    assert_eq!(
        serde_json::to_value(&value).unwrap(),
        serde_json::json!({ "path": r"HKCU:\Software\Run", "valueName": "A" })
    );
    let back: Vec<RegistryTarget> =
        serde_json::from_value(serde_json::json!([r"HKCU:\X", { "path": r"HKCU:\Run", "valueName": "V" }])).unwrap();
    assert_eq!(back[0], RegistryTarget::Key(r"HKCU:\X".into()));
    assert_eq!(back[1], RegistryTarget::Value { path: r"HKCU:\Run".into(), value_name: "V".into() });
}
