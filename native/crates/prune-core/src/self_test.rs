//! The sandbox test in Settings (3.x `sandboxTest.js`): the real engine, on two
//! files in a folder made for it, to prove that measuring and cleaning work
//! before anybody trusts them with their own.
//!
//! 3.x pointed the process's own LOCALAPPDATA at the folder. Here other threads
//! read that too, so the rule and the quarantine are given the folder instead.
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::clean::actions::Hooks;
use crate::clean::cancel::Cancel;
use crate::clean::engine::{execute_rule, scan_rule};
use crate::clean::guards::CleanGuards;
use crate::clean::rules::{Action, Rule};
use crate::removal::quarantine::Store;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub name: &'static str,
    pub passed: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub passed: bool,
    pub steps: Vec<Step>,
    pub error: Option<String>,
}

const BYTES: u64 = 15;

/// The folder, taken away again however the test ends.
struct Sandbox(PathBuf);

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn make(under: &Path) -> std::io::Result<Sandbox> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let name = format!("prune-sandbox-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    let dir = under.join(name);
    // `create_dir`, not `_all`: a folder that is already there is not ours.
    fs::create_dir(&dir)?;
    Ok(Sandbox(dir))
}

pub fn run() -> Outcome {
    run_in(&std::env::temp_dir())
}

pub fn run_in(under: &Path) -> Outcome {
    let mut steps = Vec::new();
    let done = attempt(under, &mut steps);
    Outcome { passed: done.is_ok(), steps, error: done.err() }
}

fn attempt(under: &Path, steps: &mut Vec<Step>) -> Result<(), String> {
    let mut step = |name, passed, detail: String| steps.push(Step { name, passed, detail });
    let text = |e: std::io::Error| e.to_string();

    let sandbox = make(under).map_err(text)?;
    step("Create an isolated sandbox directory", true, sandbox.0.display().to_string());

    let junk = sandbox.0.join("Temp");
    let kept = sandbox.0.join("quarantine");
    fs::create_dir(&junk).map_err(text)?;
    fs::write(junk.join("dummy1.txt"), "12345").map_err(text)?;
    fs::write(junk.join("dummy2.txt"), "1234567890").map_err(text)?;
    step("Populate dummy junk files with known sizes", true, format!("{BYTES} bytes across 2 files"));

    let store = Store { root: kept.clone(), stats: sandbox.0.join("stats.json") };
    let pattern = junk.join("*").display().to_string();
    let rule = Rule {
        id: "sandbox_user_temp".into(),
        category: "Sandbox".into(),
        name: "Temp folder".into(),
        description: "A copy of the real user_temp rule, pointed at the sandbox.".into(),
        is_safe: true,
        recommended: true,
        actions: vec![Action::Delete {
            paths: vec![pattern.clone()],
            exclude_names: Vec::new(),
            files_only: false,
            user_defined: false,
        }],
        risky: false,
        confirm_every_time: false,
        requires_program: None,
        user_defined: false,
        imported: false,
    };
    step("Point the rule and the quarantine at the sandbox", true, pattern);

    // Nothing is held back for being new, and nothing is ever deleted outright.
    let guards = CleanGuards::default();
    let scan = scan_rule(&rule, &guards, &Cancel::default(), &mut |_| {})
        .map_err(|e| e.message)?
        .ok_or("the scan was stopped")?;
    let (size, files) = (scan.size_bytes.unwrap_or(0), scan.file_count.unwrap_or(0));
    let ok = size == BYTES && files == 2 && scan.present;
    let found = format!("{size} B across {files} files (expected {BYTES} B across 2)");
    step("Run the real scan against the sandbox", ok, found);
    if !ok {
        return Err("the scan did not report the expected sandbox sizes".into());
    }

    let result = execute_rule(&rule, &guards, &Hooks::new(&store), &Cancel::default(), &mut |_| {});
    let (moved, skipped) = (result.moved_bytes, result.skipped.len());
    let ok = moved == BYTES && skipped == 0 && result.error.is_none();
    let how = format!("moved {moved} B (expected {BYTES}), {skipped} skipped");
    step("Run the real clean against the sandbox", ok, how);
    if !ok {
        return Err(result.error.unwrap_or_else(|| "the clean did not free the expected amount".into()));
    }

    let gone = !junk.join("dummy1.txt").exists() && !junk.join("dummy2.txt").exists();
    let folder = junk.is_dir();
    let quarantined = fs::read_dir(&kept).is_ok_and(|mut d| d.next().is_some());
    let ok = gone && folder && quarantined;
    let detail = if ok {
        "contents quarantined, folder intact".to_owned()
    } else {
        format!("gone={gone}, folder={folder}, quarantined={quarantined}")
    };
    step("Verify the files moved to quarantine and the folder survived", ok, detail);
    if ok { Ok(()) } else { Err("the folder was not as it should be after the clean".into()) }
}
