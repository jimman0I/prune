//! `prune-measure deep-clean-compare`: Deep Clean's preview, 3.x beside 4.0 on
//! this PC. **Read-only**: it runs `preview` and nothing else.
//!
//! 3.x runs, then 4.0, then 3.x again. What 3.x's own two runs disagree about is
//! the churn of a PC in use, measured rather than guessed: 4.0 must fall within
//! it, widened by the same amount on each side.
//!
//! Usage: `prune-measure deep-clean-compare --cli <prune-cli.exe>
//! [--settings <file>] [--repo <folder>] [--out <report.json>]`, or
//! `--from <report.json>` to judge a run already made (one takes 25 minutes).
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use serde_json::{Value, json};

const COUNTS: [&str; 3] = ["sizeBytes", "fileCount", "heldCount"];
const FLAGS: [&str; 2] = ["present", "accessible"];
/// Difference 33 in the Phase 3 plan: files this account may not open. Node
/// asks Windows for their size by name, which is answered; 4.0 says the rule
/// needs administrator. Only while 4.0 does say so, and only these rules.
const LISTED: [&str; 2] = ["defender_history", "defender_logs"];

fn is_listed(difference: &str, new: &Value) -> bool {
    let id = difference.split(':').next().unwrap_or_default();
    LISTED.contains(&id) && rows(new).get(id).is_some_and(|r| r["accessible"] == json!(false))
}

fn rows(preview: &Value) -> BTreeMap<String, &Value> {
    preview["rules"].as_array().into_iter().flatten().filter_map(|r| Some((r["id"].as_str()?.to_owned(), r))).collect()
}

/// What 4.0 (`new`) says that 3.x's two runs do not.
pub fn compare(first: &Value, new: &Value, again: &Value) -> Vec<String> {
    let (a, b, c) = (rows(first), rows(new), rows(again));
    let mut out = Vec::new();
    for id in b.keys().filter(|id| !a.contains_key(*id)) {
        out.push(format!("{id}: only 4.0 has it"));
    }
    for (id, old) in &a {
        let Some(new) = b.get(id) else {
            out.push(format!("{id}: only 3.x has it"));
            continue;
        };
        let later = c.get(id).copied().unwrap_or(old);
        if old.get("error").is_some() != new.get("error").is_some() {
            out.push(format!("{id}: error 3.x {} / 4.0 {}", old["error"], new["error"]));
            continue;
        }
        for key in FLAGS {
            if new[key] != old[key] && new[key] != later[key] {
                out.push(format!("{id}: {key} 3.x {} / 4.0 {}", old[key], new[key]));
            }
        }
        for key in COUNTS {
            let (x, y, z) = (old[key].as_i64(), new[key].as_i64(), later[key].as_i64());
            let same = match (x, y, z) {
                (Some(x), Some(y), Some(z)) => {
                    let (low, high) = (x.min(z), x.max(z));
                    let churn = high - low;
                    (low - churn..=high + churn).contains(&y)
                }
                _ => old[key] == new[key],
            };
            if !same {
                out.push(format!("{id}: {key} 3.x {} then {} / 4.0 {}", old[key], later[key], new[key]));
            }
        }
    }
    out
}

fn preview(mut program: Command, work: &Path, repo: &Path) -> Result<Value, String> {
    let out = program
        .args(["preview", "--json"])
        .current_dir(repo)
        .env("UNREVO_SETTINGS_PATH", work.join("settings.json"))
        .env("UNREVO_QUARANTINE_ROOT", work.join("quarantine"))
        .env("UNREVO_SQLITE3_PATH", repo.join(r"electron\build\sqlite3.exe"))
        .env_remove("UNREVO_CLEANERS_PATH")
        .output()
        .map_err(|e| e.to_string())?;
    // A rule that failed makes the exit code 1; the table is still there.
    serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("{program:?}: {e}: {}", String::from_utf8_lossy(&out.stderr)))
}

struct Args {
    cli: PathBuf,
    settings: Option<PathBuf>,
    repo: PathBuf,
    out: Option<PathBuf>,
    from: Option<PathBuf>,
}

