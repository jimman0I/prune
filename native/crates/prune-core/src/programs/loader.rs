//! The list is made of many answers that arrive at different times
//! (`frontend/src/hooks/usePrograms.js`). The registry read takes a few
//! milliseconds, sizes and icons tens or hundreds, signatures seconds, and the
//! list must not wait on any of it: 3.x asks eight endpoints separately and
//! merges at render, and so does this.
//!
//! The pieces are kept apart and merged by [`Table::lists`], which is derived
//! from whatever has arrived. That is not a stylistic choice: folded into one
//! piece of state, a fast answer merged into a list that had not arrived yet
//! and the list that arrived after wiped it out. Derived, the order they land
//! in cannot matter.

use std::collections::HashMap;

use super::accounts::{Profile, TraceSummary};
use super::icons::{IconImage, RowIcon};
use super::model::{Program, Signature};
use super::view::Lists;

/// One answer, as it lands.
#[derive(Debug)]
pub enum Stage {
    /// The registry programs. Always first; everything else waits on nothing.
    List(Vec<Program>),
    Sizes(HashMap<String, u64>),
    Versions(HashMap<String, String>),
    InstallDates(HashMap<String, String>),
    Store(Vec<Program>),
    /// Windows' NonRemovable flag per package full name (the one PowerShell call).
    NonRemovable(HashMap<String, bool>),
    Chocolatey {
        rows: Vec<Program>,
        managed: HashMap<String, String>,
    },
    Extensions(Vec<Program>),
    Unregistered(Vec<Program>),
    WindowsItems(Vec<Program>),
    Profiles(Vec<Profile>),
    Signatures(HashMap<String, Signature>),
    ProgramIcons(HashMap<String, IconImage>),
    PackageIcons(HashMap<String, RowIcon>),
    Traces(Vec<TraceSummary>),
    /// A stage failed, and what went wrong (shown as the screen's error when
    /// it is the list, as 3.x shows the request's error message). Only the
    /// list itself can fail the screen.
    Failed(&'static str, String),
}

/* ------------------------------------------------------------- merging */

/// Fills in sizes for programs the registry gave none. A registry-reported
/// size is never overwritten: that number is what the installer declared, and
/// quietly replacing figures already read is a change nobody asked for.
pub fn merge_measured_sizes(programs: &mut [Program], sizes: &HashMap<String, u64>) {
    for p in programs.iter_mut().filter(|p| p.size_bytes.is_none()) {
        if let Some(bytes) = sizes.get(&p.id) {
            p.size_bytes = Some(*bytes);
            p.size_measured = true;
        }
    }
}

/// Same rule for versions read off the program's own binary.
pub fn merge_binary_versions(programs: &mut [Program], versions: &HashMap<String, String>) {
    for p in programs.iter_mut().filter(|p| p.version.is_empty()) {
        if let Some(v) = versions.get(&p.id).filter(|v| !v.is_empty()) {
            p.version = v.clone();
            p.version_from_binary = true;
        }
    }
}

/// Same rule for dates; the filled ones are marked approximate so the row can
/// say which are inferred (a muted date) rather than declared. An empty
/// declared date is a blank, as 3.x's `if (program.installDate)` reads it.
pub fn merge_install_dates(programs: &mut [Program], dates: &HashMap<String, String>) {
    for p in programs.iter_mut().filter(|p| p.install_date.as_deref().is_none_or(str::is_empty)) {
        if let Some(d) = dates.get(&p.id).filter(|d| !d.is_empty()) {
            p.install_date = Some(d.clone());
            p.install_date_approximate = true;
        }
    }
}

/// Marks each listed program a Chocolatey package installed with that package's id.
pub fn tag_chocolatey_managed(programs: &mut [Program], managed: &HashMap<String, String>) {
    for p in programs.iter_mut() {
        if let Some(id) = managed.get(&p.id).filter(|id| !id.is_empty()) {
            p.chocolatey_id = Some(id.clone());
        }
    }
}

/// Puts each program's signature check on it.
pub fn with_signatures(programs: &mut [Program], signatures: &HashMap<String, Signature>) {
    for p in programs.iter_mut() {
        if let Some(s) = signatures.get(&p.id) {
            p.signature = Some(s.clone());
        }
    }
}

/// Everything that has arrived so far.
#[derive(Debug, Default)]
pub struct Table {
    registry: Option<Vec<Program>>,
    sizes: HashMap<String, u64>,
    versions: HashMap<String, String>,
    dates: HashMap<String, String>,
    store: Vec<Program>,
    non_removable: HashMap<String, bool>,
    chocolatey_rows: Vec<Program>,
    managed: HashMap<String, String>,
    extensions: Vec<Program>,
    unregistered: Vec<Program>,
    windows_items: Vec<Program>,
    pub profiles: Vec<Profile>,
    signatures: HashMap<String, Signature>,
    pub program_icons: HashMap<String, IconImage>,
    pub package_icons: HashMap<String, RowIcon>,
    pub traces: Vec<TraceSummary>,
    /// Why the list could not be read.
    pub error: Option<String>,
    sized: bool,
    stored: bool,
}

impl Table {
    /// True until the registry read has answered.
    pub fn loading(&self) -> bool {
        self.registry.is_none() && self.error.is_none()
    }

