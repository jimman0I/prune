//! Prune in File Explorer's right-click menu (3.x `explorerMenu.js`): four verbs
//! under this account's classes. A key that is not Prune's is left alone until
//! the person turns the menu on, and never taken out.
use super::captions::{Captions, captions_for};
use super::{Done, Place, Refused, delete_key, is_prune, read, write};

pub const SHRED_FLAG: &str = "--shred";
pub const FIND_FLAG: &str = "--find-program";

struct Entry {
    /// Under `Software\Classes`.
    path: &'static str,
    flag: &'static str,
}

const ENTRIES: [Entry; 4] = [
    Entry { path: r"*\shell\PruneShred", flag: SHRED_FLAG },
    Entry { path: r"Directory\shell\PruneShred", flag: SHRED_FLAG },
    Entry { path: r"exefile\shell\PruneFindProgram", flag: FIND_FLAG },
    Entry { path: r"lnkfile\shell\PruneFindProgram", flag: FIND_FLAG },
];

pub fn command_for(exe: &str, flag: &str) -> String {
    format!("\"{exe}\" {flag} \"%1\"")
}

/// The program this command starts, if Prune wrote it for `flag`.
pub fn parse_command(data: &str, flag: &str) -> Option<String> {
    let (exe, rest) = data.trim().strip_prefix('"')?.split_once('"')?;
    let ours = rest == format!(" {flag} \"%1\"") && !exe.contains('%') && is_prune(exe);
    ours.then(|| exe.to_owned())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    NotInstalled,
    /// Explorer would read `%` or a quote in the folder's name as its own.
    UnsafePath,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    pub unsupported: Option<Reason>,
    pub enabled: bool,
    pub incomplete: bool,
    pub stale: bool,
    pub foreign: bool,
    pub captions: Captions,
}

fn unsupported(place: &Place) -> Option<Reason> {
    let unsafe_path =
        place.exe.chars().count() > 400 || place.exe.contains(['"', '%']) || { place.exe.chars().any(|c| c < ' ') };
    match () {
        () if !place.installed => Some(Reason::NotInstalled),
        () if unsafe_path => Some(Reason::UnsafePath),
        () => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Absent,
    /// Half of one: a verb with no command.
    Orphan,
    Foreign,
    /// Whether it names this copy, and says the words of this language.
    Ours {
        current: bool,
        worded: bool,
    },
}

fn key(place: &Place, entry: &Entry) -> String {
    place.key(&format!(r"Classes\{}", entry.path))
}

fn caption<'a>(entry: &Entry, captions: &'a Captions) -> &'a str {
    if entry.flag == SHRED_FLAG { &captions.shred } else { &captions.find }
}

fn inspect(place: &Place, entry: &Entry, captions: &Captions) -> State {
    let key = key(place, entry);
    if !crate::removal::regexe::key_has_value(&format!(r"HKCU\{key}"), None) {
        return State::Absent;
    }
    let Some(command) = read(&format!(r"{key}\command"), "") else { return State::Orphan };
    match parse_command(&command, entry.flag) {
        None => State::Foreign,
        Some(exe) => State::Ours {
            current: place.is_me(&exe),
            worded: read(&key, "").as_deref() == Some(caption(entry, captions)),
        },
    }
}

pub fn status(place: &Place, language: &str) -> Status {
    let captions = captions_for(language);
    let unsupported = unsupported(place);
    if unsupported.is_some() {
        return Status { unsupported, captions, ..Status::default() };
    }
    let found = ENTRIES.each_ref().map(|e| inspect(place, e, &captions));
    let ours = found.iter().filter(|s| matches!(s, State::Ours { .. })).count();
    Status {
        unsupported: None,
        enabled: ours > 0,
        incomplete: ours > 0 && ours < ENTRIES.len(),
        stale: found.iter().any(|s| matches!(s, State::Ours { current: false, .. })),
        foreign: found.contains(&State::Foreign),
        captions,
    }
}

fn put(place: &Place, entry: &Entry, captions: &Captions) -> Done {
    let key = key(place, entry);
    let icon = format!("\"{}\",0", place.exe);
    write(&key, &[("", caption(entry, captions)), ("Icon", &icon)])?;
    write(&format!(r"{key}\command"), &[("", &command_for(&place.exe, entry.flag))])
}

/// No keys and no values in it: nobody's any more.
#[cfg(windows)]
fn is_empty(key: &str) -> bool {
    use crate::winreg::{Key, Root};
    Key::open(Root::CurrentUser, key).is_some_and(|k| k.subkey_names().is_empty() && k.value_names().is_empty())
}

#[cfg(not(windows))]
fn is_empty(_: &str) -> bool {
    false
}

fn take_out(place: &Place, entry: &Entry) -> Done {
    let mut key = key(place, entry);
    delete_key(&key)?;
    // `shell` and the class above it, where Prune was the only one there.
    for _ in 0..2 {
        key.truncate(key.rfind('\\').unwrap_or(0));
        if !is_empty(&key) {
            break;
        }
        delete_key(&key)?;
    }
    Ok(())
}

pub fn set(place: &Place, enabled: bool, language: &str) -> Done<Status> {
    if unsupported(place).is_some() {
        return Err(Refused::Unsupported);
    }
    let captions = captions_for(language);
    if enabled {
        let mut made = Vec::new();
        for entry in &ENTRIES {
            let state = inspect(place, entry, &captions);
            if state == (State::Ours { current: true, worded: true }) {
                continue;
            }
            if !matches!(state, State::Ours { .. }) {
                made.push(entry);
            }
            if let Err(why) = put(place, entry, &captions) {
                // Half a menu is worse than none.
                for entry in made {
                    let _ = take_out(place, entry);
                }
                return Err(why);
            }
        }
    } else {
        for entry in &ENTRIES {
            if matches!(inspect(place, entry, &captions), State::Ours { .. } | State::Orphan) {
                take_out(place, entry)?;
            }
        }
    }
    Ok(status(place, language))
}

/// After Prune moved, or its language changed. `true` when an entry was rewritten.
pub fn repair(place: &Place, language: &str) -> Done<bool> {
    let captions = captions_for(language);
    let mut changed = false;
    for entry in ENTRIES.iter().filter(|_| unsupported(place).is_none()) {
        match inspect(place, entry, &captions) {
            State::Ours { current: true, worded: true } => {}
            State::Ours { .. } => {
                put(place, entry, &captions)?;
                changed = true;
            }
            _ => {}
        }
    }
    Ok(changed)
}
