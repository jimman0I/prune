//! What must never be deleted, however it is asked for (3.x
//! `services/pathGuard.js`, `protectionReason`).
//!
//! This is Deep Clean's guard and the Disk Map's. It is **not**
//! `programs::protection::permanent_deletion_refusal`: that one is the uninstall
//! variant, which drops the rule about Program Files (the folder an uninstaller
//! leaves there is the most common leftover of all) and allows one program's own
//! Prefetch trace.
//!
//! The rule is deny-by-suspicion: anything unparseable, relative or capable of
//! climbing is refused rather than analysed. A path containing `..` cannot be
//! reasoned about by prefix matching at all ("C:\Users\jim\..\..\Windows" IS
//! C:\Windows), so it never gets that far.
use crate::data_dirs;

/// The places the guard names, read from the environment (and from where this
/// app keeps its Quarantine).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathGuard {
    pub system_root: String,
    pub program_files: String,
    pub program_files_x86: String,
    pub users_root: String,
    pub quarantine_root: String,
}

/// Comparable form: separators folded to backslashes and trailing ones dropped,
/// lower-cased. Windows paths are case-insensitive, and the Disk Map builds
/// them by joining, so both spellings arrive here.
fn normalize(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    let mut last_sep = false;
    for c in path.chars() {
        if c == '/' || c == '\\' {
            if !last_sep {
                out.push('\\');
            }
            last_sep = true;
        } else {
            out.extend(c.to_lowercase());
            last_sep = false;
        }
    }
    out.trim_end_matches('\\').to_owned()
}

/// Whether `path` is `parent` or sits underneath it. The separator in the
/// comparison is what makes this correct: "C:\Windows Update Logs" starts with
/// "C:\Windows" as a string and is not inside it as a path.
fn is_at_or_under(path: &str, parent: &str) -> bool {
    if parent.is_empty() {
        return false;
    }
    let (target, root) = (normalize(path), normalize(parent));
    target == root || target.starts_with(&format!("{root}\\"))
}

/// Exactly one level below a parent: a whole user profile under C:\Users, which
/// is as catastrophic to delete as C:\Users itself.
fn is_immediate_child_of(path: &str, parent: &str) -> bool {
    if !is_at_or_under(path, parent) {
        return false;
    }
    let rest = &normalize(path)[normalize(parent).len()..];
    let rest = rest.trim_start_matches('\\');
    !rest.is_empty() && !rest.contains('\\')
}

fn has_drive_and_separator(raw: &str) -> bool {
    let b = raw.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

fn is_unc(raw: &str) -> bool {
    let b = raw.as_bytes();
    b.len() >= 3 && (b[0] == b'\\' || b[0] == b'/') && (b[1] == b'\\' || b[1] == b'/') && b[2] != b'\\' && b[2] != b'/'
}

impl PathGuard {
    /// From this process's environment, as 3.x's `defaults()`.
    pub fn from_env() -> PathGuard {
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        let drive = var("SystemDrive").unwrap_or_else(|| "C:".to_owned());
        PathGuard {
            system_root: var("SystemRoot").or_else(|| var("windir")).unwrap_or_else(|| format!(r"{drive}\Windows")),
            program_files: var("ProgramFiles").unwrap_or_else(|| format!(r"{drive}\Program Files")),
            program_files_x86: var("ProgramFiles(x86)").unwrap_or_else(|| format!(r"{drive}\Program Files (x86)")),
            users_root: format!(r"{drive}\Users"),
            quarantine_root: data_dirs::quarantine_root().to_string_lossy().into_owned(),
        }
    }

    /// A fixed set of places, so tests do not depend on this machine.
    pub fn for_tests() -> PathGuard {
        PathGuard {
            system_root: r"C:\Windows".into(),
            program_files: r"C:\Program Files".into(),
            program_files_x86: r"C:\Program Files (x86)".into(),
            users_root: r"C:\Users".into(),
            quarantine_root: r"C:\Users\jim\AppData\Local\Prune\quarantine".into(),
        }
    }

    /// Deep Clean's delete guard (`deleteRefusal`): the same guard with the
    /// Windows and Program Files roots left out, because Windows' own Temp,
    /// Prefetch and logs and program caches are ordinary Deep Clean targets and
    /// sit under them. The rule set is curated; this is only the backstop against
    /// a rule that matches too much. A blank root is never matched.
    pub fn without_windows_and_program_files(&self) -> PathGuard {
        PathGuard {
            system_root: String::new(),
            program_files: String::new(),
            program_files_x86: String::new(),
            ..self.clone()
        }
    }

    /// Why this path is protected, or `None` when it is not. A reason, not a
    /// boolean, because the screen has to say it: "That cannot be deleted" with no
    /// explanation reads as the app being broken; "Windows itself" reads as the
    /// app being careful.
    pub fn reason(&self, path: &str) -> Option<&'static str> {
        let raw = path.trim();
        if raw.is_empty() {
            return Some("That is not a path.");
        }
        if raw.contains("..") {
            return Some("Paths that climb out of themselves are refused.");
        }
        // Absolute, and either a drive letter or a UNC share. Anything else is
        // relative to a working folder this process should never rely on.
        if !(has_drive_and_separator(raw) || is_unc(raw)) {
            return Some("Only a full path can be removed.");
        }
        let n = normalize(raw);
        if n.len() == 2 && n.as_bytes()[1] == b':' && n.as_bytes()[0].is_ascii_alphabetic() {
            return Some("That is a whole drive.");
        }
        if is_at_or_under(raw, &self.system_root) {
            return Some("That is Windows itself.");
        }
        if is_at_or_under(raw, &self.program_files) || is_at_or_under(raw, &self.program_files_x86) {
            return Some("Installed programs are removed by uninstalling them, not by deleting their folder.");
        }
        // Ordered most-specific-first, because the reason is shown and several of
        // these overlap: the Quarantine lives inside the user profile, so an
        // ancestor check placed above these two answered "C:\Users" with "that
        // holds Prune's own quarantine": true, and not the fact anybody needed.
        if !self.users_root.is_empty() && n == normalize(&self.users_root) {
            return Some("That is every user account on this machine.");
        }
        if is_immediate_child_of(raw, &self.users_root) {
            return Some("That is a whole user profile.");
        }
        // The Quarantine, and anything containing it: moving it into itself, or
        // deleting the folder that holds every undo the app has.
        if is_at_or_under(raw, &self.quarantine_root) || is_at_or_under(&self.quarantine_root, raw) {
            return Some("That holds Prune's own quarantine.");
        }
        None
    }
}
