//! Reading paths out of the command lines installers write into the
//! registry, and the health check built on them (`uninstallerPath.js`,
//! `iconSource.js`, `programHealth.js`, the folder rules of `installSize.js`).
//! Pure string work: nothing here touches the disk except through the
//! `exists` argument.

use super::model::{Health, Program};

/// The executable of an `UninstallString`, and whether it is an MSI entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uninstaller {
    pub executable: Option<String>,
    pub is_msi: bool,
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `(^|[\\/])msiexec(\.exe)?\b`, case-insensitive, anywhere in `text`.
/// The boundary keeps a program merely named "msiexecutor" from matching.
pub fn mentions_msiexec(text: &str) -> bool {
    let lower = text.to_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find("msiexec") {
        let start = from + at;
        let end = start + "msiexec".len();
        let before_ok = start == 0 || matches!(lower[..start].chars().next_back(), Some('\\' | '/'));
        let after_ok = !lower[end..].chars().next().is_some_and(is_word);
        if before_ok && after_ok {
            return true;
        }
        from = end;
    }
    false
}

/// Pulls the executable out of an `UninstallString`. Quoted, or unquoted
/// and cut at the first ` /` or ` -` token (Windows itself tries ever longer
/// prefixes; a space before a switch is the better signal than any space).
pub fn parse_uninstaller_path(uninstall_string: &str) -> Uninstaller {
    let trimmed = uninstall_string.trim();
    if trimmed.is_empty() {
        return Uninstaller { executable: None, is_msi: false };
    }
    let executable = if let Some(rest) = trimmed.strip_prefix('"') {
        rest.split('"').next().unwrap_or("").to_owned()
    } else {
        let chars: Vec<(usize, char)> = trimmed.char_indices().collect();
        let cut = chars.windows(2).find(|w| w[0].1.is_whitespace() && matches!(w[1].1, '/' | '-')).map(|w| w[0].0);
        cut.map_or(trimmed, |i| &trimmed[..i]).to_owned()
    };
    let executable = executable.trim().to_owned();
    let is_msi = mentions_msiexec(&executable);
    Uninstaller { executable: (!executable.is_empty()).then_some(executable), is_msi }
}

/// `C:\x` or `\\server\share`: a path to look for, not a command Windows
/// resolves through PATH (`winget uninstall`, `rundll32.exe ...`).
pub fn is_absolute_path(executable: &str) -> bool {
    let b = executable.as_bytes();
    (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/'))
        || executable.starts_with("\\\\")
}

/// Lowercase, one separator style, no trailing separator.
pub fn norm_path(path: &str) -> String {
    path.replace('/', "\\").trim_end_matches('\\').to_lowercase()
}

/// `child` is `parent` or inside it. The separator in the comparison is the
/// point: "C:\App" must not swallow "C:\AppData".
pub fn is_inside(child: &str, parent: &str) -> bool {
    let (c, p) = (norm_path(child), norm_path(parent));
    c == p || c.starts_with(&format!("{p}\\"))
}

pub fn is_strictly_inside(child: &str, parent: &str) -> bool {
    norm_path(child) != norm_path(parent) && is_inside(child, parent)
}

/// A DisplayIcon value: the file and which icon in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IconSource {
    pub path: String,
    pub index: i32,
}

/// Splits a `DisplayIcon` into file and index. The index is only a comma
/// plus digits at the very END: a comma is legal inside a Windows path.
pub fn parse_icon_source(display_icon: &str) -> Option<IconSource> {
    let mut value = display_icon.trim();
    if value.is_empty() {
        return None;
    }
    let mut index = 0;
    if let Some(comma) = value.rfind(',') {
        let tail = value[comma + 1..].trim();
        let digits = tail.strip_prefix('-').unwrap_or(tail);
        if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
            index = tail.parse().unwrap_or(0);
            value = &value[..comma];
        }
    }
    let path = value.trim().trim_matches('"').trim();
    (!path.is_empty()).then(|| IconSource { path: path.to_owned(), index })
}

/// What the vendor registered. Always the first choice.
pub fn icon_source_for(program: &Program) -> Option<IconSource> {
    program.display_icon.as_deref().and_then(parse_icon_source)
}

/// The uninstaller as an icon source: LAST resort. Refuses msiexec (every
/// MSI program would get the same Installer glyph) and PATH-resolved commands.
pub fn icon_source_from_uninstaller(program: &Program) -> Option<IconSource> {
    let u = parse_uninstaller_path(program.uninstall_string.as_deref()?);
    let executable = u.executable?;
    (!u.is_msi && is_absolute_path(&executable)).then_some(IconSource { path: executable, index: 0 })
}

/// An InstallLocation: quotes, a trailing separator or "" all mean the same
/// directory for existence purposes.
fn clean_location(raw: Option<&str>) -> Option<String> {
    let cleaned = raw?.trim().trim_matches('"').trim_end_matches(['\\', '/']).to_owned();
    (!cleaned.is_empty()).then_some(cleaned)
}

