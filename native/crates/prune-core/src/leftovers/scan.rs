//! The leftover scan, assembled (`leftoverScan.scanForLeftovers`).
//!
//! Safe reports only what the program itself named. Moderate adds the name
//! search; Advanced the deep walk, the wide registry sweep, crash artifacts
//! and services. An install trace joins every mode. Everything found is then
//! tiered (certain when the program's own folder or key vouches for it,
//! likely when the product's name does, possible otherwise) and passes the
//! protections: nothing of Windows, of a Microsoft component, or of another
//! installed program is returned, and each group says how many it held back.
//!
//! The four groups run on four threads, as 3.x's `Promise.all` ran them; a
//! group that could not run is `ok: false` without failing the others.
use std::collections::HashSet;

use super::anchors::{anchor_directories, own_folder_names, virtual_store_mirrors};
use super::exclusions::without_excluded;
use super::files::{
    scan_anchor_files, scan_files, scan_files_advanced, search_roots, with_anchor_files, with_folders_named,
};
use super::model::*;
use super::modes::{FileRoot, advanced_file_roots};
use super::pattern::{Matchers, Pattern, classify_label};
use super::registry::{
    RegistryRoots, RegistryScanOptions, canonical_key_path, scan_registry_anchor, scan_registry_leftovers,
    system_known_folders,
};
use super::services::{ServiceRecord, list_services, scan_services};
use super::tasks::{TaskRecord, list_tasks, scan_scheduled_tasks};
use super::traces::TraceFindings;
use super::walk::WalkLimits;
use crate::programs::model::Program;
use crate::programs::protection::{
    Env, Footprint, build_footprints, canonical, footprint_refusal, os_component_refusal, other_programs,
    permanent_deletion_refusal,
};
use crate::programs::unregistered::product_tokens;
use crate::uninstall::options::UninstallOptions;

/// One program's scan.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScanRequest {
    /// The derived search term (`deriveSearchTerm`), not the raw DisplayName.
    pub name: String,
    pub publisher: String,
    pub mode: ScanMode,
    pub anchors: Anchors,
    /// The program's own row id, so it is not "another program".
    pub self_id: Option<String>,
    pub trace: Option<TraceFindings>,
}

/// Where a list comes from: the machine, a given list, or a check that
/// could not run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Feed<T> {
    Live,
    Fixed(Vec<T>),
    Failed,
}

/// Everything the scan reads from the machine, so a test can hand it a
/// fake one.
#[derive(Debug, Clone)]
pub struct ScanSources {
    pub env: Env,
    pub search_roots: Vec<String>,
    pub file_roots: Vec<FileRoot>,
    pub walk: WalkLimits,
    pub registry: RegistryRoots,
    pub known_folders: Vec<(String, String)>,
    pub tasks: Feed<TaskRecord>,
    pub services: Feed<ServiceRecord>,
}

impl ScanSources {
    /// This machine.
    pub fn system() -> Self {
        let env = Env::from_env();
        ScanSources {
            search_roots: search_roots(&env),
            file_roots: advanced_file_roots(&env),
            walk: WalkLimits::default(),
            registry: RegistryRoots::system(),
            known_folders: system_known_folders(),
            tasks: Feed::Live,
            services: Feed::Live,
            env,
        }
    }

    /// Nothing at all: no roots, no keys, no tasks, no services.
    pub fn quiet(env: Env) -> Self {
        ScanSources {
            env,
            search_roots: Vec::new(),
            file_roots: Vec::new(),
            walk: WalkLimits::default(),
            registry: RegistryRoots::default(),
            known_folders: Vec::new(),
            tasks: Feed::Fixed(Vec::new()),
            services: Feed::Fixed(Vec::new()),
        }
    }
}

