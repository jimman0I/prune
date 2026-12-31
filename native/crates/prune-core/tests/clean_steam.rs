//! Steam keeps games, and their shader caches, in libraries on any drive.
use prune_core::clean::steam::{in_every_library, libraries};

const WRITTEN_FOR: &str = r"C:\Program Files (x86)\Steam";

#[test]
fn a_path_under_steamapps_is_looked_for_in_every_library() {
    let all = [r"D:\Steam".to_owned(), r"E:\SteamLibrary".to_owned()];
    let path = r"c:\program files (x86)\steam\SteamApps\shadercache".to_owned();
    assert_eq!(
        in_every_library(path, WRITTEN_FOR, &all),
        [r"D:\Steam\SteamApps\shadercache", r"E:\SteamLibrary\SteamApps\shadercache"]
    );
}

#[test]
fn any_other_path_is_left_as_it_is() {
    let all = [r"D:\Steam".to_owned()];
    for path in [r"C:\Program Files (x86)\Steam\depotcache", r"C:\Program Files (x86)\Steamy\steamapps\x"] {
        assert_eq!(in_every_library(path.to_owned(), WRITTEN_FOR, &all), [path]);
    }
}

#[test]
fn the_libraries_are_steams_folder_and_the_ones_it_lists_once_each() {
    let dir = std::env::temp_dir().join(format!("prune-steam-{}", std::process::id()));
    let root = dir.to_string_lossy().into_owned();
    std::fs::create_dir_all(dir.join("steamapps")).unwrap();
    let listed = root.replace('\\', r"\\").to_uppercase();
    let vdf = format!("\"path\"\t\t\"{listed}\"\n\"path\"\t\t\"E:\\\\SteamLibrary\"\n");
    std::fs::write(dir.join("steamapps").join("libraryfolders.vdf"), vdf).unwrap();
    assert_eq!(libraries(&root), [root.clone(), r"E:\SteamLibrary".to_owned()]);
    std::fs::remove_dir_all(&dir).unwrap();
    // No list: Steam's own folder is the one library there is.
    assert_eq!(libraries(r"Q:\nowhere"), [r"Q:\nowhere"]);
}