/// Whether an entry can still uninstall itself (`assessProgramHealth`).
/// Conservative: `orphaned` only on positive evidence that something is
/// gone. Where the question has no honest answer the field is `None`.
pub fn assess_health(program: &Program, exists: &dyn Fn(&str) -> bool) -> Health {
    let u = parse_uninstaller_path(program.uninstall_string.as_deref().unwrap_or(""));
    let checkable = u.executable.as_deref().filter(|e| !u.is_msi && is_absolute_path(e));
    let uninstaller_missing = checkable.map(|e| !exists(e));
    let location = clean_location(program.install_location.as_deref());
    let install_location_missing = location.as_deref().map(|l| !exists(l));
    let orphan =
        |reason: String| Health { orphaned: true, uninstaller_missing, install_location_missing, reason: Some(reason) };

    let Some(executable) = &u.executable else {
        return orphan("No uninstall command is registered for this program.".to_owned());
    };
    if uninstaller_missing == Some(true) {
        return orphan(format!("Its uninstaller is missing ({executable})."));
    }
    if u.is_msi && install_location_missing == Some(true) {
        return orphan(format!("Its install folder is missing ({}).", location.unwrap_or_default()));
    }
    Health { orphaned: false, uninstaller_missing, install_location_missing, reason: None }
}

/// Folders that are never one program's install directory.
fn is_shared_folder(clean: &str) -> bool {
    let n = norm_path(clean);
    let rest = n.get(1..).filter(|r| r.starts_with(':')).map(|r| &r[1..]);
    let Some(rest) = rest else { return false };
    let under = |name: &str| rest == format!("\\{name}") || rest.starts_with(&format!("\\{name}\\"));
    under("windows")
        || under("program files\\common files")
        || under("program files (x86)\\common files")
        || under("programdata")
}

/// A folder deep enough to be one program's own: "C:" or "C:\Program Files"
/// is a container.
fn is_safe_folder(folder: &str) -> bool {
    let clean = folder.trim_end_matches(['\\', '/']);
    if is_shared_folder(clean) {
        return false;
    }
    clean.split(['\\', '/']).filter(|s| !s.is_empty()).count() >= 3
}

/// The folder to measure for a program, or `None` when there is no safe one:
/// InstallLocation, else the folder its uninstaller lives in (`sizeSourceFor`).
pub fn size_source_for(program: &Program) -> Option<String> {
    let location = program.install_location.as_deref().map(str::trim).unwrap_or("");
    if !location.is_empty() {
        return is_safe_folder(location).then(|| location.trim_end_matches(['\\', '/']).to_owned());
    }
    let u = parse_uninstaller_path(program.uninstall_string.as_deref()?);
    let executable = u.executable?;
    if u.is_msi || !is_absolute_path(&executable) || executable.starts_with("\\\\") {
        return None;
    }
    let folder = executable.rsplit_once(['\\', '/']).map(|(dir, _)| dir.to_owned())?;
    is_safe_folder(&folder).then_some(folder)
}

/// The MSI product code in an msiexec uninstall string, upper-cased.
pub fn product_code_from(uninstall_string: &str) -> Option<String> {
    if !mentions_msiexec(uninstall_string) {
        return None;
    }
    let bytes = uninstall_string.as_bytes();
    let shape = [8, 4, 4, 4, 12];
    for start in (0..bytes.len()).filter(|&i| bytes[i] == b'{') {
        let mut at = start + 1;
        let mut ok = true;
        for (n, len) in shape.iter().enumerate() {
            if n > 0 {
                if bytes.get(at) != Some(&b'-') {
                    ok = false;
                    break;
                }
                at += 1;
            }
            if !(at + len <= bytes.len() && bytes[at..at + len].iter().all(u8::is_ascii_hexdigit)) {
                ok = false;
                break;
            }
            at += len;
        }
        if ok && bytes.get(at) == Some(&b'}') {
            return Some(uninstall_string[start..=at].to_ascii_uppercase());
        }
    }
    None
}

/// A product code in the form Windows Installer keys its registry by: the
/// first three groups reversed whole, the last two reversed in pairs.
/// `None` unless it is exactly a product code: the result is pasted into a
/// registry path.
pub fn pack_product_code(code: &str) -> Option<String> {
    let t = code.trim();
    let inner = t.strip_prefix('{')?.strip_suffix('}')?;
    let groups: Vec<&str> = inner.split('-').collect();
    let shape = [8, 4, 4, 4, 12];
    if groups.len() != 5
        || groups.iter().zip(shape).any(|(g, n)| g.len() != n || !g.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return None;
    }
    let up: Vec<String> = groups.iter().map(|g| g.to_ascii_uppercase()).collect();
    let rev = |s: &str| s.chars().rev().collect::<String>();
    let swap =
        |s: &str| s.as_bytes().chunks(2).map(|p| format!("{}{}", p[1] as char, p[0] as char)).collect::<String>();
    Some(format!("{}{}{}{}{}", rev(&up[0]), rev(&up[1]), rev(&up[2]), swap(&up[3]), swap(&up[4])))
}