    /// Every size there will be has arrived, so that what they add up to means
    /// something (3.x `sizesSettled`).
    pub fn sizes_settled(&self) -> bool {
        self.registry.is_some() && self.sized && self.stored
    }

    /// Keeps an answer. A later answer of the same kind replaces the earlier
    /// one, as a refetched query does in 3.x.
    pub fn apply(&mut self, stage: Stage) {
        match stage {
            // A list read is the answer to any earlier failure to read one.
            Stage::List(l) => {
                self.registry = Some(l);
                self.error = None;
            }
            Stage::Sizes(s) => (self.sizes, self.sized) = (s, true),
            Stage::Versions(v) => self.versions = v,
            Stage::InstallDates(d) => self.dates = d,
            Stage::Store(s) => (self.store, self.stored) = (s, true),
            Stage::NonRemovable(n) => self.non_removable = n,
            Stage::Chocolatey { rows, managed } => {
                self.chocolatey_rows = rows;
                self.managed = managed;
            }
            Stage::Extensions(e) => self.extensions = e,
            Stage::Unregistered(u) => self.unregistered = u,
            Stage::WindowsItems(w) => self.windows_items = w,
            Stage::Profiles(p) => self.profiles = p,
            Stage::Signatures(s) => self.signatures = s,
            Stage::ProgramIcons(i) => self.program_icons = i,
            Stage::PackageIcons(i) => self.package_icons = i,
            Stage::Traces(t) => self.traces = t,
            Stage::Failed(what, message) => {
                match what {
                    "list" => self.error = Some(message),
                    // One that failed has no more to say.
                    "sizes" => self.sized = true,
                    "store" => self.stored = true,
                    _ => {}
                }
            }
        }
    }

    /// The five lists, derived from what has arrived. Only the list itself
    /// is fatal: a failed icon, size or version leaves its rows with the honest
    /// blank they had before. Registry rows first (sizes, versions, dates, the
    /// Chocolatey tag and signatures merged in), then Store apps (an unknown
    /// NonRemovable reads as "not removable"), then package-only Chocolatey rows.
    pub fn lists(&self) -> Lists {
        let mut programs = self.registry.clone().unwrap_or_default();
        merge_measured_sizes(&mut programs, &self.sizes);
        merge_binary_versions(&mut programs, &self.versions);
        merge_install_dates(&mut programs, &self.dates);
        tag_chocolatey_managed(&mut programs, &self.managed);
        with_signatures(&mut programs, &self.signatures);
        programs.extend(self.store.iter().cloned().map(|mut s| {
            // 3.x: `nonRemovable: raw.nonRemovable !== false`.
            s.non_removable =
                Some(s.package_full_name.as_ref().and_then(|n| self.non_removable.get(n)).copied().unwrap_or(true));
            s
        }));
        programs.extend(self.chocolatey_rows.iter().cloned());
        Lists {
            programs,
            extensions: self.extensions.clone(),
            unregistered: self.unregistered.clone(),
            windows_items: self.windows_items.clone(),
            other_users: Vec::new(),
        }
    }

