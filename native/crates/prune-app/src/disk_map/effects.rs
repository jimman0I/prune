//! The Disk Map's work: reading drives and folders, the saved scans, moving to
//! Quarantine and the two exports. Each runs on a thread of its own, started only
//! when the runtime runs its task.
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use iced::Task;
use iced::futures::SinkExt;
use iced::futures::channel::mpsc::Sender;
use prune_core::clean::cancel::Cancel;
use prune_core::clean::local_drives::list_local_drives;
use prune_core::clean::path_guard::PathGuard;
use prune_core::data_dirs::disk_ui_file;
use prune_core::dialogs::save_file;
use prune_core::disk::archive::{compact, expand};
use prune_core::disk::compare::{caveats, growth};
use prune_core::disk::exclude::{Exclusions, lists};
use prune_core::disk::fast::scan_drives;
use prune_core::disk::memory::Memory;
use prune_core::disk::paths::{MoveError, drive_letter_of, quarantine, root_of_drive};
use prune_core::disk::saved::{Details, Library, Meta, Source};
use prune_core::disk::search::Filter;
use prune_core::disk::walk::{Progress, file_system, scan_folder};
use prune_core::disk::{Tree, compare::Comparison};
use prune_core::programs::icons::file_type_icon;
use prune_core::removal::quarantine::Store;
use prune_core::settings::Settings;
use prune_core::uninstall::elevate::Elevation;

use super::dialogs::{self, Compared};
use super::map::Cell;
use super::state::{Current, DriveInfo, FastAnswer, Figures, GrowthView, Moved, Msg, Step, Subject};
use crate::applications::blocking;
use crate::modal::PANICKED;
use crate::render::write_png;
use crate::theme::Palette;

/// Work that must answer: a panic in it is an answer too.
pub(crate) fn answered<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    panicked: impl FnOnce() -> T + Send + 'static,
) -> Task<T> {
    blocking(move || std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).unwrap_or_else(|_| panicked()))
}

pub fn drives() -> Task<Msg> {
    let read = || {
        let info = |d: prune_core::clean::local_drives::LocalDrive| {
            let letter = drive_letter_of(&d.disk.drive)?;
            Some(DriveInfo {
                letter,
                label: d.disk.label,
                total: d.disk.total_bytes,
                free: d.disk.free_bytes,
                removable: d.removable,
                system: d.system,
                ntfs: file_system(&root_of_drive(letter)).is_some_and(|f| f.eq_ignore_ascii_case("ntfs")),
            })
        };
        list_local_drives().into_iter().filter_map(info).collect()
    };
    answered(read, Vec::new).map(|drives| Msg::Drives(Arc::new(drives)))
}

pub fn memory() -> Task<Msg> {
    answered(|| Memory::load(&disk_ui_file()), Memory::default).map(|m| Msg::Remembered(Arc::new(m)))
}

/// Opens a saved scan.
pub fn open_scan(library: &Library, id: &str) -> Option<(Meta, Tree)> {
    let (meta, archive) = library.load(id)?;
    let tree = expand(&archive, meta.truncated);
    Some((meta, tree))
}

pub fn last(letter: char) -> Task<Msg> {
    let read = move || {
        let library = Library::system();
        let (metas, _) = library.list_auto(Some(letter));
        open_scan(&library, &metas.first()?.id)
    };
    answered(read, || None).map(move |found| Msg::Last(letter, found.map(Arc::new)))
}

pub fn what_grew(older: Meta, newer: Meta, comparison: &Comparison) -> GrowthView {
    GrowthView { delta: comparison.delta(), rows: growth(comparison), caveats: caveats(&older, &newer), older, newer }
}

pub fn grown(letter: char) -> Task<Msg> {
    let read = move || {
        let library = Library::system();
        let (metas, _) = library.list_auto(Some(letter));
        let [newer, older, ..] = metas.as_slice() else { return None };
        let (older, newer, comparison) = library.compare(&older.id, &newer.id)?;
        Some(what_grew(older, newer, &comparison))
    };
    answered(read, || None).map(move |g| Msg::Grown(letter, g.map(Arc::new)))
}

pub fn walk(number: u64, path: String, cancel: Cancel, settings: &Settings) -> Task<Msg> {
    let exclusions = Exclusions::from_settings(settings);
    Task::run(
        iced::stream::channel(64, move |out: Sender<Msg>| async move {
            std::thread::spawn(move || {
                // A window that has closed reads nothing more.
                let send = |mut out: Sender<Msg>, msg| {
                    let _ = iced::futures::executor::block_on(out.send(msg));
                };
                let progress_out = out.clone();
                let mut progress = move |p: Progress| {
                    let step = Step { files: p.files, bytes: p.bytes, picture: p.picture.map(Arc::new) };
                    send(progress_out.clone(), Msg::Walking(number, step));
                };
                let scan = || scan_folder(&path, &exclusions, &cancel, &mut progress);
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(scan))
                    .unwrap_or_else(|_| Err(PANICKED.into()))
                    .map(|w| Step { files: w.files, bytes: w.bytes, picture: Some(Arc::new(w.tree)) });
                send(out, Msg::Walked(number, result));
            });
        }),
        |m| m,
    )
}

pub fn fast(number: u64, letters: Vec<char>, settings: &Settings) -> Task<Msg> {
    let (folders, extensions) = lists(settings);
    let scan = move || match scan_drives(&letters, &folders, &extensions) {
        Ok(drives) => FastAnswer::Drives(
            drives.into_iter().map(|d| (d.letter, d.result.map(|(tree, stats)| (Arc::new(tree), stats)))).collect(),
        ),
        Err(Elevation::Cancelled) => FastAnswer::Declined,
        Err(Elevation::Failed(why)) => FastAnswer::Failed(why),
    };
    answered(scan, || FastAnswer::Failed(PANICKED.into())).map(move |a| Msg::FastDone(number, Arc::new(a)))
}

