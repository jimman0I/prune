//! Report a bug and What's new in the states worth seeing, with made-up words.
//! Nothing is opened, copied or saved.
use prune_core::bug_report::Info;
use prune_core::updates::Found;
use prune_core::whats_new::ENTRIES;

use crate::app::{App, Message};
use crate::bug_report::{BugReport, Msg};
use crate::modal::Modal;
use crate::whats_new::WhatsNew;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shot {
    ReportEmpty,
    ReportWritten,
    ReportFailed,
    ReportDiscard,
    ReportOpened,
    WhatsNew,
    Shortcuts,
    UpdateOffered,
    UpdateDownloading,
    UpdateReady,
    UpdateFailed,
}

pub const SHOTS: [Shot; 11] = [
    Shot::ReportEmpty,
    Shot::ReportWritten,
    Shot::ReportFailed,
    Shot::ReportDiscard,
    Shot::ReportOpened,
    Shot::WhatsNew,
    Shot::Shortcuts,
    Shot::UpdateOffered,
    Shot::UpdateDownloading,
    Shot::UpdateReady,
    Shot::UpdateFailed,
];

impl Shot {
    pub fn name(self) -> &'static str {
        match self {
            Shot::ReportEmpty => "report-empty",
            Shot::ReportWritten => "report-written",
            Shot::ReportFailed => "report-failed",
            Shot::ReportDiscard => "report-discard",
            Shot::ReportOpened => "report-opened",
            Shot::WhatsNew => "whats-new",
            Shot::Shortcuts => "shortcuts",
            Shot::UpdateOffered => "update-offered",
            Shot::UpdateDownloading => "update-downloading",
            Shot::UpdateReady => "update-ready",
            Shot::UpdateFailed => "update-failed",
        }
    }
}

pub fn info() -> Info {
    Info { version: "4.0.0".into(), windows: "Windows 11 (build 26100)".into(), arch: "x64".into() }
}

/// A report with something in it.
pub fn written(number: u64) -> BugReport {
    let mut d = BugReport::new(number, info(), Some(214));
    d.update(Msg::Title("Startup shows an entry twice".into()));
    d.update(Msg::Details(
        "I opened Startup and Kitchen Planner was there two times.\nI expected one.\nSwitching one off switched both."
            .into(),
    ));
    d
}

/// The dialog of a shot that has one.
pub fn modal(shot: Shot) -> Option<Modal> {
    let number = 1;
    let after = |msgs: Vec<Msg>| {
        let mut d = written(number);
        msgs.into_iter().for_each(|m| drop(d.update(m)));
        Modal::BugReport(Box::new(d))
    };
    Some(match shot {
        Shot::ReportEmpty => Modal::BugReport(Box::new(BugReport::new(number, info(), None))),
        Shot::ReportWritten => after(vec![]),
        Shot::ReportFailed => after(vec![Msg::Open, Msg::Opened(number, Err("rundll32.exe not found".into()))]),
        Shot::ReportDiscard => after(vec![Msg::Close]),
        Shot::ReportOpened => after(vec![Msg::Open, Msg::Opened(number, Ok(()))]),
        Shot::WhatsNew => Modal::WhatsNew(WhatsNew { entry: &ENTRIES[0], unasked: true }),
        Shot::Shortcuts => Modal::Shortcuts,
        Shot::UpdateOffered | Shot::UpdateDownloading | Shot::UpdateReady | Shot::UpdateFailed => return None,
    })
}

/// A newer Prune found by the daily check, up to where the shot is.
fn update(app: &mut App, shot: Shot) {
    use crate::settings::Msg as Set;
    use crate::update_button::Msg;
    app.set_installed(true);
    let _ = app.update(Message::Settings(Set::Set("updateCheck", true.into())));
    let _ =
        app.update(Message::Settings(Set::Checked(Ok(Found { latest: [4, 1, 0], newer: true, notes: Vec::new() }))));
    let mut send = |msg| drop(app.update(Message::Update(msg)));
    match shot {
        Shot::UpdateOffered | Shot::UpdateReady => {}
        Shot::UpdateDownloading => {
            send(Msg::Press);
            send(Msg::Progress(2, 42));
        }
        _ => {
            send(Msg::Press);
            send(Msg::Downloaded(2, true, Err("Couldn't reach GitHub: the server name could not be resolved".into())));
        }
    }
    if shot == Shot::UpdateReady {
        app.set_update_phase(crate::update_button::Phase::Ready);
    }
    if matches!(shot, Shot::UpdateOffered | Shot::UpdateReady) {
        let _ = app.update(Message::RailHover(true));
    }
}

pub fn show(app: &mut App, shot: Shot) {
    let _ = app.update(Message::Navigate(crate::screen::Screen::Dashboard));
    match modal(shot) {
        Some(modal) => app.show_modal(modal),
        None => update(app, shot),
    }
}
