//! Installing through Windows' own package manager. Prune never downloads or
//! runs an installer itself: it asks winget, shows what winget says and passes
//! on what was ticked.
//!
//! winget's words are in Windows' language, so nothing here depends on them:
//! the search table is read by where its columns stand, and a package's
//! details by the order of their lines.
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;
use unicode_width::UnicodeWidthChar;

/// winget's "no packages found" (`APPINSTALLER_CLI_ERROR_NO_APPLICATIONS_FOUND`).
pub const NOTHING_FOUND: i32 = 0x8A15_0014_u32 as i32;
/// No newer version, the package is installed, another version of it is.
const ALREADY: [i32; 3] = [0x8A15_002B_u32 as i32, 0x8A15_0061_u32 as i32, 0x8A15_010D_u32 as i32];
/// Saved lists longer than this are cut.
const MOST: usize = 1000;

/// The two places winget installs from. No other is ever asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Source {
    Winget,
    MsStore,
}

impl Source {
    pub fn name(self) -> &'static str {
        match self {
            Source::Winget => "winget",
            Source::MsStore => "msstore",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub id: String,
    /// The id, where winget gave no name.
    pub name: String,
    /// Empty when not known.
    pub version: String,
    pub source: Source,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Details {
    pub publisher: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Installed,
    Already,
    /// The last thing winget said.
    Failed(String),
}

/// What one run of winget gave.
#[derive(Debug, Clone)]
pub struct Ran {
    pub code: i32,
    pub out: String,
}

/// Runs winget with these arguments.
pub type Run<'a> = dyn Fn(&[String]) -> io::Result<Ran> + 'a;

/// An id that cannot be read as anything but an id.
pub fn valid_id(id: &str) -> bool {
    id.len() <= 128
        && id.starts_with(|c: char| c.is_ascii_alphanumeric())
        && id.chars().all(|c| c.is_ascii_alphanumeric() || "._-+".contains(c))
}

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

pub fn search_args(query: &str) -> Vec<String> {
    // Leading dashes would make the words an option.
    let query = query.trim().trim_start_matches('-');
    args(&["search", "--query", query, "--source", "winget", "--count", "30", "--disable-interactivity"])
}

pub fn show_args(p: &Package) -> Vec<String> {
    args(&["show", "--id", &p.id, "--exact", "--source", p.source.name(), "--disable-interactivity"])
}

/// The person is told that installing accepts the licence terms.
pub fn install_args(p: &Package) -> Vec<String> {
    let mut out = args(&["install", "--id", &p.id, "--exact", "--source", p.source.name()]);
    out.extend(args(&["--silent", "--accept-package-agreements", "--disable-interactivity"]));
    if p.source == Source::MsStore {
        out.push("--accept-source-agreements".to_owned());
    }
    out
}

/// What winget has a newer version of, from its own catalog only.
pub fn upgrades_args() -> Vec<String> {
    args(&["upgrade", "--source", "winget", "--disable-interactivity"])
}

/// The person is told that updating accepts the licence terms.
pub fn upgrade_args(p: &Package) -> Vec<String> {
    let mut out = args(&["upgrade", "--id", &p.id, "--exact", "--source", p.source.name()]);
    out.extend(args(&["--silent", "--accept-package-agreements", "--disable-interactivity"]));
    out
}

/// The lines as they were last drawn: winget redraws its spinner over itself.
fn lines(out: &str) -> impl DoubleEndedIterator<Item = &str> {
    out.split('\n').map(|l| l.trim_end_matches('\r').rsplit('\r').next().unwrap_or(""))
}

/// The part of a line between two screen columns.
fn columns(line: &str, from: usize, to: usize) -> &str {
    let (mut at, mut start, mut end) = (0, line.len(), line.len());
    for (i, c) in line.char_indices() {
        if at >= from && start == line.len() {
            start = i;
        }
        if at >= to {
            end = i;
            break;
        }
        at += c.width().unwrap_or(0);
    }
    line.get(start..end).unwrap_or("").trim()
}

/// The screen columns where the header's words begin.
fn starts(header: &str) -> Vec<usize> {
    let (mut at, mut blank, mut out) = (0, true, Vec::new());
    for c in header.chars() {
        if !c.is_whitespace() && blank {
            out.push(at);
        }
        blank = c.is_whitespace();
        at += c.width().unwrap_or(0);
    }
    out
}

/// The line under a table's header.
fn rule(all: &[&str]) -> Option<usize> {
    let at = all.iter().position(|l| l.len() >= 10 && l.bytes().all(|b| b == b'-'));
    at.filter(|r| *r > 0)
}

/// The rows of `winget search`: name, id and version are its first columns.
pub fn parse_search(out: &str) -> Vec<Package> {
    let all: Vec<&str> = lines(out).collect();
    let Some(rule) = rule(&all) else { return Vec::new() };
    let at = starts(all[rule - 1]);
    if at.len() < 3 {
        return Vec::new();
    }
    let version_end = at.get(3).copied().unwrap_or(usize::MAX);
    let row = |line: &&str| {
        let id = columns(line, at[1], at[2]);
        let name = columns(line, at[0], at[1]);
        let version = columns(line, at[2], version_end);
        // A closing remark is cut into columns too, and its "id" is not one.
        let whole = !name.is_empty() && !version.is_empty() && valid_id(id);
        whole.then(|| Package { id: id.into(), name: name.into(), version: version.into(), source: Source::Winget })
    };
    all[rule + 1..].iter().filter_map(row).collect()
}

/// The rows of `winget upgrade`, with the version installed now beside each.
/// Only the first table: what follows it, winget leaves to be named.
pub fn parse_upgrade(out: &str) -> Vec<(Package, String)> {
    let all: Vec<&str> = lines(out).collect();
    let Some(rule) = rule(&all) else { return Vec::new() };
    let rows = &all[rule + 1..];
    let blank_before = |line: &str, at: usize| columns(line, at.saturating_sub(1), at).is_empty();
    let mut at = starts(all[rule - 1]);
    // A header word that stands inside a value is the second word of two.
    if at.len() > 4 {
        let first = rows.first().copied().unwrap_or_default();
        at.retain(|&start| start == 0 || blank_before(first, start));
    }
    let [name_at, id_at, version_at, newer_at, ..] = at[..] else { return Vec::new() };
    let in_table = |line: &&&str| {
        [id_at, version_at, newer_at].iter().all(|&at| blank_before(line, at))
            && !columns(line, id_at, version_at).is_empty()
    };
    let mut seen = HashSet::new();
    let row = |line: &&str| {
        let id = columns(line, id_at, version_at);
        let name = columns(line, name_at, id_at);
        let from = columns(line, version_at, newer_at);
        let version = columns(line, newer_at, usize::MAX);
        let whole = !name.is_empty() && !from.is_empty() && !version.is_empty() && valid_id(id);
        let package = Package { id: id.into(), name: name.into(), version: version.into(), source: Source::Winget };
        (whole && seen.insert(id.to_lowercase())).then(|| (package, from.to_owned()))
    };
    rows.iter().take_while(in_table).filter_map(row).collect()
}

/// The two versions begin with the same number: a step within one main version.
/// A version that cannot be read that way is not called small.
pub fn small_update(from: &str, to: &str) -> bool {
    let main = |v: &str| {
        let digits: String = v.trim_start_matches(['v', 'V']).chars().take_while(char::is_ascii_digit).collect();
        digits.parse::<u64>().ok()
    };
    matches!((main(from), main(to)), (Some(a), Some(b)) if a == b)
}

/// What follows the colon of a `label: value` line that is not indented.
fn value(line: &str) -> Option<String> {
    if line.starts_with(char::is_whitespace) {
        return None;
    }
    let (_, rest) = line.split_once([':', '：'])?;
    Some(rest.trim().to_owned()).filter(|v| !v.is_empty())
}

/// The top of `winget show`: `Found Name [id]`, the version, the publisher.
pub fn parse_show(out: &str, id: &str) -> Details {
    let mark = format!("[{}]", id.to_lowercase());
    let mut rest = lines(out).skip_while(|l| !l.to_lowercase().contains(&mark)).skip(1);
    let version = rest.next().and_then(value);
    let publisher = rest.next().and_then(value);
    Details { publisher, version }
}

/// The packages of a list saved by `winget export`, or why it is not one.
pub fn parse_list(text: &str) -> Result<Vec<Package>, String> {
    let json: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let sources = json.get("Sources").and_then(Value::as_array).ok_or("This is not a list saved by winget.")?;
    let (mut seen, mut out) = (HashSet::new(), Vec::new());
    for entry in sources {
        // By name only: an address in the file is never used.
        let source = match entry.pointer("/SourceDetails/Name").and_then(Value::as_str) {
            Some("winget") => Source::Winget,
            Some("msstore") => Source::MsStore,
            _ => continue,
        };
        for p in entry.get("Packages").and_then(Value::as_array).into_iter().flatten() {
            let text = |key| p.get(key).and_then(Value::as_str).unwrap_or_default();
            let id = text("PackageIdentifier");
            if out.len() < MOST && valid_id(id) && seen.insert((source, id.to_lowercase())) {
                out.push(Package { id: id.into(), name: id.into(), version: text("Version").into(), source });
            }
        }
    }
    Ok(out)
}

/// The last thing said, or the code where nothing was.
fn last_words(ran: &Ran) -> String {
    let said = lines(&ran.out).map(str::trim).rfind(|l| !l.is_empty()).map(str::to_owned);
    said.unwrap_or_else(|| format!("0x{:08X}", ran.code))
}

pub fn outcome(code: i32, out: &str) -> Outcome {
    match code {
        0 => Outcome::Installed,
        c if ALREADY.contains(&c) => Outcome::Already,
        _ => Outcome::Failed(last_words(&Ran { code, out: out.to_owned() })),
    }
}

fn ran(run: &Run, words: &[String]) -> Result<Ran, String> {
    run(words).map_err(|e| e.to_string())
}

pub fn search(run: &Run, query: &str) -> Result<Vec<Package>, String> {
    let said = ran(run, &search_args(query))?;
    match said.code {
        0 => Ok(parse_search(&said.out)),
        NOTHING_FOUND => Ok(Vec::new()),
        _ => Err(last_words(&said)),
    }
}

/// Nothing is known of a package winget cannot show.
pub fn details(run: &Run, p: &Package) -> Details {
    match ran(run, &show_args(p)) {
        Ok(said) if said.code == 0 => parse_show(&said.out, &p.id),
        _ => Details::default(),
    }
}

/// The apps winget has a newer version of.
pub fn upgrades(run: &Run) -> Result<Vec<(Package, String)>, String> {
    let said = ran(run, &upgrades_args())?;
    match said.code {
        0 => Ok(parse_upgrade(&said.out)),
        code if code == NOTHING_FOUND || ALREADY.contains(&code) => Ok(Vec::new()),
        _ => Err(last_words(&said)),
    }
}

pub fn install(run: &Run, p: &Package) -> Outcome {
    acted(run, &install_args(p))
}

pub fn upgrade(run: &Run, p: &Package) -> Outcome {
    acted(run, &upgrade_args(p))
}

fn acted(run: &Run, words: &[String]) -> Outcome {
    match ran(run, words) {
        Ok(said) => outcome(said.code, &said.out),
        Err(why) => Outcome::Failed(why),
    }
}

/// The installed apps winget knows, written to `file`; how many there are.
pub fn save(run: &Run, file: &Path) -> Result<usize, String> {
    let path = file.to_string_lossy();
    let said = ran(run, &args(&["export", "--output", &path, "--include-versions", "--disable-interactivity"]))?;
    if said.code != 0 {
        return Err(last_words(&said));
    }
    let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    parse_list(&text).map(|list| list.len())
}

/// winget's own place for this user, never a search of PATH.
pub fn program() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")?;
    let exe = Path::new(&local).join(r"Microsoft\WindowsApps\winget.exe");
    // It is an alias, which cannot be followed like a file.
    exe.symlink_metadata().is_ok().then_some(exe)
}

/// Runs the real winget, with no window of its own.
pub fn run(words: &[String]) -> io::Result<Ran> {
    let exe = program().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "winget is not installed."))?;
    let mut command = std::process::Command::new(exe);
    command.args(words).stdin(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let out = command.output()?;
    let mut said = String::from_utf8_lossy(&out.stdout).into_owned();
    said.push_str(&String::from_utf8_lossy(&out.stderr));
    Ok(Ran { code: out.status.code().unwrap_or(-1), out: said })
}
