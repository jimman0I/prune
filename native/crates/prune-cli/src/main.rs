//! The Prune command line (3.x `backend/src/cli.js`): list, preview,
//! clean, programs.
//!
//! A console program beside the app, because a windowed one cannot print to a
//! console. It runs the same rules, settings, guards and Quarantine the app
//! does, so a clean from here is the same clean.
//!
//! It will not guess. `clean` with no selection is an error rather than
//! "everything"; a rule the app asks about each time (the free-space wipe)
//! cannot run here; the `recommended` preset leaves out rules that lose data
//! (history, cookies, ...), which run only when named with `--rules`.
//!
//! Exit codes: 0 ok, 1 a rule failed, 2 bad usage.
mod programs;

use std::collections::HashSet;
use std::io::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::ExitCode;

use prune_core::clean::actions::Hooks;
use prune_core::clean::cancel::Cancel;
use prune_core::clean::engine::{RuleResult, Walks, execute_rule, rule_paths_exist, scan_rule_sharing};
use prune_core::clean::guards::{CleanGuards, Removal};
use prune_core::clean::report::{self, Row, build_run};
use prune_core::clean::rules::{Rule, load_all};
use prune_core::clean::user_rules::load_user_rules;
use prune_core::programs::view::format_bytes;
use prune_core::removal::quarantine::Store;
use prune_core::settings::{self, SizeUnits};
use serde_json::{Map, Value, json};

const USAGE: &str = "Usage: prune-cli <command> [options]

Commands
  list                 List the Deep Clean rules.
  preview              Measure rules without changing anything.
  clean                Clean rules (moves files to Quarantine, or deletes).
  programs             List installed programs.
  help                 Show this text.

Selecting rules
  --rules a,b          Exactly these rule ids.
  --preset recommended The rules the app ticks by default. Skips rules that
                       lose data (history, cookies, ...) or search the whole
                       user folder: name those with --rules.
  --except x,y         Leave these out of the selection.
  (preview and list default to every rule; clean requires a selection.)

Options
  --delete-now         Delete outright for this run, overriding the setting.
  --quarantine         Move to Quarantine for this run, overriding the setting.
                       With neither, the Deep Clean setting decides.
  --json               Machine-readable output.
  --report             clean only: leave a short report (time, rules, moved and
                       freed bytes, errors) beside the settings file, for Prune
                       to read. What the scheduled clean uses.
  --settings <file>    Use this settings file.
  --quarantine-dir <d> Use this Quarantine folder.
  --cleaners <file>    Use this rule file instead of the built-in rules.

Listing programs
  --match <pattern>    Only programs whose whole name matches: * is any run of
                       characters, ? is one. Case is ignored.
                       Example: prune-cli programs --match \"Microso*\"
  --install-location   Include each program's install folder.
  --uninstall-command  Include each program's uninstall command.
  --store-apps         Include Microsoft Store apps.

Exit codes: 0 ok, 1 a rule failed, 2 bad usage.";

#[derive(Default)]
struct Args {
    command: Vec<String>,
    rules: Option<String>,
    preset: Option<String>,
    except: Option<String>,
    settings: Option<String>,
    quarantine_dir: Option<String>,
    cleaners: Option<String>,
    json: bool,
    delete_now: bool,
    quarantine: bool,
    report: bool,
    help: bool,
    programs: programs::Options,
}

fn parse(args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut out = Args::default();
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        let Some(option) = arg.strip_prefix("--") else {
            out.command.push(arg);
            continue;
        };
        let (name, inline) = match option.split_once('=') {
            Some((name, value)) => (name, Some(value.to_owned())),
            None => (option, None),
        };
        let flag = match name {
            "json" => Some(&mut out.json),
            "delete-now" => Some(&mut out.delete_now),
            "quarantine" => Some(&mut out.quarantine),
            "report" => Some(&mut out.report),
            "help" => Some(&mut out.help),
            "install-location" => Some(&mut out.programs.install_location),
            "uninstall-command" => Some(&mut out.programs.uninstall_command),
            "store-apps" => Some(&mut out.programs.store_apps),
            _ => None,
        };
        if let Some(flag) = flag {
            if inline.is_some() {
                return Err(format!("Option --{name} does not take a value."));
            }
            *flag = true;
            continue;
        }
        let slot = match name {
            "rules" => &mut out.rules,
            "preset" => &mut out.preset,
            "except" => &mut out.except,
            "settings" => &mut out.settings,
            "quarantine-dir" => &mut out.quarantine_dir,
            "cleaners" => &mut out.cleaners,
            "match" => &mut out.programs.pattern,
            _ => return Err(format!("Unknown option --{name}.")),
        };
        // A following option is never taken as this one's value.
        let value = inline.or_else(|| args.next_if(|v| !v.starts_with('-')));
        *slot = Some(value.ok_or_else(|| format!("Option --{name} needs a value."))?);
    }
    Ok(out)
}

