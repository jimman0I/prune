//! What the exclusion box in Settings makes of a line (3.x `exclusionInput.js`):
//! a file type, a registry key or a folder.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Exclusion {
    /// `.iso`, in lower case.
    Extension(String),
    Folder(String),
    Registry(String),
}

impl Exclusion {
    /// The list in the settings it goes into.
    pub fn key(&self) -> &'static str {
        match self {
            Exclusion::Extension(_) => EXTENSIONS,
            Exclusion::Folder(_) => FOLDERS,
            Exclusion::Registry(_) => REGISTRY,
        }
    }

    pub fn value(&self) -> &str {
        match self {
            Exclusion::Extension(v) | Exclusion::Folder(v) | Exclusion::Registry(v) => v,
        }
    }
}

pub const FOLDERS: &str = "excludeFolders";
pub const EXTENSIONS: &str = "excludeExtensions";
pub const REGISTRY: &str = "excludeRegistryKeys";

const HIVES: [&str; 10] = [
    "HKLM",
    "HKCU",
    "HKCR",
    "HKU",
    "HKCC",
    "HKEY_LOCAL_MACHINE",
    "HKEY_CURRENT_USER",
    "HKEY_CLASSES_ROOT",
    "HKEY_USERS",
    "HKEY_CURRENT_CONFIG",
];

fn extension(text: &str) -> Option<&str> {
    let body = text.strip_prefix('*').unwrap_or(text).strip_prefix('.')?;
    Some(body)
}

fn is_extension(body: &str) -> bool {
    (1..=16).contains(&body.len())
        && body.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        && body.as_bytes()[0].is_ascii_alphanumeric()
}

/// The key as Prune writes it, or `None` when this names no hive.
fn registry(text: &str) -> Option<String> {
    let end = text.find(['\\', '/']).unwrap_or(text.len());
    let (hive, below) = text.split_at(end);
    let hive = hive.strip_suffix(':').unwrap_or(hive);
    if !HIVES.iter().any(|h| h.eq_ignore_ascii_case(hive)) {
        return None;
    }
    let below = below.split(['\\', '/']).filter(|p| !p.is_empty());
    Some(std::iter::once(hive).chain(below).collect::<Vec<_>>().join("\\"))
}

/// `None` for anything that is none of the three, and for a whole hive.
pub fn classify(raw: &str) -> Option<Exclusion> {
    let text = raw.trim();
    if let Some(body) = extension(text) {
        return is_extension(body).then(|| Exclusion::Extension(format!(".{}", body.to_ascii_lowercase())));
    }
    if let Some(key) = registry(text) {
        return key.contains('\\').then_some(Exclusion::Registry(key));
    }
    let on_a_drive = text.len() > 1 && text.as_bytes()[0].is_ascii_alphabetic() && text.as_bytes()[1] == b':';
    (text.contains(['\\', '/']) || on_a_drive).then(|| Exclusion::Folder(text.to_owned()))
}

/// A limit as typed (3.x `positiveOrOff`): nothing, 0 and what is no number mean
/// there is none.
pub fn positive_or_off(raw: &str) -> Option<f64> {
    raw.trim().replace(',', ".").parse::<f64>().ok().filter(|n| n.is_finite() && *n > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_a_file_type_a_registry_key_or_a_folder() {
        let is = |raw: &str| classify(raw);
        for raw in ["*.ISO", ".iso", " *.iso "] {
            assert_eq!(is(raw), Some(Exclusion::Extension(".iso".into())), "{raw}");
        }
        for (raw, key) in [
            (r"HKCU\Software\Vendor", r"HKCU\Software\Vendor"),
            (r"hklm:\\Software//Vendor\", r"hklm\Software\Vendor"),
            ("HKEY_CURRENT_USER/Software", r"HKEY_CURRENT_USER\Software"),
        ] {
            assert_eq!(is(raw), Some(Exclusion::Registry(key.into())), "{raw}");
        }
        for raw in [r"D:\Games", "D:", r"\\server\share", r"HKCUX\Software"] {
            assert!(matches!(is(raw), Some(Exclusion::Folder(_))), "{raw}");
        }
        for raw in ["", "  ", "games", "*.", "*.*", ".a.b", "HKLM", r"HKLM:\", "*.averyveryverylongone"] {
            assert_eq!(is(raw), None, "{raw}");
        }
    }

    #[test]
    fn a_limit_that_is_not_a_positive_number_is_no_limit() {
        assert_eq!(positive_or_off("30"), Some(30.0));
        assert_eq!(positive_or_off("2.5"), Some(2.5));
        assert_eq!(positive_or_off("2,5"), Some(2.5));
        for off in ["", " ", "0", "-3", "abc", "inf", "NaN"] {
            assert_eq!(positive_or_off(off), None, "{off}");
        }
    }
}
