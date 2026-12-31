//! Cloud folders: where they are, and what may be sorted in one the person
//! picked. Only temporary folders; no account and no service is touched.
use std::fs;
use std::path::PathBuf;

use prune_core::clean::cancel::Cancel;
use prune_core::cloud::{self, Place, Service};
use prune_core::disk::exclude::Exclusions;
use prune_core::organizer::{self, Move, Places, Refusal};
use prune_core::organizer_check::{self as check, Which};

struct Temp(PathBuf);

impl Temp {
    fn new(what: &str) -> Temp {
        let at = std::env::temp_dir().join(format!("prune-cloud-{what}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&at);
        fs::create_dir_all(&at).unwrap();
        Temp(at)
    }

    fn file(&self, path: &str) {
        let at = self.0.join(path);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, "x").unwrap();
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn places(cloud: Vec<PathBuf>) -> Places {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from).into_iter().collect();
    Places { exactly: home, cloud, ..Places::default() }
}

#[test]
fn dropbox_says_where_its_folders_are() {
    let info = r#"{"personal": {"path": "D:\\Files\\Mine", "host": 1}, "business": {"path": "D:\\Work"}}"#;
    assert_eq!(cloud::dropbox_paths(info), [PathBuf::from(r"D:\Files\Mine"), PathBuf::from(r"D:\Work")]);
    assert_eq!(cloud::dropbox_paths("not json"), Vec::<PathBuf>::new());
}

#[test]
fn a_folder_is_known_by_what_the_service_says_and_by_its_name() {
    let t = Temp::new("known");
    let renamed = Place { service: Service::Dropbox, path: t.0.join("Mine") };
    fs::create_dir_all(t.0.join("Mine/photos")).unwrap();
    let of = |p: PathBuf| cloud::service_of(&p, std::slice::from_ref(&renamed));
    assert_eq!(of(t.0.join("Mine/photos")), Some(Service::Dropbox));
    assert_eq!(of(t.0.join("Dropbox (Sample Co)")), Some(Service::Dropbox));
    assert_eq!(of(t.0.join("OneDrive - Sample/x")), Some(Service::OneDrive));
    assert_eq!(of(t.0.join("My Drive")), Some(Service::GoogleDrive));
    assert_eq!(of(t.0.join("iCloudDrive")), Some(Service::ICloud));
    assert_eq!(of(t.0.join("Minecraft")), None);
    fs::create_dir_all(t.0.join("Dropbox (Sample Co)")).unwrap();
    let plain = places(Vec::new());
    assert_eq!(organizer::refusal(&t.0.join("Dropbox (Sample Co)"), &plain), Some(Refusal::Cloud));
}

#[test]
fn a_picked_folder_may_be_in_the_cloud_and_still_not_be_a_project_or_the_services_own() {
    let t = Temp::new("picked");
    for folder in ["Mine/photos", "Mine/.dropbox.cache/x", "Mine/code/.git"] {
        fs::create_dir_all(t.0.join(folder)).unwrap();
    }
    let places = places(vec![t.0.join("Mine")]);
    let why = |p: &str| organizer::refusal_picked(&t.0.join(p), &places);
    assert_eq!(organizer::refusal(&t.0.join("Mine/photos"), &places), Some(Refusal::Cloud));
    assert_eq!(why("Mine/photos"), None);
    assert_eq!(why("Mine"), None);
    assert_eq!(why("Mine/.dropbox.cache/x"), Some(Refusal::System));
    assert_eq!(why("Mine/code"), Some(Refusal::Project));
}

fn go(name: &str, folder: &str) -> Move {
    Move { name: name.into(), folder: folder.into() }
}

fn look(t: &Temp, folder: &str, open: &[Service]) -> (check::Report, Option<Service>) {
    let places = places(vec![t.0.join("Mine")]);
    let known = [Place { service: Service::Dropbox, path: t.0.join("Mine") }];
    let skip = Exclusions::default();
    check::look_picked(&t.0.join(folder), &places, &known, open, &skip, 0, 100, &Cancel::new())
}

#[test]
fn only_a_service_that_has_passed_is_looked_into() {
    let t = Temp::new("passed");
    t.file("Mine/a.pdf");
    t.file("Mine/b.jpg");
    t.file("Plain/c.pdf");
    let (report, service) = look(&t, "Mine", &[Service::Dropbox]);
    assert_eq!(service, Some(Service::Dropbox));
    let one = &report.folders[0];
    assert_eq!((one.which, one.refused, one.loose.len()), (Which::Picked, None, 2));
    // Both are on this PC, so both can be compared.
    assert_eq!((report.compare.len(), report.cloud_only), (2, 0));

    let (report, _) = look(&t, "Mine", &[Service::OneDrive]);
    assert_eq!(report.folders[0].refused, Some(Refusal::Untried));
    assert!(report.folders[0].loose.is_empty());
    let (report, service) = look(&t, "Plain", &[Service::Dropbox]);
    assert_eq!((report.folders[0].refused, service), (Some(Refusal::NotCloud), None));
}

#[test]
fn moves_in_a_cloud_folder_go_back_and_what_moved_since_is_named() {
    let t = Temp::new("undo");
    let journal = t.0.join("journal.json");
    let root = t.0.join("Mine");
    t.file("Mine/a.pdf");
    t.file("Mine/b.pdf");
    let done = organizer::apply(&root, &[go("a.pdf", "Documents"), go("b.pdf", "Documents")], &journal).unwrap();
    assert_eq!(done.moved, 2);
    // Another device renamed one of them.
    fs::rename(root.join("Documents/b.pdf"), root.join("Documents/renamed.pdf")).unwrap();
    let back = organizer::undo_last(&journal).unwrap();
    assert_eq!((back.moved, back.failed), (1, vec!["b.pdf".to_string()]));
    assert!(root.join("a.pdf").is_file());
}

/// A service is open to sorting only once it has passed the check with a real
/// account: a move downloads nothing, Undo puts all of it back and nothing
/// appears twice. Dropbox did on 2026-12-31, with online-only files.
#[test]
fn only_dropbox_has_passed() {
    assert_eq!(cloud::PASSED, [Service::Dropbox]);
    assert_eq!(cloud::trial("onedrive, Dropbox,nonsense"), [Service::OneDrive, Service::Dropbox]);
}
