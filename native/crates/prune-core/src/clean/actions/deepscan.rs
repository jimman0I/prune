//! The "Deep scan" cleaner (3.x `cleanerActions/deepscan.js`).
//!
//! Every other rule names a folder. These name a **file-name pattern** and look
//! for it everywhere under the person's profile: the backup a text editor left
//! three projects deep, the `Thumbs.db` Explorer dropped in a photo folder. That
//! is why this option is slow, and why the walk is capped and can be stopped: it
//! can touch millions of entries.
//!
//! The patterns are those of the standard deep-scan definitions, matched against
//! the file name without regard to case, with no other condition. The walk goes
//! into every folder except links and the person's own exclusions; it does not
//! skip `node_modules` or `.git`, and neither does 3.x. What Prune adds is only
//! ever a refusal: its own Quarantine and data folders, and the same excluded
//! folders and file types every other rule honours.
use std::ops::ControlFlow;
use std::time::{Duration, Instant};

use regex::bytes::{Regex, RegexBuilder};

use super::delete::execute_files;
use super::{ActionResult, Hooks};
use crate::clean::cancel::Cancel;
use crate::clean::glob::FoundFile;
use crate::clean::guards::{CleanGuards, is_excluded, normalize_path, partition};
use crate::clean::top_files::{TopFile, TopFiles};
use crate::programs::walk::list_tree;

/// Backup files: `.bak` in any case, or one to four letters and a `~`.
pub const BACKUP: &[&str] = &[r"\.[Bb][Aa][Kk]$", r"[a-zA-Z]{1,4}~$"];
/// `.DS_Store`.
pub const DS_STORE: &[&str] = &[r"^\.DS_Store$"];
/// `Thumbs.db`. The second is a spelling of an NTFS data stream that cannot show
/// up as a directory entry; it is kept because the standard definitions have it.
pub const THUMBS_DB: &[&str] = &[r"^Thumbs\.db$", r"^Thumbs\.db:encryptable$"];
/// Word's `~wrXNNNN.tmp` and PowerPoint's `pptNNNN.tmp`: not every `.tmp`.
pub const TMP: &[&str] = &[r"^~wr[a-z][0-9]{4}\.tmp$", r"^ppt[0-9]{4}\.tmp$"];
/// VIM's `.swn`, `.swo` and `.swp`.
pub const VIM_SWAP_USER: &[&str] = &[r"^.*\.sw[nop]$"];

/// What one walk may spend before it stops and says it stopped. Generous, because
/// a real profile is large (`AppData` alone is often a million entries), and
/// finite, because a walk that never ends looks hung. Hitting one is reported as
/// an incomplete measurement, never as a complete one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub max_entries: u64,
    pub max_matches: usize,
    pub max_depth: usize,
    pub max_ms: u64,
}

pub const DEFAULT_LIMITS: Limits =
    Limits { max_entries: 3_000_000, max_matches: 100_000, max_depth: 64, max_ms: 180_000 };

/// Why a walk stopped short.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Truncated {
    Entries,
    Matches,
    Depth,
    Time,
    Cancelled,
}