/// What the finishing rules judge by.
#[derive(Debug, Clone)]
pub struct ScanContext {
    /// The program's folders still on disk, its VirtualStore copies included.
    pub anchor_dirs: Vec<String>,
    /// Every folder it named, gone or not: the registry and the task list
    /// can still point into a deleted folder.
    pub referenced_dirs: Vec<String>,
    pub matchers: Matchers,
    pub tokens: Vec<String>,
    pub registry_key: Option<String>,
    /// Paths a trace recorded on this PC vouches for.
    pub extra_files: Vec<String>,
    footprints: Vec<Footprint>,
    other_keys: HashSet<String>,
    /// The names and publishers of the other installed programs, as words.
    other_names: Vec<String>,
    env: Env,
}

impl ScanContext {
    pub fn new(req: &ScanRequest, installed: &[Program], env: &Env) -> Self {
        let referenced_dirs = anchor_directories(&req.anchors, false, env);
        let mut anchor_dirs = anchor_directories(&req.anchors, true, env);
        for mirror in virtual_store_mirrors(&referenced_dirs, env) {
            if std::path::Path::new(&mirror).exists() && !anchor_dirs.iter().any(|d| d.eq_ignore_ascii_case(&mirror)) {
                anchor_dirs.push(mirror);
            }
        }
        let tokens = if req.mode == ScanMode::Advanced {
            product_tokens(&[req.name.as_str(), req.publisher.as_str()])
        } else {
            Vec::new()
        };
        let matchers = Matchers::new(&req.name, search_publisher(&req.publisher), &tokens);
        let others = other_programs(installed, req.self_id.as_deref(), req.anchors.registry_key.as_deref());
        let extra_files = match &req.trace {
            Some(t) if !t.imported => t.files.iter().map(|f| f.path.clone()).collect(),
            _ => Vec::new(),
        };
        ScanContext {
            anchor_dirs,
            referenced_dirs,
            matchers,
            tokens,
            registry_key: req.anchors.registry_key.clone(),
            extra_files,
            footprints: build_footprints(&others, env),
            other_names: others.iter().flat_map(|p| [as_words(&p.name), as_words(&p.publisher)]).collect(),
            other_keys: others.iter().filter_map(|p| p.registry_key.as_deref()).map(canonical_key_path).collect(),
            env: env.clone(),
        }
    }
}

/// Lower case, every word with a space on each side: one text is made of
/// whole words of another exactly when this form of it is inside the other's.
fn as_words(text: &str) -> String {
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    format!(" {} ", words.join(" "))
}

impl ScanContext {
    /// Whether another installed program goes by this name too: the maker's
    /// own key or folder, which that program is still using.
    fn shared(&self, label: &str) -> bool {
        let label = as_words(label);
        !label.trim().is_empty() && self.other_names.iter().any(|n| n.contains(&label))
    }
}

/// The publisher as a term to search for. "Microsoft" alone is no such term:
/// it is in the name of thousands of Windows' own keys and files.
fn search_publisher(publisher: &str) -> &str {
    if publisher.trim().eq_ignore_ascii_case("Microsoft") { "" } else { publisher }
}

fn leaf_of(path: &str) -> &str {
    path.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or("")
}