fn parse(mut it: impl Iterator<Item = String>) -> Result<Args, String> {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut a = Args {
        cli: PathBuf::new(),
        settings: std::env::var_os("APPDATA").map(|d| Path::new(&d).join(r"Prune\settings.json")),
        repo: here.ancestors().nth(3).unwrap_or(here).to_path_buf(),
        out: None,
        from: None,
    };
    while let Some(flag) = it.next() {
        let value = PathBuf::from(it.next().ok_or_else(|| format!("{flag} needs a value"))?);
        match flag.as_str() {
            "--cli" => a.cli = value,
            "--settings" => a.settings = Some(value),
            "--repo" => a.repo = value,
            "--out" => a.out = Some(value),
            "--from" => a.from = Some(value),
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if a.cli.as_os_str().is_empty() && a.from.is_none() {
        return Err("--cli <prune-cli.exe> (or --from <report.json>) is required".into());
    }
    Ok(a)
}

/// Prints the verdict; true when nothing but the listed differences was found.
fn judge(first: &Value, new: &Value, again: &Value) -> bool {
    let (listed, beyond): (Vec<_>, Vec<_>) = compare(first, new, again).into_iter().partition(|d| is_listed(d, new));
    let count = rows(first).len();
    if beyond.is_empty() {
        println!("{count} rules compared, differences: none beyond the listed");
    } else {
        println!("{count} rules compared, differences: {}", beyond.len());
    }
    beyond.iter().for_each(|d| println!("  {d}"));
    listed.iter().for_each(|d| println!("  listed (33): {d}"));
    // No rules at all is a run that did not work, not a match.
    beyond.is_empty() && count > 0
}

fn judge_report(path: &Path) -> Result<bool, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let report: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    Ok(judge(&report["first"], &report["new"], &report["again"]))
}

fn measure(a: &Args, work: &Path) -> Result<bool, String> {
    std::fs::create_dir_all(work).map_err(|e| e.to_string())?;
    // A copy, so neither side can write the real one and both read the same.
    let settings = a.settings.as_ref().and_then(|p| std::fs::read(p).ok()).unwrap_or_else(|| b"{}".to_vec());
    std::fs::write(work.join("settings.json"), settings).map_err(|e| e.to_string())?;
    let three = || {
        let mut c = Command::new("node");
        c.arg(a.repo.join(r"backend\src\cli.js"));
        c
    };
    eprintln!("3.x preview (1 of 2)...");
    let first = preview(three(), work, &a.repo)?;
    eprintln!("4.0 preview...");
    let new = preview(Command::new(&a.cli), work, &a.repo)?;
    eprintln!("3.x preview (2 of 2)...");
    let again = preview(three(), work, &a.repo)?;
    if let Some(out) = &a.out {
        let report = json!({ "first": first, "new": new, "again": again });
        std::fs::write(out, report.to_string()).map_err(|e| e.to_string())?;
    }
    Ok(judge(&first, &new, &again))
}

pub fn run(args: impl Iterator<Item = String>) -> ExitCode {
    let args = match parse(args) {
        Ok(a) => a,
        Err(why) => {
            eprintln!("{why}");
            return ExitCode::from(2);
        }
    };
    let done = if let Some(report) = &args.from {
        judge_report(report)
    } else {
        let work = std::env::temp_dir().join(format!("prune-compare-{}", std::process::id()));
        let done = measure(&args, &work);
        let _ = std::fs::remove_dir_all(&work);
        done
    };
    match done {
        Ok(same) => ExitCode::from(u8::from(!same)),
        Err(why) => {
            eprintln!("{why}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(rows: &[(&str, Option<i64>, bool)]) -> Value {
        let rows: Vec<Value> = rows
            .iter()
            .map(|(id, size, present)| {
                json!({ "id": id, "sizeBytes": size, "fileCount": 1, "heldCount": 0,
                        "present": present, "accessible": true })
            })
            .collect();
        json!({ "rules": rows })
    }

    fn differences(a: Option<i64>, b: Option<i64>, c: Option<i64>) -> usize {
        let t = |size| table(&[("r", size, true)]);
        compare(&t(a), &t(b), &t(c)).len()
    }

    #[test]
    fn a_static_folder_must_match_to_the_byte() {
        assert_eq!(differences(Some(10), Some(10), Some(10)), 0);
        assert_eq!(differences(Some(10), Some(11), Some(10)), 1);
        assert_eq!(differences(None, None, None), 0);
        assert_eq!(differences(None, Some(1), None), 1);
    }

    #[test]
    fn a_folder_that_moves_on_its_own_is_allowed_that_much() {
        for within in [90, 100, 110, 130] {
            assert_eq!(differences(Some(100), Some(within), Some(120)), 0, "{within}");
        }
        assert_eq!(differences(Some(100), Some(141), Some(120)), 1);
        assert_eq!(differences(Some(100), Some(79), Some(120)), 1);
    }

    #[test]
    fn presence_and_missing_rules() {
        let old = table(&[("gone", Some(1), true), ("here", Some(1), false)]);
        let new = table(&[("here", Some(1), true), ("extra", Some(1), true)]);
        let found = compare(&old, &new, &old);
        assert_eq!(found.len(), 3, "{found:?}");
        assert!(found[0].starts_with("extra: only 4.0"));
        assert!(found.iter().any(|d| d.starts_with("gone: only 3.x")));
        assert!(found.iter().any(|d| d.starts_with("here: present")));
    }

    #[test]
    fn a_listed_rule_is_excused_only_while_4_0_says_it_was_refused() {
        let new = |id: &str, accessible: bool| json!({ "rules": [{ "id": id, "accessible": accessible }] });
        let said = "defender_logs: sizeBytes 3.x 2 then 2 / 4.0 0";
        assert!(is_listed(said, &new("defender_logs", false)));
        assert!(!is_listed(said, &new("defender_logs", true)));
        assert!(!is_listed("chrome_cache: sizeBytes 3.x 2 then 2 / 4.0 0", &new("chrome_cache", false)));
    }

    #[test]
    fn an_empty_run_is_not_a_match() {
        assert!(!judge(&json!({}), &json!({}), &json!({})));
    }
}