fn list_of(value: Option<&String>) -> Vec<String> {
    value.map_or_else(Vec::new, |v| v.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect())
}

/// Which rules a command acts on. Named rules keep the order given; the preset
/// keeps the file's; both together are their union; nothing asked for is
/// everything (the caller decides whether that is acceptable).
fn select<'a>(all: &'a [Rule], named: &[String], preset: bool, except: &[String]) -> Result<Vec<&'a Rule>, String> {
    let find = |id: &String| all.iter().find(|r| &r.id == id);
    let mut unknown: Vec<&str> = Vec::new();
    let mut selected: Vec<&Rule> = Vec::new();
    if named.is_empty() && !preset {
        selected.extend(all);
    } else {
        let mut seen = HashSet::new();
        if preset {
            let quick = |r: &&Rule| !r.risky && !r.confirm_every_time && !r.only_searches();
            let ticked = all.iter().filter(|r| r.recommended).filter(quick);
            selected.extend(ticked.filter(|r| seen.insert(r.id.as_str())));
        }
        for id in named {
            match find(id) {
                Some(rule) if seen.insert(rule.id.as_str()) => selected.push(rule),
                Some(_) => {}
                None => unknown.push(id),
            }
        }
    }
    unknown.extend(except.iter().filter(|id| find(id).is_none()).map(String::as_str));
    if !unknown.is_empty() {
        let s = if unknown.len() > 1 { "s" } else { "" };
        return Err(format!("Unknown rule id{s}: {}. Run \"prune-cli list\" to see them.", unknown.join(", ")));
    }
    selected.retain(|r| !except.contains(&r.id));
    Ok(selected)
}

/// Printing that does not fall over when what reads it has gone away.
fn say(text: &str) {
    let _ = writeln!(std::io::stdout(), "{text}");
}

fn complain(text: &str) {
    let _ = writeln!(std::io::stderr(), "{text}");
}

struct Output {
    json: bool,
}

impl Output {
    fn emit(&self, data: Value, human: impl FnOnce() -> String) {
        if self.json {
            say(&serde_json::to_string_pretty(&data).unwrap_or_default());
        } else {
            say(&human());
        }
    }

    fn fail(&self, message: &str, code: u8) -> u8 {
        if self.json {
            complain(&json!({ "error": message }).to_string());
        } else {
            complain(message);
        }
        code
    }
}

fn size(bytes: Option<u64>, units: SizeUnits) -> String {
    bytes.map_or_else(|| "-".to_owned(), |b| format_bytes(Some(b), units))
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn panic_text(payload: Box<dyn std::any::Any + Send>) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "The rule stopped unexpectedly.".into())
}

fn list(rules: &[Rule], out: &Output) -> u8 {
    let rows: Vec<Value> = rules
        .iter()
        .map(|r| {
            json!({
                "id": r.id, "name": r.name, "category": r.category, "description": r.description,
                "recommended": r.recommended, "risky": r.risky, "confirmEveryTime": r.confirm_every_time,
            })
        })
        .collect();
    out.emit(json!({ "rules": rows }), || {
        let width = rules.iter().map(|r| r.id.chars().count()).max().unwrap_or(0).max(4);
        let lines: Vec<String> = rules
            .iter()
            .map(|r| {
                let mut line = format!("{:width$}  {} / {}", r.id, r.category, r.name);
                for (on, mark) in
                    [(r.recommended, "recommended"), (r.risky, "loses data"), (r.confirm_every_time, "app only")]
                {
                    if on {
                        line.push_str(&format!("  [{mark}]"));
                    }
                }
                line
            })
            .collect();
        lines.join("\n")
    });
    0
}

