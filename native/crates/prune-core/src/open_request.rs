//! What File Explorer's right-click menu asks of Prune, and starting out of the
//! way (3.x `electron/explorerRequests.cjs`, `startMinimized.cjs`). A command
//! line is written by whoever starts the program, so it only ever shows a
//! dialog, and only for a plain path on a drive.
use crate::integration::explorer_menu::{FIND_FLAG, SHRED_FLAG};
use crate::integration::start_with_windows::MINIMIZED_FLAG;
use crate::programs::find::is_drive_path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenRequest {
    /// Show the Shred tool with this file or folder in it.
    Shred(String),
    /// Look up the program this file belongs to.
    Find(String),
}

/// The one request in a command line; `args[0]` is the program. Two of them, a
/// missing path or one that is not a drive path is no request.
pub fn parse(args: &[String]) -> Option<OpenRequest> {
    let mut found = Vec::new();
    let mut rest = args.iter().skip(1);
    while let Some(arg) = rest.next() {
        let (flag, joined) = arg.split_once('=').map_or((arg.as_str(), false), |(flag, _)| (flag, true));
        if flag == SHRED_FLAG || flag == FIND_FLAG {
            // The value belongs to the flag, whatever it looks like.
            found.push((flag, if joined { None } else { rest.next() }));
        }
    }
    let [(flag, Some(path))] = found[..] else { return None };
    let path = Some(path.clone()).filter(|p| is_drive_path(p))?;
    Some(if flag == SHRED_FLAG { OpenRequest::Shred(path) } else { OpenRequest::Find(path) })
}

/// Whether this start was asked to stay out of the way.
pub fn starts_minimized(args: &[String]) -> bool {
    args.iter().skip(1).any(|a| a == MINIMIZED_FLAG)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StartMode {
    #[default]
    Normal,
    Taskbar,
    Tray,
}

pub fn start_mode(args: &[String], minimize_to_tray: bool) -> StartMode {
    match starts_minimized(args) && parse(args).is_none() {
        false => StartMode::Normal,
        true if minimize_to_tray => StartMode::Tray,
        true => StartMode::Taskbar,
    }
}
