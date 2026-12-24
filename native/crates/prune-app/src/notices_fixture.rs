//! Report a bug and What's new in the states worth seeing, with made-up words.
//! Nothing is opened, copied or saved.
use prune_core::bug_report::Info;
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
}

pub const SHOTS: [Shot; 6] = [
    Shot::ReportEmpty,
    Shot::ReportWritten,
    Shot::ReportFailed,
    Shot::ReportDiscard,
    Shot::ReportOpened,
    Shot::WhatsNew,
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

pub fn modal(shot: Shot) -> Modal {
    let number = 1;
    let after = |msgs: Vec<Msg>| {
        let mut d = written(number);
        msgs.into_iter().for_each(|m| drop(d.update(m)));
        Modal::BugReport(Box::new(d))
    };
    match shot {
        Shot::ReportEmpty => Modal::BugReport(Box::new(BugReport::new(number, info(), None))),
        Shot::ReportWritten => after(vec![]),
        Shot::ReportFailed => after(vec![Msg::Open, Msg::Opened(number, Err("rundll32.exe not found".into()))]),
        Shot::ReportDiscard => after(vec![Msg::Close]),
        Shot::ReportOpened => after(vec![Msg::Open, Msg::Opened(number, Ok(()))]),
        Shot::WhatsNew => Modal::WhatsNew(WhatsNew { entry: &ENTRIES[0], unasked: true }),
    }
}

pub fn show(app: &mut App, shot: Shot) {
    let _ = app.update(Message::Navigate(crate::screen::Screen::Dashboard));
    app.show_modal(modal(shot));
}
