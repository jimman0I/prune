//! The Dashboard in every state worth looking at, for the rendered screens and
//! the tests, reached through the app's own messages. Everything on it is made
//! up; the work the messages would start is dropped.
use std::sync::Arc;

use prune_core::clean::report::Run;
use prune_core::clean::schedule::Due;
use prune_core::health::{Disk, Smart, Verdict};
use prune_core::low_disk::LowDrive;
use prune_core::stats::Stats;
use prune_core::uninstall::elevate::Elevation;
use prune_core::windows_tools::TOOLS;

use super::state::{Entry, Look, Msg, Space, Volume};
use super::tools;
use crate::app::{App, Message};
use crate::applications::fixture::Fixture;
use crate::deep_clean::fixture as clean;
use crate::modal::{Modal, ModalMsg};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shot {
    /// Nothing has answered yet.
    Loading,
    /// All of it, and nothing measured under Deep Clean.
    Ready,
    /// Junk found, the drive's details open.
    Found,
    /// Short of space, a schedule missed, the drive not saying how worn it is.
    Trouble,
    Measuring,
    Confirm,
    Cleaning,
    Cleaned,
    Tools,
}

pub const SHOTS: [Shot; 9] = [
    Shot::Loading,
    Shot::Ready,
    Shot::Found,
    Shot::Trouble,
    Shot::Measuring,
    Shot::Confirm,
    Shot::Cleaning,
    Shot::Cleaned,
    Shot::Tools,
];

impl Shot {
    pub fn name(self) -> &'static str {
        match self {
            Shot::Loading => "loading",
            Shot::Ready => "ready",
            Shot::Found => "found",
            Shot::Trouble => "trouble",
            Shot::Measuring => "measuring",
            Shot::Confirm => "confirm",
            Shot::Cleaning => "cleaning",
            Shot::Cleaned => "cleaned",
            Shot::Tools => "tools",
        }
    }
}

const GB: u64 = 1 << 30;
const HOUR: u64 = 3_600_000;

pub fn now() -> u64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |d| d.as_millis() as u64)
}

fn run(ok: bool, moved_bytes: u64, freed_bytes: u64) -> Run {
    let at = now() - 26 * HOUR;
    Run {
        id: at,
        at,
        started_at: at,
        mode: "quarantine".into(),
        ok,
        rules_run: 12,
        rules_cleaned: 9,
        rules_failed: if ok { 0 } else { 2 },
        skipped_count: 0,
        moved_bytes,
        freed_bytes,
        errors: Vec::new(),
    }
}

pub fn look() -> Look {
    let entry = |name: &str, hours: u64, bytes| Entry {
        name: name.into(),
        at: Some(now() - hours * HOUR),
        bytes,
        freed: false,
    };
    Look {
        space: Some(Ok(Space { letter: 'C', free: 212 * GB, total: 931 * GB })),
        drives: vec![Volume {
            space: Space { letter: 'C', free: 212 * GB, total: 931 * GB },
            label: String::new(),
            disk: Some(0),
            system: true,
        }],
        freed: Stats { freed_bytes: 48 * GB, since: Some(1_760_000_000_000) },
        last_run: Some(run(true, 3 * GB, 0)),
        history: vec![
            entry("Old Printer Monitor", 2, Some(184 << 20)),
            entry("Game Launcher", 30, Some(2 * GB)),
            entry("A trial of something with a name that goes on for longer than most names do", 24 * 9, None),
        ],
        ..Look::default()
    }
}

pub fn disk() -> Disk {
    Disk {
        id: "0".into(),
        model: "Example NVMe 1TB".into(),
        media: Some("SSD".into()),
        bus: Some("NVMe".into()),
        size_bytes: Some(1_000_204_886_016),
        verdict: Some(Verdict::Healthy),
        life_left: Some(96),
        temperature_c: Some(41),
        power_on_hours: Some(7_412),
        read_errors: Some(0),
        write_errors: Some(0),
        smart: Some(Smart {
            temperature_c: Some(41),
            available_spare_percent: 100,
            percentage_used: 4,
            bytes_read: 61_300_000_000_000,
            bytes_written: 38_900_000_000_000,
            power_cycles: 1_204,
            power_on_hours: 7_412,
            unsafe_shutdowns: 37,
            media_errors: 0,
            error_log_entries: 12,
        }),
    }
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::Dashboard(msg));
}

pub fn show(app: &mut App, shot: Shot) {
    if shot == Shot::Loading {
        return;
    }
    app.load_applications_fixture(Fixture::Loaded);
    if shot == Shot::Trouble {
        let short = LowDrive { drive: "C:".into(), free_bytes: 38 * GB, total_bytes: 931 * GB, percent_free: 4 };
        send(
            app,
            Msg::Looked(Arc::new(Look {
                space: Some(Ok(Space { letter: 'C', free: 38 * GB, total: 931 * GB })),
                low: vec![short],
                due: Some(Due { due: true, missed: 3, ..Due::default() }),
                last_run: Some(run(false, 0, GB)),
                ..Look::default()
            })),
        );
        let quiet = Disk { life_left: None, smart: None, read_errors: Some(12), ..disk() };
        send(app, Msg::Health(Ok(vec![quiet])));
        send(app, Msg::DriveDetails);
        send(app, Msg::Wear(Err(Elevation::Cancelled)));
        return;
    }
    send(app, Msg::Looked(Arc::new(look())));
    send(app, Msg::Health(Ok(vec![disk()])));
    match shot {
        Shot::Ready => clean::list(app),
        Shot::Tools => {
            send(app, Msg::OpenTools);
            let Some(Modal::Tools(dialog)) = app.modal() else { return };
            let number = dialog.number;
            let refused = Err(Elevation::Failed("The system cannot find the file specified.".into()));
            for msg in [
                tools::Msg::Listed(number, Ok(TOOLS.to_vec())),
                tools::Msg::Start("sfc"),
                tools::Msg::Started(number, "sfc", refused),
            ] {
                let _ = app.update(Message::Modal(ModalMsg::Tools(msg)));
            }
        }
        _ => {
            clean::list(app);
            send(app, Msg::Begin);
            clean::scan(app, shot == Shot::Measuring, false);
            if shot == Shot::Found {
                send(app, Msg::Cancel);
                send(app, Msg::DriveDetails);
            }
            if matches!(shot, Shot::Cleaning | Shot::Cleaned) {
                send(app, Msg::Confirm);
                let plan = app.deep_clean().plan();
                let rows = app.deep_clean().rows().filter(|r| plan.ids.contains(&r.rule.id));
                let ticked: Vec<(String, u64)> = rows.map(|r| (r.rule.id.clone(), r.size().unwrap_or(0))).collect();
                clean::clean(app, &ticked, shot == Shot::Cleaning, false);
            }
        }
    }
}