    /// The icon for a row: a program's own icon, else a package or extension
    /// icon. Two sources, one lookup (3.x: `{ ...packageIcons, ...programIcons }`).
    pub fn icon_for(&self, id: &str) -> Option<IconRef<'_>> {
        self.program_icons.get(id).map(IconRef::Raster).or_else(|| match self.package_icons.get(id)? {
            RowIcon::Raster(i) => Some(IconRef::Raster(i)),
            RowIcon::Svg(b) => Some(IconRef::Svg(b)),
        })
    }
}

/// A row's icon, borrowed from the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconRef<'a> {
    Raster(&'a IconImage),
    Svg(&'a [u8]),
}

/* ------------------------------------------------------------- loading */

/// Runs one lookup. A lookup that panics is reported as failed instead of
/// taking the others down with it: only the list may fail the screen, and a
/// broken icon or size lookup leaves its rows with the blank they had.
fn guarded(name: &'static str, send: &(dyn Fn(Stage) + Sync), lookup: impl FnOnce()) {
    if let Err(payload) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(lookup)) {
        send(Stage::Failed(name, panic_message(payload.as_ref())));
    }
}

/// What a lookup that panicked said: the panic's own text when it has one
/// (`panic!("...")` and most library panics carry a `&str` or a `String`).
pub fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "The lookup stopped unexpectedly.".to_owned())
}

/// What the screen says when the list's own read ended without an answer.
pub const LIST_NEVER_ARRIVED: &str = "The program list was not read: the reading thread stopped.";

/// Keeps the process's multithreaded apartment alive while held
/// (`CoIncrementMTAUsage`), whatever apartments the threads around it start
/// and end. Icon extraction and signature checks run on threads with no COM
/// of their own, so any COM DLL they load lives in that apartment; when the
/// last thread in it calls CoUninitialize (a WIC decode, a WMI query), Windows
/// unloads those DLLs, and a thread still running their code crashes (871cb08).
/// Held for the whole load, that cannot happen, and it no longer depends on the
/// Store read's RoInitialize or the window's OleInitialize happening to keep
/// an apartment open.
#[cfg(windows)]
pub struct KeepMta(Option<windows::Win32::System::Com::CO_MTA_USAGE_COOKIE>);

#[cfg(windows)]
impl KeepMta {
    pub fn hold() -> Self {
        // SAFETY: no preconditions; the cookie is given back once, on drop.
        Self(unsafe { windows::Win32::System::Com::CoIncrementMTAUsage() }.ok())
    }
}

#[cfg(windows)]
impl Drop for KeepMta {
    fn drop(&mut self) {
        if let Some(cookie) = self.0.take() {
            // SAFETY: the cookie came from CoIncrementMTAUsage and is released once.
            let _ = unsafe { windows::Win32::System::Com::CoDecrementMTAUsage(cookie) };
        }
    }
}

