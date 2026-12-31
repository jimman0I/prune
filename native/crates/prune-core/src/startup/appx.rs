//! Store and Windows apps that start at sign-in, by the names Windows shows for them.

use super::model::{Raw, Source};
use crate::programs::store::friendly_store_name;

/// Where Windows keeps each installed package, with the name it shows for it.
#[cfg(windows)]
const PACKAGES: &str =
    r"SOFTWARE\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";

/// Whether an installed package (`Name_1.0_x64__maker`) is the one of a family
/// (`Name_maker`), and not a piece of it (`split.scale-150`) or its bundle (`~`).
pub fn is_of_family(package: &str, family: &str) -> bool {
    let (package, family) = (package.to_lowercase(), family.to_lowercase());
    let [name, _, _, part, by] = package.split('_').collect::<Vec<_>>()[..] else { return false };
    family.split_once('_') == Some((name, by)) && part != "~" && !part.starts_with("split.")
}

/// What to ask Windows for when a package names itself by one of its own texts
/// (`ms-resource:AppName`). `None` for a name that is written out.
pub fn text_reference(package: &str, declared: &str) -> Option<String> {
    let declared = declared.trim();
    if declared.starts_with("@{") {
        return Some(declared.to_owned());
    }
    let text = declared.strip_prefix("ms-resource:")?;
    let name = package.split('_').next().unwrap_or("");
    let text = match text.strip_prefix("//") {
        Some(whole) => whole.to_owned(),
        None if text.contains('/') => format!("{name}/{}", text.trim_start_matches('/')),
        None => format!("{name}/Resources/{text}"),
    };
    Some(format!("@{{{package}?ms-resource://{text}}}"))
}

#[cfg(windows)]
fn text_of(reference: &str) -> Option<String> {
    use windows::Win32::UI::Shell::SHLoadIndirectString;
    use windows::core::HSTRING;
    let mut text = [0u16; 512];
    // SAFETY: both strings outlive the call, and the buffer's length goes with it.
    unsafe { SHLoadIndirectString(&HSTRING::from(reference), &mut text, None) }.ok()?;
    let end = text.iter().position(|&c| c == 0).unwrap_or(text.len());
    let text = String::from_utf16_lossy(&text[..end]).trim().to_owned();
    (!text.is_empty()).then_some(text)
}

#[cfg(windows)]
pub fn entries() -> Vec<Raw> {
    use crate::winreg::{Key, Root, Value};
    let mut out = Vec::new();
    let Some(root) = Key::open(Root::CurrentUser, super::places::APPX_ROOT) else { return out };
    let packages = Key::open(Root::CurrentUser, PACKAGES);
    let installed = packages.as_ref().map(Key::subkey_names).unwrap_or_default();
    let shown = |family: &str| {
        let identity = family.split('_').next().unwrap_or("");
        let package = installed.iter().find(|p| is_of_family(p, family));
        let declared = package.and_then(|p| match packages.as_ref()?.open_sub(p)?.value("DisplayName")? {
            Value::Str(name) => Some(text_reference(p, &name).and_then(|r| text_of(&r)).unwrap_or(name)),
            _ => None,
        });
        friendly_store_name(&declared.unwrap_or_default(), identity).unwrap_or_default()
    };
    for family in root.subkey_names() {
        let Some(key) = root.open_sub(&family) else { continue };
        for task in key.subkey_names() {
            let Some(Value::Dword(state)) = key.open_sub(&task).and_then(|k| k.value("State")) else { continue };
            out.push(Raw {
                name: shown(&family),
                key: Some(format!(r"{family}\{task}")),
                location: "Windows app",
                source: Source::Appx,
                enabled: Some(super::change::app_is_on(state)),
                ..Raw::default()
            });
        }
    }
    out
}
