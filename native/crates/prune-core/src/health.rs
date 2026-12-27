//! What the drives say about themselves (3.x `services/diskHealth.js`,
//! `services/nvmeSmart.js`, `lib/nvme/smartLog.js`, `lib/healthScore.js`).
//!
//! Three sources. The disks and Windows' own verdict on them come from the
//! Storage WMI classes `Get-PhysicalDisk` reads. The wear and error counters
//! (`Get-StorageReliabilityCounter`) take an administrator, and many drives
//! barely fill them in. An NVMe drive's SMART log is the drive speaking for
//! itself, and opening it for a query takes no rights at all, so where there is
//! one it is what counts.
//!
//! A figure a drive does not report is `None`, never 0: "0 hours powered on" is
//! a claim, and a wrong one.
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::uninstall::elevate::{ElevatedRequest, Elevation, run as elevated};
use crate::wmi::{Cell, query};

const STORAGE: &str = r"ROOT\Microsoft\Windows\Storage";
const BUDGET: Duration = Duration::from_secs(60);

/// The NVMe "SMART / Health Information" log page (0x02), the parts that are shown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Smart {
    pub temperature_c: Option<i32>,
    pub available_spare_percent: u8,
    /// The share of its rated endurance the drive thinks is spent. May pass 100.
    pub percentage_used: u8,
    pub bytes_read: u64,
    pub bytes_written: u64,
    pub power_cycles: u64,
    pub power_on_hours: u64,
    pub unsafe_shutdowns: u64,
    pub media_errors: u64,
    pub error_log_entries: u64,
}

impl Smart {
    /// `None` for anything shorter than the page's 512 bytes.
    pub fn parse(page: &[u8]) -> Option<Smart> {
        if page.len() < 512 {
            return None;
        }
        // The counters are 128 bits, little-endian; no drive passes the low 64.
        let counter = |at: usize| u64::from_le_bytes(page[at..at + 8].try_into().expect("eight bytes"));
        // One data unit is 1000 blocks of 512 bytes.
        let units = |at: usize| counter(at).saturating_mul(512_000);
        // Kelvin. A drive that says 0 is not at absolute zero: it does not say.
        let kelvin = i32::from(u16::from_le_bytes([page[1], page[2]]));
        Some(Smart {
            temperature_c: (kelvin > 0).then_some(kelvin - 273),
            available_spare_percent: page[3],
            percentage_used: page[5],
            bytes_read: units(32),
            bytes_written: units(48),
            power_cycles: counter(112),
            power_on_hours: counter(128),
            unsafe_shutdowns: counter(144),
            media_errors: counter(160),
            error_log_entries: counter(176),
        })
    }
}

/// What is left of a drive's rated life. The spec lets a drive say more than
/// 100% is spent.
pub fn life_left(wear_percent: u64) -> u8 {
    100u64.saturating_sub(wear_percent) as u8
}

/// Windows' own verdict on a drive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    Healthy,
    Warning,
    Unhealthy,
    Unknown,
}

impl Verdict {
    /// The word Windows and 3.x show for it.
    pub fn word(self) -> &'static str {
        match self {
            Verdict::Healthy => "Healthy",
            Verdict::Warning => "Warning",
            Verdict::Unhealthy => "Unhealthy",
            Verdict::Unknown => "Unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Disk {
    pub id: String,
    pub model: String,
    /// `SSD`, `HDD`; nothing where Windows does not know.
    pub media: Option<String>,
    /// `NVMe`, `SATA`, `USB`…
    pub bus: Option<String>,
    pub size_bytes: Option<u64>,
    pub verdict: Option<Verdict>,
    pub life_left: Option<u8>,
    pub temperature_c: Option<i32>,
    pub power_on_hours: Option<u64>,
    pub read_errors: Option<u64>,
    pub write_errors: Option<u64>,
    pub smart: Option<Smart>,
}

impl Disk {
    /// Errors a drive could not correct, wherever they were counted.
    pub fn errors(&self) -> bool {
        let smart = self.smart.as_ref().map_or(0, |s| s.media_errors);
        smart > 0 || self.read_errors.unwrap_or(0) > 0 || self.write_errors.unwrap_or(0) > 0
    }