impl Truncated {
    /// 3.x's word for it.
    pub fn as_str(self) -> &'static str {
        match self {
            Truncated::Entries => "entries",
            Truncated::Matches => "matches",
            Truncated::Depth => "depth",
            Truncated::Time => "time",
            Truncated::Cancelled => "aborted",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Progress {
    pub dirs: u64,
    pub entries: u64,
    pub matches: u64,
}

/// What a walk tells its caller as it goes. The deep scan only reports progress;
/// the Junk files scan also says which folders to stay out of and lists matches
/// as they are found.
pub trait Watch {
    /// Asked about every folder before it is entered; `true` keeps the walk out.
    fn skip_dir(&mut self, _dir: &str) -> bool {
        false
    }
    /// A name the walk takes besides its own patterns.
    fn accepts(&mut self, _name: &str) -> bool {
        false
    }
    fn on_match(&mut self, _file: &FoundFile) {}
    fn on_progress(&mut self, _progress: Progress) {}
    /// What was found is being removed: `done` of `total` steps.
    fn on_removing(&mut self, _done: u64, _total: u64) {}
}

/// Watching nothing.
impl Watch for () {}

/// A walk, ready to run: where, for which names, and within what.
#[derive(Debug, Clone)]
pub struct DeepTarget {
    /// Already expanded (`~` is the profile).
    pub expanded_root: String,
    patterns: Vec<Regex>,
    pub limits: Limits,
    /// Folders never entered, whatever anyone asks: [`own_folders`].
    pub skip_dirs: Vec<String>,
    /// The least time between two progress reports.
    pub progress_every: Duration,
}

impl DeepTarget {
    /// Compiles the patterns once. ASCII case-insensitive, as the rules are
    /// written; matching is on the name's bytes, so any name is safe to test.
    pub fn new(expanded_root: &str, patterns: &[String]) -> Result<DeepTarget, regex::Error> {
        let patterns = patterns
            .iter()
            .map(|p| RegexBuilder::new(p).case_insensitive(true).unicode(false).build())
            .collect::<Result<_, _>>()?;
        Ok(DeepTarget {
            expanded_root: expanded_root.to_owned(),
            patterns,
            limits: DEFAULT_LIMITS,
            skip_dirs: own_folders(),
            progress_every: Duration::from_millis(250),
        })
    }
}

/// Prune's own Quarantine, and the folder its settings live in (which holds the
/// free-space wipe's filler too).
pub fn own_folders() -> Vec<String> {
    let mut folders = vec![crate::data_dirs::quarantine_root().display().to_string()];
    if let Some(dir) = crate::settings::settings_path().parent() {
        folders.push(dir.display().to_string());
    }
    folders.retain(|f| !f.is_empty());
    folders
}

#[derive(Debug, Clone, Default)]
pub struct FindResult {
    pub files: Vec<FoundFile>,
    /// `None` for a complete walk. Everything found before stopping is real.
    pub truncated: Option<Truncated>,
    pub dirs: u64,
    pub entries: u64,
    pub root_readable: bool,
}

/// Walks the root for files whose **name** matches any pattern.
pub fn find_files(
    target: &DeepTarget,
    exclude_folders: &[String],
    cancel: &Cancel,
    watch: &mut dyn Watch,
) -> FindResult {
    find_many(std::slice::from_ref(target), exclude_folders, cancel, watch).pop().unwrap_or_default()
}

/// [`find_files`] for several searches of one folder, in one walk: each gets the
/// files its own names matched. The root, the limits and the folders never
/// entered are the first target's.
pub fn find_many(
    targets: &[DeepTarget],
    exclude_folders: &[String],
    cancel: &Cancel,
    watch: &mut dyn Watch,
) -> Vec<FindResult> {
    let Some(first) = targets.first() else { return Vec::new() };
    let limits = first.limits;
    let never: Vec<String> = first.skip_dirs.iter().map(|d| normalize_path(d)).filter(|d| !d.is_empty()).collect();
    let started = Instant::now();
    let mut found = vec![FindResult { root_readable: true, ..FindResult::default() }; targets.len()];
    // What the walk has in common, whoever asked for it.
    let (mut dirs, mut entries, mut matches) = (0u64, 0u64, 0u64);
    let (mut stopped, mut readable, mut too_deep) = (None, true, false);
    let mut last_report: Option<Instant> = None;
    let root = first.expanded_root.as_str();
    list_tree(root.to_owned(), &mut |dir, depth, listing, next| {
        if cancel.is_cancelled() {
            stopped = Some(Truncated::Cancelled);
            return ControlFlow::Break(());
        }
        if started.elapsed() >= Duration::from_millis(limits.max_ms) {
            stopped = Some(Truncated::Time);
            return ControlFlow::Break(());
        }
        // A folder that will not list is skipped, not fatal: a profile always
        // holds a few.
        let Ok(listing) = listing else {
            if dir == root {
                readable = false;
            }
            return ControlFlow::Continue(());
        };
        dirs += 1;
        for entry in listing {
            if cancel.is_cancelled() {
                stopped = Some(Truncated::Cancelled);
                return ControlFlow::Break(());
            }
            entries += 1;
            if entries > limits.max_entries {
                stopped = Some(Truncated::Entries);
                return ControlFlow::Break(());
            }
            // A link is neither followed nor taken: a junction can point anywhere,
            // and following one is how a "profile scan" deletes from somewhere else.
            if entry.is_link {
                continue;
            }
            let full = format!(r"{}\{}", dir.trim_end_matches('\\'), entry.name);
            if entry.is_dir {
                if depth + 1 > limits.max_depth {
                    too_deep = true;
                    continue;
                }
                if watch.skip_dir(&full) {
                    continue;
                }
                let normal = normalize_path(&full);
                if never.iter().any(|own| normal.starts_with(own.as_str())) || is_excluded(&full, exclude_folders, &[])
                {
                    continue;
                }
                next.push((full, depth + 1));
                continue;
            }
            // Asked once a file, however many searches there are.
            let mut file = None;
            let mut accepted = None;
            for (target, one) in targets.iter().zip(&mut found) {
                if one.truncated == Some(Truncated::Matches) {
                    continue;
                }
                if !target.patterns.iter().any(|re| re.is_match(entry.name.as_bytes()))
                    && !*accepted.get_or_insert_with(|| watch.accepts(&entry.name))
                {
                    continue;
                }
                let file = file.get_or_insert_with(|| {
                    let file = FoundFile { path: full.clone(), size_bytes: entry.size, mtime_ms: entry.modified_ms };
                    watch.on_match(&file);
                    matches += 1;
                    file
                });
                one.files.push(file.clone());
                if one.files.len() >= limits.max_matches {
                    one.truncated = Some(Truncated::Matches);
                }
            }
            if found.iter().all(|one| one.truncated == Some(Truncated::Matches)) {
                return ControlFlow::Break(());
            }
        }
        if last_report.is_none_or(|at| at.elapsed() >= first.progress_every) {
            last_report = Some(Instant::now());
            watch.on_progress(Progress { dirs, entries, matches });
        }
        ControlFlow::Continue(())
    });
    watch.on_progress(Progress { dirs, entries, matches });
    for one in &mut found {
        (one.dirs, one.entries, one.root_readable) = (dirs, entries, readable);
        if one.truncated.is_none() {
            one.truncated = stopped.or(too_deep.then_some(Truncated::Depth));
        }
    }
    found
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeepScan {
    pub size_bytes: u64,
    pub file_count: u64,
    pub held_count: u64,
    pub accessible: bool,
    /// The biggest files a Clean would take, for the preview.
    pub files: Vec<TopFile>,
    /// Set when the walk hit a cap or was stopped, so the number on screen is
    /// labelled a partial measurement rather than passed off as a total.
    pub incomplete: Option<Truncated>,
    pub dirs: u64,
}

/// How much a clean would take, without touching anything. A stopped scan has no
/// figure at all.
pub fn scan(target: &DeepTarget, guards: &CleanGuards, cancel: &Cancel, watch: &mut dyn Watch) -> DeepScan {
    measure(find_files(target, &guards.exclude_folders, cancel, watch), guards)
}

/// What a finished walk comes to under these settings.
pub fn measure(found: FindResult, guards: &CleanGuards) -> DeepScan {
    if found.truncated == Some(Truncated::Cancelled) {
        return DeepScan { incomplete: found.truncated, accessible: found.root_readable, ..DeepScan::default() };
    }
    let (cleanable, held) = partition(&found.files, &guards.hold_options(None));
    let mut top = TopFiles::default();
    for file in &cleanable {
        top.add(&file.path, file.size_bytes);
    }
    DeepScan {
        size_bytes: cleanable.iter().map(|f| f.size_bytes).sum(),
        file_count: cleanable.len() as u64,
        held_count: held.len() as u64,
        accessible: found.root_readable,
        files: top.to_vec(),
        incomplete: found.truncated,
        dirs: found.dirs,
    }
}

/// Walks again (the disk may have changed since the preview) and takes what
/// matches by the same road every other file rule uses.
pub fn execute(
    target: &DeepTarget,
    rule_name: &str,
    guards: &CleanGuards,
    hooks: &Hooks,
    cancel: &Cancel,
    watch: &mut dyn Watch,
) -> ActionResult {
    let found = find_files(target, &guards.exclude_folders, cancel, watch);
    // Stopped during the walk: nothing has been touched and nothing will be. A
    // half-finished walk must not become a delete of whatever it happened to reach.
    if found.truncated == Some(Truncated::Cancelled) {
        return ActionResult::default();
    }
    let (cleanable, held) = partition(&found.files, &guards.hold_options(None));
    execute_files(&cleanable, held, rule_name, guards, hooks, &mut |done, total| watch.on_removing(done, total))
}
