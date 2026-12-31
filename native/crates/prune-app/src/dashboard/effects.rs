//! What the Dashboard reads, each on a thread of its own.
use std::path::Path;
use std::sync::Arc;

use iced::Task;
use prune_core::clean::local_drives::{disk_number, drive_of, drive_space, list_local_drives};
use prune_core::clean::report;
use prune_core::clean::schedule::{LocalZone, due_run, schedule_of};
use prune_core::data_dirs::history_file;
use prune_core::settings::Settings;
use prune_core::uninstall::elevate::Elevation;
use prune_core::{health, history, low_disk, stats};
use serde_json::Value;

use super::state::{Entry, Look, Msg, RECENT, Space, Volume};
use crate::disk_map::effects::answered;
use crate::modal::PANICKED;

/// Windows' own drive.
pub fn system_letter() -> char {
    let set = std::env::var("SystemDrive").unwrap_or_default();
    drive_of(Path::new(&set)).chars().next().unwrap_or('C')
}

fn space() -> Result<Space, String> {
    let letter = system_letter();
    let (free, total) = drive_space(Path::new(&format!("{letter}:\\"))).map_err(|e| e.to_string())?;
    Ok(Space { letter, free, total })
}

/// The drives to choose between: the fixed ones, not memory sticks.
fn drives() -> Vec<Volume> {
    let fixed = list_local_drives().into_iter().filter(|d| !d.removable);
    fixed
        .filter_map(|d| {
            let letter = d.disk.drive.chars().next()?;
            let space = Space { letter, free: d.disk.free_bytes, total: d.disk.total_bytes };
            Some(Volume { space, label: d.disk.label, disk: disk_number(letter), system: d.system })
        })
        .collect()
}

pub fn entry(line: &Value) -> Entry {
    Entry {
        name: line["programName"].as_str().unwrap_or_default().to_owned(),
        at: line["timestamp"].as_u64(),
        bytes: line["sizeBytes"].as_u64(),
        freed: line["destination"] == "permanent",
    }
}

pub fn look(settings: &Settings, now_ms: u64) -> Task<Msg> {
    let automation = settings.rest.get("automation").cloned();
    let percent = low_disk::percent(settings.rest.get("lowDiskWarning"));
    let read = move || {
        let schedule = schedule_of(automation.as_ref());
        let last = automation.as_ref().and_then(|a| a["lastRunAt"].as_f64()).map(|n| n as i64);
        let now = i64::try_from(now_ms).unwrap_or(i64::MAX);
        Look {
            space: Some(space()),
            drives: drives(),
            low: low_disk::find(percent),
            due: schedule.map(|s| due_run(Some(&s), last, now, &LocalZone)),
            freed: stats::read(),
            last_run: report::latest_run(),
            history: history::recent_in(&history_file(), RECENT).iter().map(entry).collect(),
        }
    };
    answered(read, || Look { space: Some(Err(PANICKED.into())), ..Look::default() }).map(|l| Msg::Looked(Arc::new(l)))
}

pub fn read_health() -> Task<Msg> {
    let read = || health::read().ok_or_else(|| "Windows did not answer.".to_owned());
    answered(read, || Err(PANICKED.into())).map(Msg::Health)
}

pub fn read_wear() -> Task<Msg> {
    answered(health::read_as_admin, || Err(Elevation::Failed(PANICKED.into()))).map(Msg::Wear)
}