/// Reads everything, sending each answer as it is ready. Blocks until the last
/// has been sent: call it from a worker thread, and only once the screen asks
/// (nothing here runs at app start). The list goes first and alone; every
/// other lookup then runs at once on its own thread, so the slowest
/// (signatures, "Not registered") never delays the sizes and icons a person is
/// waiting for. Nothing here writes except `folder-sizes.json`, the cache 3.x
/// keeps in the same shape.
pub fn load_all(
    sizes_store_path: Option<std::path::PathBuf>,
    traces_root: std::path::PathBuf,
    send: &(dyn Fn(Stage) + Sync),
) {
    use std::sync::mpsc;

    use super::{
        accounts, chocolatey, dates, extensions, folder_sizes, icons, package_icons, registry, signatures, sizes,
        store, unregistered, versions, windows_items,
    };

    // Dropped when the last lookup has answered.
    #[cfg(windows)]
    let _mta = KeepMta::hold();

    let list = match std::panic::catch_unwind(registry::list_installed_programs) {
        Ok(list) => list,
        Err(payload) => {
            send(Stage::Failed("list", panic_message(payload.as_ref())));
            return;
        }
    };
    // An empty list is not a failure: the screen says "Couldn't find any
    // installed programs" with Retry from the empty list alone, and a
    // failure sent first would flash the error state for a frame.
    send(Stage::List(list.clone()));
    let list = &list;
    let traces_root = &traces_root;

    // The package icons need the Store apps and the extensions. A lookup that
    // failed drops its sender, which reads as "none".
    let (store_tx, store_rx) = mpsc::channel::<Vec<Program>>();
    let (extensions_tx, extensions_rx) = mpsc::channel::<Vec<Program>>();

    std::thread::scope(|scope| {
        scope.spawn(move || {
            guarded("sizes", send, || {
                let mut kept = folder_sizes::FolderSizeStore::load(sizes_store_path);
                let outcome = sizes::resolve_sizes(list, &mut kept);
                send(Stage::Sizes(outcome.sizes));
                // Shown from a day-old figure: measured again now that the answer is out.
                sizes::refresh_stale(&outcome.stale, &mut kept);
            })
        });
        scope.spawn(move || {
            guarded("store", send, || {
                let rows = store::list_store_apps();
                let _ = store_tx.send(rows.clone());
                send(Stage::Store(rows));
            })
        });
        scope.spawn(move || guarded("nonRemovable", send, || send(Stage::NonRemovable(store::read_non_removable()))));
        scope.spawn(move || {
            guarded("extensions", send, || {
                let rows = extensions::list_browser_extensions();
                let _ = extensions_tx.send(rows.clone());
                send(Stage::Extensions(rows));
            })
        });
        scope.spawn(move || {
            guarded("chocolatey", send, || {
                let packages = chocolatey::read_packages(&chocolatey::chocolatey_root());
                let managed =
                    if packages.is_empty() { HashMap::new() } else { chocolatey::managed_programs(&packages, list) };
                send(Stage::Chocolatey { rows: chocolatey::chocolatey_rows(&packages), managed });
            })
        });
        scope.spawn(move || guarded("versions", send, || send(Stage::Versions(versions::resolve_versions(list)))));
        scope.spawn(move || {
            guarded("installDates", send, || send(Stage::InstallDates(dates::resolve_install_dates(list))))
        });
        scope.spawn(move || {
            guarded("programIcons", send, || send(Stage::ProgramIcons(icons::resolve_program_icons(list))))
        });
        scope.spawn(move || {
            guarded("signatures", send, || {
                send(Stage::Signatures(signatures::resolve_signatures(list, &mut HashMap::new())))
            })
        });
        scope.spawn(move || {
            guarded("unregistered", send, || send(Stage::Unregistered(unregistered::list_unregistered_programs(list))))
        });
        scope.spawn(move || {
            guarded("windowsItems", send, || {
                let mut items = windows_items::list_windows_features();
                items.extend(windows_items::list_windows_updates());
                send(Stage::WindowsItems(items));
            })
        });
        scope.spawn(move || guarded("profiles", send, || send(Stage::Profiles(accounts::list_other_profiles()))));
        scope.spawn(move || guarded("traces", send, || send(Stage::Traces(accounts::list_traces(traces_root)))));
        scope.spawn(move || {
            guarded("packageIcons", send, || {
                let mut rows = store_rx.recv().unwrap_or_default();
                rows.extend(extensions_rx.recv().unwrap_or_default());
                send(Stage::PackageIcons(package_icons::resolve_package_icons(&rows)));
            })
        });
    });
}