    /// A hard disk, which has no rated life to use up.
    pub fn spins(&self) -> bool {
        self.media.as_deref() == Some("HDD")
    }

    /// The drive's own log over what Windows made of it.
    pub fn with_smart(mut self, smart: Smart) -> Disk {
        self.life_left = Some(life_left(smart.percentage_used.into()));
        self.temperature_c = smart.temperature_c.or(self.temperature_c);
        self.power_on_hours = Some(smart.power_on_hours);
        self.smart = Some(smart);
        self
    }

    /// Of 100: the life that is left, or Windows' verdict where no drive says.
    /// Errors that could not be corrected hold it to 40 at most.
    pub fn score(&self) -> Option<u8> {
        let of_verdict = || {
            self.verdict.map(|v| match v {
                Verdict::Healthy => 100,
                Verdict::Warning => 50,
                Verdict::Unhealthy | Verdict::Unknown => 0,
            })
        };
        let base = self.life_left.or_else(of_verdict)?;
        Some(if self.errors() { base.min(40) } else { base })
    }
}

/// How a score reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    Good,
    Caution,
    Problem,
}

pub fn band(score: u8) -> Band {
    match score {
        75.. => Band::Good,
        50.. => Band::Caution,
        _ => Band::Problem,
    }
}

fn media_word(code: u64) -> Option<&'static str> {
    // What `Get-PhysicalDisk` prints for each.
    match code {
        0 => Some("Unspecified"),
        3 => Some("HDD"),
        4 => Some("SSD"),
        5 => Some("SCM"),
        _ => None,
    }
}

fn bus_word(code: u64) -> Option<&'static str> {
    const WORDS: [&str; 20] = [
        "Unknown",
        "SCSI",
        "ATAPI",
        "ATA",
        "1394",
        "SSA",
        "Fibre Channel",
        "USB",
        "RAID",
        "iSCSI",
        "SAS",
        "SATA",
        "SD",
        "MMC",
        "MAX",
        "File Backed Virtual",
        "Storage Spaces",
        "NVMe",
        "SCM",
        "UFS",
    ];
    WORDS.get(usize::try_from(code).ok()?).copied()
}

fn verdict_of(code: u64) -> Verdict {
    match code {
        0 => Verdict::Healthy,
        1 => Verdict::Warning,
        2 => Verdict::Unhealthy,
        _ => Verdict::Unknown,
    }
}

const DISK_FIELDS: [&str; 6] = ["DeviceId", "FriendlyName", "MediaType", "BusType", "Size", "HealthStatus"];

pub fn disk_of(row: &[Cell]) -> Option<Disk> {
    let [id, model, media, bus, size, health] = row else { return None };
    Some(Disk {
        id: id.text()?.to_owned(),
        model: model.text().unwrap_or_default().trim().to_owned(),
        media: media.number().and_then(media_word).map(str::to_owned),
        bus: bus.number().and_then(bus_word).map(str::to_owned),
        size_bytes: size.number(),
        verdict: health.number().map(verdict_of),
        life_left: None,
        temperature_c: None,
        power_on_hours: None,
        read_errors: None,
        write_errors: None,
        smart: None,
    })
}

const COUNTER_FIELDS: [&str; 6] =
    ["DeviceId", "Wear", "Temperature", "PowerOnHours", "ReadErrorsUncorrected", "WriteErrorsUncorrected"];

/// Windows' counters for one disk, put into it. True when they were its own.
pub fn count(disk: &mut Disk, row: &[Cell]) -> bool {
    let [id, wear, temperature, hours, read, write] = row else { return false };
    if id.text() != Some(disk.id.as_str()) {
        return false;
    }
    disk.life_left = wear.number().filter(|_| !disk.spins()).map(life_left);
    disk.temperature_c = temperature.number().and_then(|t| i32::try_from(t).ok());
    disk.power_on_hours = hours.number();
    disk.read_errors = read.number();
    disk.write_errors = write.number();
    true
}