pub fn count(number: u64, tree: Arc<Tree>, root: String, path: String, search: String) -> Task<Msg> {
    let count = move || Figures::of(&tree, &root, &path, &Filter::new(&search).unwrap_or_default());
    answered(count, Figures::default).map(move |f| Msg::Figures(number, Arc::new(f)))
}

pub fn icons(extensions: Vec<String>) -> Task<Msg> {
    let read = move || -> HashMap<_, _> {
        extensions.into_iter().filter_map(|e| file_type_icon(&e).map(|icon| (e, icon))).collect()
    };
    answered(read, HashMap::new).map(|icons| Msg::Icons(Arc::new(icons)))
}

pub fn save_auto(letter: char, tree: Arc<Tree>, source: Source, capacity: Option<u64>, label: String) -> Task<Msg> {
    let save = move || {
        let archive = compact(&tree, &format!("{letter}:"));
        let details = Details { label, source, truncated: false };
        // Nobody asked for it, so nothing is said when it does not work.
        Library::system().save_auto(letter, capacity, archive, &details).is_ok()
    };
    answered(save, || false).map(move |saved| Msg::AutoSaved(letter, saved))
}

pub fn move_it(subject: Box<Subject>) -> Task<Msg> {
    let path = subject.path.clone();
    let work = move || quarantine(&Store::system(), &PathGuard::from_env(), &path).map(|m| m.batch_dir);
    answered(work, || Err(MoveError::Failed(PANICKED.into()))).map(move |r| Msg::Moved(subject.clone(), r))
}

/// One after another: one that fails does not stop the rest.
pub fn move_many(subjects: Vec<Subject>) -> Task<Msg> {
    let lost = || MoveError::Failed(PANICKED.into());
    let unmoved: Vec<Moved> = subjects.iter().map(|s| (s.clone(), Err(lost()))).collect();
    let work = move || {
        let (store, guard) = (Store::system(), PathGuard::from_env());
        let one = |s: Subject| {
            let result = quarantine(&store, &guard, &s.path).map(|m| m.batch_dir);
            (s, result)
        };
        subjects.into_iter().map(one).collect::<Vec<Moved>>()
    };
    answered(work, move || unmoved).map(|moved| Msg::MovedMany(Arc::new(moved)))
}

/// Asks where, then writes there. The answer is the file's name.
fn export(
    name: String,
    kind: &'static str,
    write: impl FnOnce(&Path) -> std::io::Result<()> + Send + 'static,
) -> Task<Msg> {
    let work = move || {
        let (word, pattern) = (kind.to_uppercase(), format!("*.{kind}"));
        let Some(path) = save_file(&name, &[(&word, &pattern)])? else { return Ok(None) };
        let path = Path::new(&path);
        write(path).map_err(|e| e.to_string())?;
        Ok(path.file_name().map(|n| n.to_string_lossy().into_owned()))
    };
    answered(work, || Err(PANICKED.into())).map(Msg::Exported)
}

pub fn export_csv(name: String, text: String) -> Task<Msg> {
    export(name, "csv", move |path| std::fs::write(path, text))
}

/// The map as it is on the page, at twice its size.
pub fn export_png(name: String, cells: Vec<Cell>, width: f32, palette: &'static Palette, dark: bool) -> Task<Msg> {
    export(name, "png", move |path| write_png(path, &super::map::picture(cells, width, palette, dark)))
}

/* -------------------------------------------------- the saved scans dialog */

fn told(work: impl FnOnce() -> dialogs::Msg + Send + 'static, panicked: dialogs::Msg) -> Task<dialogs::Msg> {
    answered(work, || panicked)
}

pub fn list_saved(number: u64) -> Task<dialogs::Msg> {
    let list = move || dialogs::Msg::Listed(number, Library::system().list());
    told(list, dialogs::Msg::Listed(number, Vec::new()))
}

pub fn keep(number: u64, current: Current, name: String) -> Task<dialogs::Msg> {
    let save = move || {
        let archive = compact(&current.tree, &format!("{}:", current.letter));
        let details = Details { label: name, source: current.source, truncated: current.tree.truncated };
        dialogs::Msg::Kept(number, Library::system().save(archive, &details).map(|m| m.label))
    };
    told(save, dialogs::Msg::Kept(number, Err(PANICKED.into())))
}

/// Deletes one and lists what is left.
pub fn delete_saved(number: u64, id: String) -> Task<dialogs::Msg> {
    let delete = move || {
        let library = Library::system();
        library.delete(&id);
        dialogs::Msg::Listed(number, library.list())
    };
    told(delete, dialogs::Msg::Listed(number, Vec::new()))
}

pub fn compare_saved(number: u64, [a, b]: [String; 2]) -> Task<dialogs::Msg> {
    let compare = move || {
        let found = Library::system().compare(&a, &b);
        let compared = found.map(|(older, newer, comparison)| Arc::new(Compared { older, newer, comparison }));
        dialogs::Msg::Compared(number, compared)
    };
    told(compare, dialogs::Msg::Compared(number, None))
}

pub fn open_saved(number: u64, id: String) -> Task<dialogs::Msg> {
    let open = move || dialogs::Msg::Opened(number, open_scan(&Library::system(), &id).map(Arc::new));
    told(open, dialogs::Msg::Opened(number, None))
}