fn preview(rules: &[&Rule], guards: &CleanGuards, units: SizeUnits, out: &Output) -> u8 {
    let mut rows = Vec::new();
    let mut lines = Vec::new();
    let mut total = 0u64;
    let mut failed = false;
    let every: Vec<Rule> = rules.iter().map(|r| (*r).clone()).collect();
    let mut walks = Walks::of(&every);
    for rule in rules {
        let scanned = catch_unwind(AssertUnwindSafe(|| {
            scan_rule_sharing(rule, guards, &Cancel::never(), &mut |_| {}, &mut walks)
        }))
        .map_err(panic_text)
        .and_then(|r| r.map_err(|e| e.to_string()));
        match scanned {
            Ok(Some(scan)) => {
                total += scan.size_bytes.unwrap_or(0);
                let mut row = Map::new();
                for (key, value) in [
                    ("id", json!(rule.id)),
                    ("name", json!(rule.name)),
                    ("sizeBytes", json!(scan.size_bytes)),
                    ("fileCount", json!(scan.file_count)),
                    ("heldCount", json!(scan.held_count)),
                    ("present", json!(scan.present)),
                    ("accessible", json!(scan.accessible)),
                ] {
                    row.insert(key.into(), value);
                }
                if let Some(why) = &scan.incomplete {
                    row.insert("incomplete".into(), json!(why));
                }
                rows.push(Value::Object(row));
                let what = if !scan.present {
                    "not installed".to_owned()
                } else if !scan.accessible {
                    "needs administrator".to_owned()
                } else {
                    size(scan.size_bytes, units)
                };
                let mut line = format!("{}  {}  {what}", rule.id, rule.name);
                if let Some(n) = scan.file_count.filter(|n| *n > 0) {
                    line.push_str(&format!("  ({n} files)"));
                }
                if scan.held_count > 0 {
                    line.push_str(&format!("  {} held back", scan.held_count));
                }
                lines.push(line);
            }
            // Never cancelled here.
            Ok(None) => {}
            Err(why) => {
                failed = true;
                rows.push(json!({ "id": rule.id, "name": rule.name, "error": why }));
                lines.push(format!("{}: ERROR {why}", rule.id));
            }
        }
    }
    lines.push(format!("Total: {}", size(Some(total), units)));
    out.emit(json!({ "rules": rows, "totalBytes": total }), || lines.join("\n"));
    u8::from(failed)
}

fn clean(rules: &[&Rule], guards: &CleanGuards, units: SizeUnits, report_it: bool, out: &Output) -> u8 {
    let started = now_ms();
    let store = Store::system();
    let hooks = Hooks::new(&store);
    let mut results = Vec::new();
    for rule in rules {
        let done = catch_unwind(AssertUnwindSafe(|| execute_rule(rule, guards, &hooks, &Cancel::never(), &mut |_| {})))
            .unwrap_or_else(|p| RuleResult {
                id: rule.id.clone(),
                error: Some(panic_text(p)),
                ..RuleResult::default()
            });
        results.push((rule, done));
    }
    let freed: u64 = results.iter().map(|(_, r)| r.freed_bytes).sum();
    let moved: u64 = results.iter().map(|(_, r)| r.moved_bytes).sum();
    let failed = results.iter().any(|(_, r)| r.error.is_some());
    let mode = if guards.removal == Removal::Delete { "delete" } else { "quarantine" };

    if report_it {
        let rows: Vec<Row> = results
            .iter()
            .map(|(rule, r)| Row {
                id: rule.id.clone(),
                freed_bytes: r.freed_bytes,
                moved_bytes: r.moved_bytes,
                skipped_count: r.skipped.len() as u64,
                error: r.error.clone(),
            })
            .collect();
        // A report that cannot be written is said, and does not turn a clean
        // that worked into a failure.
        if let Err(e) = report::write_run(&build_run(started, now_ms(), guards.removal, &rows)) {
            complain(&format!("Could not write the report: {e}"));
        }
    }

    let rows: Vec<Value> = results
        .iter()
        .map(|(rule, r)| {
            let mut row = json!({
                "id": rule.id, "name": rule.name, "freedBytes": r.freed_bytes, "movedBytes": r.moved_bytes,
                "skippedCount": r.skipped.len(),
            });
            if let Some(n) = r.scheduled_for_restart {
                row["scheduledForRestart"] = json!(n);
            }
            if let Some(e) = &r.error {
                row["error"] = json!(e);
            }
            row
        })
        .collect();
    out.emit(json!({ "mode": mode, "freedBytes": freed, "movedBytes": moved, "rules": rows }), || {
        let mut lines: Vec<String> = results
            .iter()
            .map(|(rule, r)| {
                if let Some(e) = &r.error {
                    return format!("{}: ERROR {e}", rule.id);
                }
                let what = if r.freed_bytes > 0 {
                    format!("freed {}", size(Some(r.freed_bytes), units))
                } else if r.moved_bytes > 0 {
                    format!("moved {}", size(Some(r.moved_bytes), units))
                } else {
                    "nothing to do".into()
                };
                let mut line = format!("{}: {what}", rule.name);
                if !r.skipped.is_empty() {
                    line.push_str(&format!(", {} skipped", r.skipped.len()));
                }
                if let Some(n) = r.scheduled_for_restart {
                    line.push_str(&format!(", {n} scheduled for restart"));
                }
                line
            })
            .collect();
        let mut total = format!("Freed {}", size(Some(freed), units));
        if moved > 0 {
            total.push_str(&format!(
                ", moved {} (Quarantine or the Recycle Bin: the space is back once that is emptied)",
                size(Some(moved), units)
            ));
        }
        lines.push(total + ".");
        lines.join("\n")
    });
    u8::from(failed)
}