/// What the Dashboard needs before Applications has ever been opened: the list,
/// the sizes and the Store apps (3.x's `loadDecorations: false`).
pub fn load_basics(sizes_store_path: Option<std::path::PathBuf>, send: &(dyn Fn(Stage) + Sync)) {
    use super::{folder_sizes, registry, sizes, store};

    #[cfg(windows)]
    let _mta = KeepMta::hold();

    let list = match std::panic::catch_unwind(registry::list_installed_programs) {
        Ok(list) => list,
        Err(payload) => {
            send(Stage::Failed("list", panic_message(payload.as_ref())));
            return;
        }
    };
    send(Stage::List(list.clone()));
    let list = &list;
    std::thread::scope(|scope| {
        scope.spawn(move || {
            guarded("sizes", send, || {
                let mut kept = folder_sizes::FolderSizeStore::load(sizes_store_path);
                let outcome = sizes::resolve_sizes(list, &mut kept);
                send(Stage::Sizes(outcome.sizes));
                sizes::refresh_stale(&outcome.stale, &mut kept);
            })
        });
        scope.spawn(move || guarded("store", send, || send(Stage::Store(store::list_store_apps()))));
    });
}

/// What coming back to the window re-reads (3.x `usePrograms.js`, the
/// `useReturnToWindow` handler): the list, the measured sizes and the Store
/// apps at once, then the Store list and both icon maps once the backend's
/// rescan has landed. Here nothing is cached behind a backend, so all of it is
/// read now, in one pass. The rest (versions, dates, signatures, Chocolatey,
/// extensions, the side lists) is not re-read, as in 3.x: a program installed
/// meanwhile shows those blanks until the next launch or a Retry. The recorded
/// installs are: an install just recorded gets its Monitored badge from here.
pub fn load_refresh(
    sizes_store_path: Option<std::path::PathBuf>,
    traces_root: std::path::PathBuf,
    send: &(dyn Fn(Stage) + Sync),
) {
    use std::sync::mpsc;

    use super::{accounts, extensions, folder_sizes, icons, package_icons, registry, sizes, store};

    #[cfg(windows)]
    let _mta = KeepMta::hold();

    let list = match std::panic::catch_unwind(registry::list_installed_programs) {
        Ok(list) => list,
        Err(payload) => {
            send(Stage::Failed("list", panic_message(payload.as_ref())));
            return;
        }
    };
    send(Stage::List(list.clone()));
    guarded("traces", send, || send(Stage::Traces(accounts::list_traces(&traces_root))));
    let list = &list;
    let (store_tx, store_rx) = mpsc::channel::<Vec<Program>>();

    std::thread::scope(|scope| {
        scope.spawn(move || {
            guarded("sizes", send, || {
                let mut kept = folder_sizes::FolderSizeStore::load(sizes_store_path);
                let outcome = sizes::resolve_sizes(list, &mut kept);
                send(Stage::Sizes(outcome.sizes));
                sizes::refresh_stale(&outcome.stale, &mut kept);
            })
        });
        scope.spawn(move || {
            guarded("store", send, || {
                let rows = store::list_store_apps();
                let _ = store_tx.send(rows.clone());
                send(Stage::Store(rows));
            })
        });
        // The Store rescan 3.x's backend runs reads the flag again too.
        scope.spawn(move || guarded("nonRemovable", send, || send(Stage::NonRemovable(store::read_non_removable()))));
        scope.spawn(move || {
            guarded("programIcons", send, || send(Stage::ProgramIcons(icons::resolve_program_icons(list))))
        });
        // 3.x's package-icon endpoint reads the Store apps and the extensions
        // itself; the extension list on screen is not re-read.
        scope.spawn(move || {
            guarded("packageIcons", send, || {
                let mut rows = store_rx.recv().unwrap_or_default();
                rows.extend(extensions::list_browser_extensions());
                send(Stage::PackageIcons(package_icons::resolve_package_icons(&rows)));
            })
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lookup_that_panics_is_reported_failed_and_the_rest_carry_on() {
        let sent = std::sync::Mutex::new(Vec::new());
        let send = |stage: Stage| sent.lock().unwrap().push(format!("{stage:?}"));
        guarded("icons", &send, || panic!("a broken lookup"));
        guarded("sizes", &send, || send(Stage::Sizes(HashMap::new())));
        assert_eq!(*sent.lock().unwrap(), ["Failed(\"icons\", \"a broken lookup\")", "Sizes({})"]);
    }
}
