//! Shortcuts whose target is gone. Every test works in its own temp folder;
//! none reads the person's Desktop or Start Menu.
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use prune_core::shortcuts::{Broken, Look, Place, find, retarget};
use prune_core::startup::shortcut::{self, Shortcut};

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("prune-lnk-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Temp(dir)
    }
    fn file(&self, name: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"x").unwrap();
        path
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// What each shortcut points at, told by its own file name.
fn look<'a>(targets: &'a [(&'a str, &'a str)]) -> Look<'a> {
    Look {
        target: Box::new(|path| {
            let name = Path::new(path).file_name()?.to_str()?;
            targets.iter().find(|(n, _)| *n == name).map(|(_, t)| (*t).to_owned())
        }),
        exists: Box::new(|target| match target {
            t if t.contains("gone") => Some(false),
            t if t.contains("locked") => None,
            _ => Some(true),
        }),
        fixed: Box::new(|letter| letter == 'C'),
    }
}

fn names(found: &[Broken]) -> Vec<&str> {
    found.iter().map(|b| b.name.as_str()).collect()
}

#[test]
fn only_a_shortcut_whose_target_is_certainly_gone_is_listed() {
    let t = Temp::new();
    for name in ["Gone.lnk", "Fine.lnk", "Store.lnk", "Locked.lnk", "Share.lnk", "Stick.lnk", "Msi.lnk", "Web.url"] {
        t.file(name);
    }
    let targets = [
        ("Gone.lnk", r"C:\Apps\gone.exe"),
        ("Fine.lnk", r"C:\Apps\here.exe"),
        ("Locked.lnk", r"C:\Apps\locked.exe"),
        ("Share.lnk", r"\\server\gone.exe"),
        // A drive that is not a fixed one may only be unplugged.
        ("Stick.lnk", r"E:\gone.exe"),
        ("Msi.lnk", r"C:\Windows\Installer\{1}\gone.ico"),
        ("Web.url", r"C:\Apps\gone.exe"),
    ];
    let found = find(&[(Place::Desktop, t.0.clone())], &look(&targets));
    assert_eq!(names(&found), ["Gone"]);
    assert_eq!(found[0].target, r"C:\Apps\gone.exe");
    assert_eq!(found[0].path, t.0.join("Gone.lnk").display().to_string());
    assert_eq!(found[0].place, Place::Desktop);
}

#[test]
fn subfolders_are_read_and_each_file_is_listed_once() {
    let t = Temp::new();
    t.file(r"Programs\Acme\Deep.lnk");
    t.file(r"Programs\Top.lnk");
    let targets = [("Deep.lnk", r"C:\gone\a.exe"), ("Top.lnk", r"C:\gone\b.exe")];
    let roots = [(Place::StartMenu, t.0.clone()), (Place::StartMenu, t.0.join("Programs"))];
    let found = find(&roots, &look(&targets));
    assert_eq!(names(&found), ["Deep", "Top"]);
}

#[test]
fn a_new_target_keeps_the_rest_of_the_shortcut() {
    let t = Temp::new();
    let link = t.0.join("Tool.lnk");
    let old = Shortcut {
        target: t.0.join("old.exe").display().to_string(),
        arguments: "--quiet".into(),
        ..Shortcut::default()
    };
    shortcut::write(&link, &old).unwrap();
    let new = t.file("new.exe").display().to_string();

    retarget(&link, &new).unwrap();

    let now = shortcut::read(&link.display().to_string()).unwrap();
    // Windows may spell a path back in full where it was written with a short
    // alias (`RUNNER~1`), so the two are compared as files, not as text.
    let file = |p: &str| fs::canonicalize(p).unwrap();
    assert_eq!((file(&now.target), now.arguments.as_str()), (file(&new), "--quiet"));
    assert_eq!(file(&now.folder), file(&t.0.display().to_string()));
}

#[test]
fn a_new_target_must_be_a_file_that_is_there() {
    let t = Temp::new();
    let link = t.0.join("Tool.lnk");
    shortcut::write(&link, &Shortcut { target: r"C:\old.exe".into(), ..Shortcut::default() }).unwrap();
    assert!(retarget(&link, &t.0.join("nothing.exe").display().to_string()).is_err());
}

#[test]
fn undo_brings_back_the_shortcut_as_it_was_before_a_new_target() {
    use prune_core::removal::quarantine::{Edit, Store};

    let t = Temp::new();
    let store = Store { root: t.0.join("kept"), stats: t.0.join("stats.json") };
    let link = t.0.join("Tool.lnk");
    shortcut::write(&link, &Shortcut { target: r"C:\old.exe".into(), ..Shortcut::default() }).unwrap();
    let before = fs::read(&link).unwrap();
    let new = t.file("new.exe").display().to_string();

    let mut change = |file: &Path| retarget(file, &new).map_err(std::io::Error::other);
    let manifest = store.quarantine_file_edit("Broken shortcuts", &link, Edit::Run(&mut change)).unwrap();
    assert_ne!(fs::read(&link).unwrap(), before);

    store.restore(Path::new(&manifest.batch_dir)).unwrap();
    assert_eq!(fs::read(&link).unwrap(), before);
}

/// Recommended takes only what is surely gone: the program's folder went too.
#[test]
fn surely_gone_means_the_folder_went_too() {
    let t = std::env::temp_dir().join(format!("prune-sure-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&t);
    std::fs::create_dir_all(&t).unwrap();
    for name in ["a.lnk", "b.lnk", "c.lnk", "d.lnk"] {
        std::fs::write(t.join(name), "").unwrap();
    }
    let targets = [
        ("a.lnk", r"C:\Apps\gone-app\tool.exe"),
        ("b.lnk", r"C:\Apps\gone.exe"),
        // An updated program leaves its old version folder's shortcut behind.
        ("c.lnk", r"C:\Apps\Chat\app-1.0.9001-gone\chat.exe"),
        ("d.lnk", r"C:\gone\app-2.0\chat.exe"),
    ];
    let found = find(&[(Place::Desktop, t.clone())], &look(&targets));
    let _ = std::fs::remove_dir_all(&t);
    let sure: Vec<(&str, bool)> = found.iter().map(|b| (b.name.as_str(), b.sure)).collect();
    assert_eq!(sure, [("a", true), ("b", false), ("c", false), ("d", true)]);
}