fn run(args: Args) -> u8 {
    let command = args.command.first().map(String::as_str);
    if args.help || command == Some("help") {
        say(USAGE);
        return 0;
    }
    let Some(command) = command else {
        complain(USAGE);
        return 2;
    };
    if !["list", "preview", "clean", "programs"].contains(&command) || args.command.len() > 1 {
        complain(&format!("Unknown command \"{}\".\n\n{USAGE}", args.command.join(" ")));
        return 2;
    }
    if args.delete_now && args.quarantine {
        complain("--delete-now and --quarantine cannot be used together.");
        return 2;
    }
    if args.report && command != "clean" {
        complain("--report is only for clean.");
        return 2;
    }
    let out = Output { json: args.json };
    if command == "programs" {
        return programs::run(&args.programs, &out);
    }
    if let Some(flag) = args.programs.given() {
        complain(&format!("--{flag} is only for programs."));
        return 2;
    }

    // The rules an override file names are the whole set; the person's are not added.
    let all = match load_all(load_user_rules()) {
        Ok(rules) => rules,
        Err(e) => return out.fail(&format!("Could not read the cleaner rules: {e}"), 1),
    };
    if let Some(preset) = args.preset.as_deref().filter(|p| *p != "recommended") {
        return out.fail(&format!("Unknown preset \"{preset}\". The only preset is \"recommended\"."), 2);
    }
    let named = list_of(args.rules.as_ref());
    let selected = match select(&all, &named, args.preset.is_some(), &list_of(args.except.as_ref())) {
        Ok(selected) => selected,
        Err(why) => return out.fail(&why, 2),
    };
    if command == "list" {
        return list(&all, &out);
    }
    if command == "clean" {
        if named.is_empty() && args.preset.is_none() {
            return out.fail("clean needs a selection: --rules a,b or --preset recommended.", 2);
        }
        let asked: Vec<&str> = selected.iter().filter(|r| r.confirm_every_time).map(|r| r.id.as_str()).collect();
        if !asked.is_empty() {
            let verb = if asked.len() > 1 { "are" } else { "is" };
            let message = format!(
                "{} {verb} asked about in the app each time and cannot be run from the command line.",
                asked.join(", ")
            );
            return out.fail(&message, 2);
        }
    }

    let saved = settings::load(&settings::settings_path());
    let removal = if args.delete_now { Some("delete") } else { args.quarantine.then_some("quarantine") };
    let mut guards = CleanGuards::from_settings(&saved, removal);
    if selected.iter().any(|r| r.requires_program.is_some()) {
        guards.installed_program_names = prune_core::programs::registry::list_installed_programs()
            .into_iter()
            .map(|p| p.name.to_lowercase())
            .collect();
    }
    // The preset is "what the app would tick": rules for software that is not
    // here are left out rather than run for nothing.
    let targets: Vec<&Rule> = if args.preset.is_some() {
        selected.into_iter().filter(|r| rule_paths_exist(r, &guards)).collect()
    } else {
        selected
    };

    if command == "preview" {
        preview(&targets, &guards, saved.size_units, &out)
    } else {
        clean(&targets, &guards, saved.size_units, args.report, &out)
    }
}

fn main() -> ExitCode {
    let args = match parse(std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned())) {
        Ok(args) => args,
        Err(why) => {
            complain(&format!("{why}\n\n{USAGE}"));
            return ExitCode::from(2);
        }
    };
    // The engine reads these where it needs them.
    for (name, value) in [
        ("UNREVO_SETTINGS_PATH", &args.settings),
        ("UNREVO_QUARANTINE_ROOT", &args.quarantine_dir),
        ("UNREVO_CLEANERS_PATH", &args.cleaners),
    ] {
        if let Some(value) = value {
            // SAFETY: first thing in `main`, before any other thread exists.
            unsafe { std::env::set_var(name, value) };
        }
    }
    ExitCode::from(run(args))
}