fn is_under(path: &str, dirs: &[String]) -> bool {
    let lower = path.to_lowercase();
    let lower = lower.trim_end_matches(['\\', '/']);
    dirs.iter().any(|d| {
        let root = d.to_lowercase();
        let root = root.trim_end_matches(['\\', '/']);
        lower == root || lower.starts_with(&format!(r"{root}\"))
    })
}

/// Files: certain under the program's own folder (or vouched for by a trace
/// recorded here); a name match in the person's own data never above
/// possible; anything the protections refuse is held back and counted.
pub fn finish_files(group: Group<FileItem>, ctx: &ScanContext) -> Group<FileItem> {
    if !group.ok {
        return group;
    }
    let mut withheld = 0;
    let mut items = Vec::new();
    for item in group.items {
        let certain = is_under(&item.path, &ctx.anchor_dirs)
            || ctx.extra_files.iter().any(|p| p.eq_ignore_ascii_case(&item.path));
        let check = canonical(&item.path);
        let refused = permanent_deletion_refusal(&check, &ctx.env).is_some()
            || os_component_refusal(&check, &ctx.env).is_some()
            || footprint_refusal(&check, &ctx.footprints, certain).is_some();
        if refused {
            withheld += 1;
            continue;
        }
        let leaf = leaf_of(&item.path);
        let cut = leaf.len().wrapping_sub(4);
        let shortcut = leaf.is_char_boundary(cut)
            && (leaf[cut..].eq_ignore_ascii_case(".lnk") || leaf[cut..].eq_ignore_ascii_case(".url"));
        let label = if shortcut { &leaf[..cut] } else { leaf };
        let confidence = if certain {
            Confidence::Certain
        } else if item.user_data {
            Confidence::Possible
        } else {
            classify_label(label, &ctx.matchers)
        };
        if confidence == Confidence::Possible && !item.user_data && ctx.shared(label) {
            withheld += 1;
            continue;
        }
        items.push(FileItem { confidence: Some(confidence), user_data: false, ..item });
    }
    Group { items, protected: (withheld > 0).then_some(withheld), ..group }
}

/// Registry: certain when anchored or the program's own key; another
/// installed program's Add/Remove entry, one that shares only a single word
/// with this program, a key of Windows, and the maker's own key while another
/// of its programs is installed are held back.
pub fn finish_registry(group: Group<RegistryItem>, ctx: &ScanContext) -> Group<RegistryItem> {
    if !group.ok {
        return group;
    }
    let own = ctx.registry_key.as_deref().map(canonical_key_path);
    let mut withheld = 0;
    let mut items = Vec::new();
    for item in group.items {
        let whole_entry = item.is_uninstall_entry && item.value_name.is_none();
        let canonical = canonical_key_path(&item.path);
        if whole_entry && ctx.other_keys.contains(&canonical) {
            withheld += 1;
            continue;
        }
        let is_own = own.as_ref().is_some_and(|o| *o == canonical);
        let label =
            item.text.clone().or_else(|| item.value_name.clone()).unwrap_or_else(|| leaf_of(&item.path).to_owned());
        let confidence =
            if item.anchored || is_own { Confidence::Certain } else { classify_label(&label, &ctx.matchers) };
        let makers = item.value_name.is_none() && confidence == Confidence::Possible && ctx.shared(leaf_of(&item.path));
        if item.of_windows || makers || (whole_entry && confidence == Confidence::Possible) {
            withheld += 1;
            continue;
        }
        items.push(RegistryItem { confidence: Some(confidence), ..item });
    }
    Group { items, protected: (withheld > 0).then_some(withheld), ..group }
}

fn windows_task(path: &str) -> bool {
    let lower = path.to_lowercase();
    lower == r"\microsoft\windows" || lower.starts_with(r"\microsoft\windows\")
}

/// Tasks: Windows' own are held back; anchored is certain.
pub fn finish_tasks(group: Group<TaskItem>, ctx: &ScanContext) -> Group<TaskItem> {
    if !group.ok {
        return group;
    }
    let mut withheld = 0;
    let mut items = Vec::new();
    for item in group.items {
        if windows_task(&item.path) {
            withheld += 1;
            continue;
        }
        let confidence = if item.anchored {
            Confidence::Certain
        } else {
            classify_label(&format!("{} {}", item.name, item.path), &ctx.matchers)
        };
        items.push(TaskItem { confidence: Some(confidence), ..item });
    }
    Group { items, protected: (withheld > 0).then_some(withheld), ..group }
}

pub fn finish_services(group: Group<ServiceItem>, ctx: &ScanContext) -> Group<ServiceItem> {
    if !group.ok {
        return group;
    }
    let items = group
        .items
        .into_iter()
        .map(|item| {
            let confidence = if item.anchored {
                Confidence::Certain
            } else {
                classify_label(&format!("{} {}", item.name, item.display_name), &ctx.matchers)
            };
            ServiceItem { confidence: Some(confidence), ..item }
        })
        .collect();
    Group { items, ..group }
}

/// Adds what a trace listed without listing anything twice. A failed group
/// stays failed: a trace does not make a scan that did not run into one that
/// did.
pub fn add_trace_files(mut group: Group<FileItem>, traced: &[FileItem]) -> Group<FileItem> {
    if !group.ok {
        return group;
    }
    for entry in traced {
        if !group.items.iter().any(|i| i.path.to_lowercase() == entry.path.to_lowercase()) {
            group.items.push(FileItem {
                path: entry.path.clone(),
                size_bytes: entry.size_bytes,
                ..FileItem::default()
            });
        }
    }
    group
}

/// `vouches` is false for an imported trace: its entries are added without
/// the mark that makes them certain.
pub fn add_trace_registry(
    mut group: Group<RegistryItem>,
    traced: &[RegistryItem],
    vouches: bool,
) -> Group<RegistryItem> {
    if !group.ok {
        return group;
    }
    for entry in traced {
        let key = canonical_key_path(&entry.path);
        let same = |i: &RegistryItem| {
            canonical_key_path(&i.path) == key
                && i.value_name.as_deref().unwrap_or("") == entry.value_name.as_deref().unwrap_or("")
        };
        if !group.items.iter().any(same) {
            group.items.push(RegistryItem { anchored: vouches, ..entry.clone() });
        } else if vouches {
            for i in group.items.iter_mut().filter(|i| same(i)) {
                i.anchored = true;
            }
        }
    }
    group
}

pub fn add_trace_tasks(mut group: Group<TaskItem>, traced: &[TaskItem], vouches: bool) -> Group<TaskItem> {
    if !group.ok {
        return group;
    }
    let same = |a: &TaskItem, b: &TaskItem| {
        a.name.to_lowercase() == b.name.to_lowercase() && a.path.to_lowercase() == b.path.to_lowercase()
    };
    if vouches {
        for i in group.items.iter_mut() {
            if traced.iter().any(|t| same(t, i)) {
                i.anchored = true;
            }
        }
    }
    for entry in traced {
        if !group.items.iter().any(|i| same(i, entry)) {
            group.items.push(TaskItem { anchored: vouches, ..entry.clone() });
        }
    }
    group
}

pub fn add_trace_services(mut group: Group<ServiceItem>, traced: &[ServiceItem], vouches: bool) -> Group<ServiceItem> {
    if !group.ok {
        return group;
    }
    if vouches {
        for i in group.items.iter_mut() {
            if traced.iter().any(|t| t.name.to_lowercase() == i.name.to_lowercase()) {
                i.anchored = true;
            }
        }
    }
    for entry in traced {
        if !group.items.iter().any(|i| i.name.to_lowercase() == entry.name.to_lowercase()) {
            group.items.push(ServiceItem { anchored: vouches, ..entry.clone() });
        }
    }
    group
}

fn feed<T: Clone>(feed: &Feed<T>, live: fn() -> Option<Vec<T>>) -> Option<Vec<T>> {
    match feed {
        Feed::Live => live(),
        Feed::Fixed(v) => Some(v.clone()),
        Feed::Failed => None,
    }
}

/// The scan, on the given sources.
pub fn scan_for_leftovers(req: &ScanRequest, installed: &[Program], src: &ScanSources) -> ScanResult {
    let env = &src.env;
    let ctx = ScanContext::new(req, installed, env);
    let trace = req.trace.clone().unwrap_or_default();
    let vouches = req.trace.as_ref().is_some_and(|t| !t.imported);
    let (name, publisher) = (req.name.as_str(), search_publisher(&req.publisher));

    let (files, registry, tasks, services) = if req.mode == ScanMode::Safe {
        (
            scan_anchor_files(&ctx.anchor_dirs),
            scan_registry_anchor(req.anchors.registry_key.as_deref()),
            Group::empty(),
            None,
        )
    } else {
        let advanced = req.mode == ScanMode::Advanced;
        std::thread::scope(|s| {
            let files = s.spawn(|| {
                let found = if advanced {
                    scan_files_advanced(name, publisher, &ctx.tokens, &src.file_roots, &src.walk, env)
                } else {
                    scan_files(name, publisher, &src.search_roots)
                };
                with_folders_named(found, &own_folder_names(name, &ctx.referenced_dirs), &src.search_roots)
            });
            let registry = s.spawn(|| {
                let opts = RegistryScanOptions {
                    advanced,
                    extra: Pattern::tokens(&ctx.tokens),
                    anchor_dirs: ctx.referenced_dirs.clone(),
                    roots: src.registry.clone(),
                    known_folders: src.known_folders.clone(),
                };
                scan_registry_leftovers(name, publisher, &opts)
            });
            let tasks = s.spawn(|| match feed(&src.tasks, list_tasks) {
                Some(all) => scan_scheduled_tasks(name, &ctx.referenced_dirs, &all),
                None => Group::failed(),
            });
            let services = s.spawn(|| {
                advanced.then(|| match feed(&src.services, list_services) {
                    Some(all) => scan_services(
                        name,
                        publisher,
                        &ctx.tokens,
                        &ctx.referenced_dirs,
                        &all,
                        env.system_root.as_deref().unwrap_or_default(),
                    ),
                    None => Group::failed(),
                })
            });
            // A check that panicked is a check that could not run.
            (
                with_anchor_files(files.join().unwrap_or_else(|_| Group::failed()), &ctx.anchor_dirs),
                registry.join().unwrap_or_else(|_| Group::failed()),
                tasks.join().unwrap_or_else(|_| Group::failed()),
                services.join().unwrap_or_else(|_| Some(Group::failed())),
            )
        })
    };

    let services = if services.is_some() || !trace.services.is_empty() {
        Some(finish_services(add_trace_services(services.unwrap_or_else(Group::empty), &trace.services, vouches), &ctx))
    } else {
        None
    };
    ScanResult {
        files: finish_files(add_trace_files(files, &trace.files), &ctx),
        registry_keys: finish_registry(add_trace_registry(registry, &trace.registry, vouches), &ctx),
        scheduled_tasks: finish_tasks(add_trace_tasks(tasks, &trace.tasks, vouches), &ctx),
        mode: req.mode,
        services,
    }
}

/// Leaves out a file or folder that lies in another one listed: removing the
/// outer one takes it too, so it was counted twice and then "couldn't be
/// removed". It stays when the scan is less sure of the outer one, which is
/// then not ticked. Asked last: what the guards or the person's exclusions held
/// back covers nothing.
pub fn without_nested(mut result: ScanResult) -> ScanResult {
    let sure = |i: &FileItem| match i.confidence {
        Some(Confidence::Certain) => 2,
        Some(Confidence::Likely) => 1,
        _ => 0,
    };
    let bare = |i: &FileItem| i.path.to_lowercase().replace('/', r"\").trim_end_matches('\\').to_owned();
    let listed: Vec<_> = result.files.items.iter().map(|i| (format!(r"{}\", bare(i)), sure(i))).collect();
    result.files.items.retain(|i| {
        let path = bare(i);
        !listed.iter().any(|(outer, how)| path.starts_with(outer.as_str()) && *how >= sure(i))
    });
    result
}

/// The scan the uninstall dialog asks for: this machine, the installed list
/// read fresh (a failed read is an empty list, never a failed scan), and the
/// person's exclusions applied (3.x's `/leftovers/scan` route).
pub fn run(req: &ScanRequest, opts: &UninstallOptions) -> ScanResult {
    let installed = crate::programs::registry::list_installed_programs();
    let result = scan_for_leftovers(req, &installed, &ScanSources::system());
    without_nested(without_excluded(result, &opts.exclude_folders, &opts.exclude_registry_keys))
}
