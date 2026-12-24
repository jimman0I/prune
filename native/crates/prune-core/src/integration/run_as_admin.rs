//! "Always run as administrator" (3.x `runAsAdmin.js`): Windows' own
//! compatibility flag for this copy of Prune, beside any other flag it carries.
use super::{Done, Place, RUN, Refused, approved, delete_value, read, write};

const LAYERS: &str = r"Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers";
const TOKEN: &str = "RUNASADMIN";

/// The flags, and whether Windows' leading `~` was there.
fn parse(data: &str) -> (bool, Vec<&str>) {
    let mut parts: Vec<&str> = data.split_whitespace().collect();
    let tilde = parts.first() == Some(&"~");
    if tilde {
        parts.remove(0);
    }
    (tilde, parts)
}

fn compose(tilde: bool, flags: Vec<&str>) -> String {
    tilde.then_some("~").into_iter().chain(flags).collect::<Vec<_>>().join(" ")
}

pub fn has_token(data: &str) -> bool {
    parse(data).1.iter().any(|t| t.eq_ignore_ascii_case(TOKEN))
}

pub fn add_token(data: &str) -> String {
    let (tilde, mut flags) = parse(data);
    let mut found = false;
    // Once is enough, and where it already stood.
    flags.retain(|t| !t.eq_ignore_ascii_case(TOKEN) || !std::mem::replace(&mut found, true));
    if !found {
        flags.push(TOKEN);
    }
    compose(tilde || data.trim().is_empty(), flags)
}

/// Empty when nothing else was set.
pub fn remove_token(data: &str) -> String {
    let (tilde, mut flags) = parse(data);
    flags.retain(|t| !t.eq_ignore_ascii_case(TOKEN));
    if flags.is_empty() { String::new() } else { compose(tilde, flags) }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    pub supported: bool,
    pub enabled: bool,
    pub elevated_now: bool,
    pub starts_with_windows: bool,
}

fn flags(place: &Place) -> String {
    read(&place.key(LAYERS), &place.exe).unwrap_or_default()
}

/// Any sign-in entry that starts this copy and is switched on.
#[cfg(windows)]
fn starts_with_windows(place: &Place) -> bool {
    use crate::winreg::{Key, Root};
    let Some(run) = Key::open(Root::CurrentUser, &place.key(RUN)) else { return false };
    let me = place.exe.to_lowercase();
    let names = run.value_names();
    names.iter().any(|name| {
        run.string(name).is_some_and(|d| d.replace('"', "").to_lowercase().contains(&me)) && approved(place, name).0
    })
}

#[cfg(not(windows))]
fn starts_with_windows(place: &Place) -> bool {
    approved(place, RUN).1
}

pub fn status(place: &Place) -> Status {
    if !place.installed {
        return Status::default();
    }
    Status {
        supported: true,
        enabled: has_token(&flags(place)),
        elevated_now: crate::uninstall::elevate::is_elevated(),
        starts_with_windows: starts_with_windows(place),
    }
}

pub fn set(place: &Place, enabled: bool) -> Done<Status> {
    if !place.installed {
        return Err(Refused::Unsupported);
    }
    let now = flags(place);
    if has_token(&now) != enabled {
        let next = if enabled { add_token(&now) } else { remove_token(&now) };
        if next.is_empty() {
            delete_value(&place.key(LAYERS), &place.exe)?;
        } else {
            write(&place.key(LAYERS), &[(&place.exe, &next)])?;
        }
    }
    Ok(status(place))
}
