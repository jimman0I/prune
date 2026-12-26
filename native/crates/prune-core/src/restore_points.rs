//! System Restore's points and the space they and the shadow copies take.
//! Windows tells and deletes these only for an administrator, so both happen
//! in the elevated copy of Prune, and a deletion cannot be undone.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::uninstall::restore_point::cim_seconds;
use crate::wmi::{self, Cell};

const BUDGET: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    /// Windows' own number for it.
    pub sequence: u32,
    pub description: String,
    /// Seconds since 1970.
    pub created: Option<i64>,
}

/// What restore points and shadow copies take on one drive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Storage {
    /// Empty for a volume with no letter.
    pub drive: String,
    pub used: u64,
    pub allocated: u64,
    /// `None`: Windows was given no limit.
    pub max: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    /// Newest first.
    pub points: Vec<Point>,
    pub storage: Vec<Storage>,
    /// Those that were to be deleted and still stand.
    pub failed: Vec<u32>,
}

/// Rows of `SequenceNumber, Description, CreationTime`.
pub fn points_from(rows: &[Vec<Cell>]) -> Vec<Point> {
    let mut points: Vec<Point> = rows
        .iter()
        .filter_map(|row| {
            Some(Point {
                sequence: u32::try_from(row.first()?.number()?).ok()?,
                description: row.get(1).and_then(Cell::text).unwrap_or_default().to_owned(),
                created: row.get(2).and_then(Cell::text).and_then(cim_seconds),
            })
        })
        .collect();
    points.sort_by_key(|p| std::cmp::Reverse(p.sequence));
    points
}

/// The `Volume{...}` part of a volume's name, however it is written.
fn volume(name: &str) -> Option<&str> {
    let from = name.find("Volume{")?;
    let len = name[from..].find('}')? + 1;
    Some(&name[from..from + len])
}

/// Rows of `Volume, UsedSpace, AllocatedSpace, MaxSpace`, and of the volumes'
/// `DeviceID, DriveLetter`.
pub fn storage_from(rows: &[Vec<Cell>], volumes: &[Vec<Cell>]) -> Vec<Storage> {
    rows.iter()
        .filter_map(|row| {
            let id = volume(row.first()?.text()?)?;
            let letter = volumes
                .iter()
                .find(|v| v.first().and_then(Cell::text).and_then(volume) == Some(id))
                .and_then(|v| v.get(1)?.text());
            let number = |i: usize| row.get(i).and_then(Cell::number);
            Some(Storage {
                drive: letter.unwrap_or_default().to_owned(),
                used: number(1)?,
                allocated: number(2)?,
                max: number(3).filter(|max| *max != u64::MAX),
            })
        })
        .collect()
}

/// Deletes those of `sequences` that are in `points`; returns the ones
/// `remove` would not (it answers with a Windows error code, 0 for done).
pub fn delete_with(sequences: &[u32], points: &[Point], remove: &dyn Fn(u32) -> u32) -> Vec<u32> {
    let there = |n: &u32| points.iter().any(|p| p.sequence == *n);
    sequences.iter().copied().filter(there).filter(|n| remove(*n) != 0).collect()
}

fn read_points() -> Result<Vec<Point>, String> {
    let rows = wmi::query(
        r"ROOT\DEFAULT",
        "SELECT SequenceNumber, Description, CreationTime FROM SystemRestore",
        &["SequenceNumber", "Description", "CreationTime"],
        BUDGET,
    );
    Ok(points_from(&rows.ok_or("Windows would not list the restore points.")?))
}

/// No space to report is not a failure: a PC with protection off has none.
fn read_storage() -> Vec<Storage> {
    let ask = |query: &str, properties: &[&str]| wmi::query(r"ROOT\CIMV2", query, properties, BUDGET);
    let rows = ask(
        "SELECT Volume, UsedSpace, AllocatedSpace, MaxSpace FROM Win32_ShadowStorage",
        &["Volume", "UsedSpace", "AllocatedSpace", "MaxSpace"],
    );
    let volumes = ask("SELECT DeviceID, DriveLetter FROM Win32_Volume", &["DeviceID", "DriveLetter"]);
    storage_from(&rows.unwrap_or_default(), &volumes.unwrap_or_default())
}

/// `SRRemoveRestorePoint`, loaded from System32 by name: linked the ordinary
/// way, `srclient.dll` would be looked for in Prune's own folder first, and
/// Prune runs this with administrator rights from a folder the person can
/// write to.
#[cfg(windows)]
fn remove(sequence: u32) -> u32 {
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
    use windows::core::{PCSTR, PCWSTR};

    type Remove = unsafe extern "system" fn(u32) -> u32;
    /// ERROR_PROC_NOT_FOUND.
    const MISSING: u32 = 127;

    let Some(dll) = crate::system::system_directory().map(|d| d.join("srclient.dll")) else { return MISSING };
    let mut path: Vec<u16> = dll.as_os_str().to_string_lossy().encode_utf16().collect();
    path.push(0);
    // SAFETY: the symbol has this documented signature; the module stays
    // loaded for the life of the process.
    unsafe {
        let Ok(module) = LoadLibraryExW(PCWSTR(path.as_ptr()), None, LOAD_LIBRARY_SEARCH_SYSTEM32) else {
            return MISSING;
        };
        let Some(address) = GetProcAddress(module, PCSTR(c"SRRemoveRestorePoint".as_ptr().cast())) else {
            return MISSING;
        };
        let call: Remove = std::mem::transmute(address);
        call(sequence)
    }
}

#[cfg(not(windows))]
fn remove(_: u32) -> u32 {
    1
}

/// Deletes `delete`, then says what there is. Needs administrator rights.
pub fn run(delete: &[u32]) -> Result<Answer, String> {
    let failed = if delete.is_empty() { Vec::new() } else { delete_with(delete, &read_points()?, &remove) };
    Ok(Answer { points: read_points()?, storage: read_storage(), failed })
}
