//! "Start Prune when I sign in to Windows" (3.x `startWithWindows.js`): one value
//! in this account's `Run`, in the form 3.x wrote.
use super::{APPROVED_RUN, Done, Place, RUN, Refused, approved, delete_value, is_prune, read, run_as_admin, write};

pub const VALUE_NAME: &str = "Prune";
pub const MINIMIZED_FLAG: &str = "--start-minimized";

pub fn run_value(exe: &str, minimized: bool) -> String {
    if minimized { format!("\"{exe}\" {MINIMIZED_FLAG}") } else { format!("\"{exe}\"") }
}

/// The program and whether it starts minimized, if Prune wrote this.
pub fn parse_run_value(data: &str) -> Option<(String, bool)> {
    let (exe, rest) = data.trim().strip_prefix('"')?.split_once('"')?;
    let minimized = match rest {
        "" => false,
        _ if rest.strip_prefix(' ') == Some(MINIMIZED_FLAG) => true,
        _ => return None,
    };
    is_prune(exe).then(|| (exe.to_owned(), minimized))
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    pub supported: bool,
    pub enabled: bool,
    pub minimized: bool,
    /// The entry names another folder.
    pub stale: bool,
    /// An entry of the same name that Prune did not write.
    pub foreign: bool,
    /// Switched off in Task Manager.
    pub disabled_by_windows: bool,
    pub run_as_admin: bool,
}

struct Entry {
    /// What Prune wrote, if it did.
    ours: Option<(String, bool)>,
    present: bool,
    approved: bool,
    marked: bool,
}

fn inspect(place: &Place) -> Entry {
    let own = read(&place.key(RUN), VALUE_NAME);
    let (approved, marked) = approved(place, VALUE_NAME);
    Entry { ours: own.as_deref().and_then(parse_run_value), present: own.is_some(), approved, marked }
}

pub fn status(place: &Place) -> Status {
    if !place.installed {
        return Status::default();
    }
    let e = inspect(place);
    let ours = e.ours.is_some();
    Status {
        supported: true,
        enabled: ours && e.approved,
        minimized: e.ours.as_ref().is_some_and(|o| o.1),
        stale: e.ours.as_ref().is_some_and(|o| !place.is_me(&o.0)),
        foreign: e.present && !ours,
        disabled_by_windows: ours && !e.approved,
        run_as_admin: run_as_admin::status(place).enabled,
    }
}

fn put(place: &Place, minimized: bool) -> Done {
    write(&place.key(RUN), &[(VALUE_NAME, &run_value(&place.exe, minimized))])
}

/// Off takes out only what Prune wrote.
pub fn set(place: &Place, enabled: bool, minimized: bool) -> Done<Status> {
    if !place.installed {
        return Err(Refused::Unsupported);
    }
    let now = inspect(place);
    if enabled {
        if !now.ours.as_ref().is_some_and(|(exe, m)| place.is_me(exe) && *m == minimized) {
            put(place, minimized)?;
        }
        if !now.approved {
            delete_value(&place.key(APPROVED_RUN), VALUE_NAME)?;
        }
    } else if now.ours.is_some() {
        delete_value(&place.key(RUN), VALUE_NAME)?;
        if now.marked {
            delete_value(&place.key(APPROVED_RUN), VALUE_NAME)?;
        }
    }
    Ok(status(place))
}

/// After Prune moved to another folder. `true` when the entry was rewritten.
pub fn repair(place: &Place) -> Done<bool> {
    match inspect(place).ours.filter(|(exe, _)| place.installed && !place.is_me(exe)) {
        Some((_, minimized)) => put(place, minimized).map(|()| true),
        None => Ok(false),
    }
}
