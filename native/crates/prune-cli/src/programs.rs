//! `prune-cli programs` (3.x `lib/programFilter.js` and `runPrograms`): the
//! installed programs, filtered by a whole-name pattern. Reads only.
use prune_core::programs::collate::{self, Mode};
use prune_core::programs::model::{Program, Source};
use prune_core::programs::{registry, store};
use serde_json::{Value, json};

use crate::Output;

#[derive(Default)]
pub struct Options {
    pub pattern: Option<String>,
    pub install_location: bool,
    pub uninstall_command: bool,
    pub store_apps: bool,
}

impl Options {
    /// The first of these that was given, for refusing it on another command.
    pub fn given(&self) -> Option<&'static str> {
        [
            (self.pattern.is_some(), "match"),
            (self.install_location, "install-location"),
            (self.uninstall_command, "uninstall-command"),
            (self.store_apps, "store-apps"),
        ]
        .into_iter()
        .find_map(|(on, name)| on.then_some(name))
    }
}

/// Whether the whole of `name` matches `pattern`: `*` is any run of characters,
/// `?` is exactly one, everything else is itself, and case is ignored.
fn matches(pattern: &str, name: &str) -> bool {
    let fold = |s: &str| s.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect::<Vec<char>>();
    let (pattern, name) = (fold(pattern), fold(name));
    let (mut p, mut n) = (0, 0);
    // Where to go back to: the last `*`, and how much of the name it has taken.
    let mut star: Option<(usize, usize)> = None;
    while n < name.len() {
        match pattern.get(p) {
            Some('*') => {
                star = Some((p, n));
                p += 1;
            }
            Some(c) if *c == '?' || *c == name[n] => {
                p += 1;
                n += 1;
            }
            _ => {
                let Some((at, taken)) = star else { return false };
                star = Some((at, taken + 1));
                p = at + 1;
                n = taken + 1;
            }
        }
    }
    pattern[p..].iter().all(|c| *c == '*')
}

/// The programs a pattern names, by name. No pattern is all of them.
fn pick(mut programs: Vec<Program>, pattern: Option<&str>) -> Vec<Program> {
    if let Some(pattern) = pattern.map(str::trim).filter(|p| !p.is_empty()) {
        programs.retain(|p| matches(pattern, &p.name));
    }
    programs.sort_by(|a, b| collate::compare(&a.name, &b.name, Mode::Base));
    programs
}

/// An empty text is not a folder or a command.
fn told(text: Option<&String>) -> Option<&str> {
    text.map(String::as_str).filter(|t| !t.is_empty())
}

fn describe(program: &Program, options: &Options) -> Value {
    let mut row = json!({
        "name": program.name,
        "version": program.version,
        "publisher": program.publisher,
        "installDate": program.install_date,
        "sizeBytes": program.size_bytes,
        "architecture": program.architecture.map(|a| a.label()),
        "source": if program.source == Source::Store { "store" } else { "registry" },
    });
    if options.install_location {
        row["installLocation"] = json!(told(program.install_location.as_ref()));
    }
    if options.uninstall_command {
        row["uninstallCommand"] = json!(told(program.uninstall_string.as_ref()));
    }
    row
}

fn line(program: &Program, options: &Options) -> String {
    let mut line = program.name.clone();
    if !program.version.is_empty() {
        line.push_str(&format!("  {}", program.version));
    }
    if !program.publisher.is_empty() {
        line.push_str(&format!("  ({})", program.publisher));
    }
    for (on, what, value) in [
        (options.install_location, "Install location", &program.install_location),
        (options.uninstall_command, "Uninstall command", &program.uninstall_string),
    ] {
        if on {
            line.push_str(&format!("\n    {what}: {}", told(value.as_ref()).unwrap_or("-")));
        }
    }
    line
}

pub fn run(options: &Options, out: &Output) -> u8 {
    let mut programs = registry::list_installed_programs();
    if options.store_apps {
        programs.extend(store::list_store_apps());
    }
    let programs = pick(programs, options.pattern.as_deref());
    let rows: Vec<Value> = programs.iter().map(|p| describe(p, options)).collect();
    out.emit(json!({ "programs": rows }), || {
        let mut lines: Vec<String> = programs.iter().map(|p| line(p, options)).collect();
        lines.push(format!("{} program{}.", programs.len(), if programs.len() == 1 { "" } else { "s" }));
        lines.join("\n")
    });
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program(name: &str) -> Program {
        Program { name: name.into(), ..Program::default() }
    }

    #[test]
    fn a_pattern_is_the_whole_name() {
        for (pattern, name, expected) in [
            ("7-Zip", "7-zip", true),
            ("Zip", "7-Zip", false),
            ("*zip*", "7-Zip 24", true),
            ("Microso*", "Microsoft Edge", true),
            ("Microso*", "Not Microsoft", false),
            ("7?Zip", "7-Zip", true),
            ("7?Zip", "7Zip", false),
            ("*a*b*c", "xaxbxbxc", true),
            ("*a*b*c", "xaxbxbx", false),
            ("a.c", "abc", false),
            ("Notepad++ (x64)", "notepad++ (X64)", true),
            ("*", "", true),
            ("?", "", false),
            ("ΕΦΑΡΜΟΓΉ*", "Εφαρμογή 2", true),
        ] {
            assert_eq!(matches(pattern, name), expected, "{pattern} on {name}");
        }
    }

    #[test]
    fn the_list_is_by_name_and_a_blank_pattern_is_everything() {
        let all = || ["zed", "Alpha", "beta"].map(program).to_vec();
        let names = |p: Vec<Program>| p.into_iter().map(|p| p.name).collect::<Vec<_>>();
        assert_eq!(names(pick(all(), None)), ["Alpha", "beta", "zed"]);
        assert_eq!(names(pick(all(), Some("  "))), ["Alpha", "beta", "zed"]);
        assert_eq!(names(pick(all(), Some(" BET* "))), ["beta"]);
    }

    #[test]
    fn the_extra_fields_are_there_only_when_asked_for() {
        let mut p = program("Tool");
        p.version = "1.2".into();
        p.publisher = "Someone".into();
        p.install_location = Some(String::new());
        p.uninstall_string = Some("\"C:\\Tool\\u.exe\"".into());
        p.source = Source::Store;
        let plain = describe(&p, &Options::default());
        assert_eq!((&plain["source"], &plain["architecture"]), (&json!("store"), &json!(null)));
        assert!(plain.get("installLocation").is_none() && plain.get("uninstallCommand").is_none());
        let options = Options { install_location: true, uninstall_command: true, ..Options::default() };
        let full = describe(&p, &options);
        assert_eq!(
            (&full["installLocation"], &full["uninstallCommand"]),
            (&json!(null), &json!("\"C:\\Tool\\u.exe\""))
        );
        assert_eq!(
            line(&p, &options),
            "Tool  1.2  (Someone)\n    Install location: -\n    Uninstall command: \"C:\\Tool\\u.exe\""
        );
    }
}
