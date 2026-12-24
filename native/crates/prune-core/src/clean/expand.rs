//! `%VARIABLE%` and `~` in a rule's paths (3.x `lib/expandPath.js`).
//!
//! Deliberately only the handful of tokens the rule set and imported cleaner
//! files use. A token whose variable is not set expands to nothing, so the path
//! that results matches nothing (see `glob`, which refuses a path with no drive
//! rather than reading it against whatever folder the process happens to be in).

/// The tokens, in 3.x's order, each with how its value is found.
///
/// `lookup` answers an environment variable's value, or nothing. Windows'
/// environment is case-insensitive and an empty value counts as unset, as
/// JavaScript's `||` treats it.
pub fn expand_with(raw: &str, lookup: &dyn Fn(&str) -> Option<String>) -> String {
    let get = |name: &str| lookup(name).filter(|v| !v.is_empty());
    let or_empty = |name: &str| get(name).unwrap_or_default();

    let system_root = || get("SYSTEMROOT").or_else(|| get("WINDIR"));
    let windir = || get("WINDIR").or_else(|| get("SYSTEMROOT"));

    let mut text = raw.to_owned();
    for (token, value) in [
        ("APPDATA", or_empty("APPDATA")),
        ("LOCALAPPDATA", or_empty("LOCALAPPDATA")),
        ("SYSTEMROOT", system_root().unwrap_or_default()),
        // %WINDIR% is the same folder under its other name, and Windows accepts
        // both everywhere. Left out of 3.x's first version, which made a rule
        // written with it fail silently.
        ("WINDIR", windir().unwrap_or_default()),
        ("PROGRAMDATA", or_empty("ProgramData")),
        // "C:" with no trailing separator, which is how Windows itself sets it.
        // The Recycle Bin is the only rule that needs it: the bin lives at the
        // root of each volume rather than anywhere under a profile.
        (
            "SYSTEMDRIVE",
            get("SystemDrive").unwrap_or_else(|| first_two(&get("SYSTEMROOT").unwrap_or_else(|| "C:".to_owned()))),
        ),
        ("PROGRAMFILES(X86)", or_empty("ProgramFiles(x86)")),
        ("PROGRAMFILES", or_empty("ProgramFiles")),
        // The names imported cleaner files use, so an imported cleaner resolves
        // them the same way.
        ("USERPROFILE", or_empty("USERPROFILE")),
        ("TEMP", get("TEMP").or_else(|| get("TMP")).unwrap_or_default()),
        ("COMMONAPPDATA", or_empty("ProgramData")),
        ("LOCALAPPDATALOW", get("LOCALAPPDATA").map(|l| format!(r"{}\LocalLow", dirname(&l))).unwrap_or_default()),
        (
            "WINDOWSSYSTEM",
            system_root().map(|r| format!(r"{}\System32", r.trim_end_matches(['\\', '/']))).unwrap_or_default(),
        ),
    ] {
        text = replace_token(&text, token, &value);
    }

    if let Some(rest) = text.strip_prefix('~') {
        let home = or_empty("USERPROFILE");
        let rest = rest.strip_prefix(['\\', '/']).unwrap_or(rest);
        return join_home(&home, rest);
    }
    text
}

/// [`expand_with`] against this process's environment.
pub fn expand_path(raw: &str) -> String {
    expand_with(raw, &|name| std::env::var(name).ok())
}

/// `%TOKEN%` replaced wherever it appears, in any case.
fn replace_token(text: &str, token: &str, value: &str) -> String {
    let needle = format!("%{}%", token.to_ascii_lowercase());
    let lower = text.to_ascii_lowercase();
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    while let Some(at) = lower[from..].find(&needle) {
        let at = from + at;
        out.push_str(&text[from..at]);
        out.push_str(value);
        from = at + needle.len();
    }
    out.push_str(&text[from..]);
    out
}

/// The first two characters, as `slice(0, 2)` takes them.
fn first_two(text: &str) -> String {
    text.chars().take(2).collect()
}

/// A path's folder: everything before its last separator.
fn dirname(path: &str) -> &str {
    let trimmed = path.trim_end_matches(['\\', '/']);
    trimmed.rfind(['\\', '/']).map_or("", |i| &trimmed[..i])
}

/// Node's `join(homedir(), rest)`: one separator between, forward slashes and
/// doubled separators in the tail made single.
fn join_home(home: &str, rest: &str) -> String {
    let tail: Vec<&str> = rest.split(['\\', '/']).filter(|p| !p.is_empty()).collect();
    if tail.is_empty() {
        return home.to_owned();
    }
    format!(r"{}\{}", home.trim_end_matches(['\\', '/']), tail.join(r"\"))
}