/// Every disk, in Windows' order. `None` when Windows cannot say.
pub fn read() -> Option<Vec<Disk>> {
    let fields = DISK_FIELDS.join(", ");
    let rows = query(STORAGE, &format!("SELECT {fields} FROM MSFT_PhysicalDisk"), &DISK_FIELDS, BUDGET)?;
    let mut disks: Vec<Disk> = rows.iter().filter_map(|r| disk_of(r)).collect();
    // By number: WMI promises no order, and the first is the one shown.
    disks.sort_by_key(|d| (d.id.parse::<u32>().unwrap_or(u32::MAX), d.id.clone()));
    // Refused without rights, which is the ordinary case and leaves the disks as they are.
    let fields = COUNTER_FIELDS.join(", ");
    let counters =
        query(STORAGE, &format!("SELECT {fields} FROM MSFT_StorageReliabilityCounter"), &COUNTER_FIELDS, BUDGET);
    for row in counters.unwrap_or_default() {
        let _ = disks.iter_mut().any(|d| count(d, &row));
    }
    let disks = disks.into_iter().map(|d| match smart_of(&d) {
        Some(smart) => d.with_smart(smart),
        None => d,
    });
    Some(disks.collect())
}

/// The same with an administrator's rights, for the counters: one Windows
/// prompt, on the button that says so.
pub fn read_as_admin() -> Result<Vec<Disk>, Elevation> {
    let answer = elevated(&ElevatedRequest::DriveHealth)?;
    let disks: Vec<Disk> = serde_json::from_value(answer).map_err(|e| Elevation::Failed(e.to_string()))?;
    if disks.is_empty() {
        return Err(Elevation::Failed("The elevated query returned no disks.".into()));
    }
    Ok(disks)
}

/// An NVMe drive's SMART log. Opened with no access asked for, which is all a
/// query needs and why this takes no administrator.
#[cfg(windows)]
fn smart_of(disk: &Disk) -> Option<Smart> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows::Win32::System::IO::DeviceIoControl;
    use windows::core::HSTRING;

    const IOCTL_STORAGE_QUERY_PROPERTY: u32 = 0x002D_1400;
    // STORAGE_PROPERTY_QUERY (StorageDeviceProtocolSpecificProperty, standard
    // query), then STORAGE_PROTOCOL_SPECIFIC_DATA: NVMe, a log page, page 2, no
    // sub-value, the data 40 bytes in and 512 long.
    const ASK: [u32; 8] = [50, 0, 3, 2, 2, 0, 40, 512];
    /// The descriptor comes back in front of the page.
    const PAGE: usize = 48;

    if disk.bus.as_deref() != Some("NVMe") {
        return None;
    }
    let number: u32 = disk.id.parse().ok()?;
    let mut buffer = [0u8; PAGE + 512];
    for (i, word) in ASK.iter().enumerate() {
        buffer[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    let path = HSTRING::from(format!(r"\\.\PhysicalDrive{number}"));
    let share = FILE_SHARE_READ | FILE_SHARE_WRITE;
    let mut returned = 0u32;
    // SAFETY: the handle is closed here; the buffer is both the question and the
    // room for the answer, at its true length, as this call allows.
    let asked = unsafe {
        let device = CreateFileW(&path, 0, share, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(0), None).ok()?;
        let at = buffer.as_mut_ptr().cast::<core::ffi::c_void>();
        let size = buffer.len() as u32;
        let asked = DeviceIoControl(
            device,
            IOCTL_STORAGE_QUERY_PROPERTY,
            Some(at.cast_const()),
            size,
            Some(at),
            size,
            Some(&raw mut returned),
            None,
        );
        let _ = CloseHandle(device);
        asked
    };
    (asked.is_ok() && returned as usize >= buffer.len()).then(|| Smart::parse(&buffer[PAGE..])).flatten()
}

#[cfg(not(windows))]
fn smart_of(_: &Disk) -> Option<Smart> {
    None
}
