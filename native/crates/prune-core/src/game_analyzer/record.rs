//! Recording: the frames Windows itself reports for DirectX programs, in a
//! trace of its own, with how busy the PC was each second. The game is never
//! opened, hooked or written to. Starting a trace needs administrator rights.
#![cfg(windows)]

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Gdi::{
    DEVMODEW, DISPLAY_DEVICE_MIRRORING_DRIVER, DISPLAY_DEVICEW, ENUM_CURRENT_SETTINGS, EnumDisplayDevicesW,
    EnumDisplaySettingsW,
};
use windows::Win32::System::Diagnostics::Etw::{
    CONTROLTRACE_HANDLE, CloseTrace, ControlTraceW, EVENT_CONTROL_CODE_ENABLE_PROVIDER,
    EVENT_HEADER_FLAG_32_BIT_HEADER, EVENT_RECORD, EVENT_TRACE_CONTROL_STOP, EVENT_TRACE_LOGFILEW,
    EVENT_TRACE_PROPERTIES, EVENT_TRACE_REAL_TIME_MODE, EnableTraceEx2, OpenTraceW, PROCESS_TRACE_MODE_EVENT_RECORD,
    PROCESS_TRACE_MODE_REAL_TIME, ProcessTrace, StartTraceW, WNODE_FLAG_TRACED_GUID,
};
use windows::Win32::System::Performance::{
    PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA, PdhAddEnglishCounterW,
    PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::core::{GUID, PCWSTR, PWSTR, w};

use super::Load;
use crate::clean::cancel::Cancel;
use crate::programs::hunter::process_path;

const SESSION: PCWSTR = w!("PruneFrames");
const DXGI: GUID = GUID::from_u128(0xca11c036_0102_4a2d_a6ad_f03cfed5d3c9);
const D3D9: GUID = GUID::from_u128(0x783aca0a_790e_4d7f_8451_aa850511c6b9);
/// `Present` starting, in each.
const DXGI_PRESENT: [u16; 2] = [42, 55];
const D3D9_PRESENT: u16 = 1;
/// A present that only asks whether the window can be seen draws nothing.
const PRESENT_TEST: u32 = 1;
/// Windows' own programs that draw, and are never the game.
const NOT_GAMES: [&str; 5] = ["dwm.exe", "explorer.exe", "prune.exe", "searchhost.exe", "textinputhost.exe"];

/// One program that drew during a recording.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Seen {
    pub name: String,
    pub exe: Option<String>,
    /// The time between one frame and the next.
    pub frame_ms: Vec<f32>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Capture {
    /// Most frames first.
    pub seen: Vec<Seen>,
    pub load: Load,
    pub refresh: Option<u32>,
}

/// Presents by program and swap chain, in hundreds of nanoseconds.
type Presents = Mutex<HashMap<(u32, u64), Vec<i64>>>;

unsafe extern "system" fn on_event(record: *mut EVENT_RECORD) {
    // SAFETY: Windows hands a record valid for this call, with the context
    // given to OpenTraceW, which outlives ProcessTrace.
    unsafe {
        let Some(record) = record.as_ref() else { return };
        let header = &record.EventHeader;
        let id = header.EventDescriptor.Id;
        let dxgi = header.ProviderId == DXGI && DXGI_PRESENT.contains(&id);
        if !dxgi && !(header.ProviderId == D3D9 && id == D3D9_PRESENT) {
            return;
        }
        // The data starts with the swap chain, as wide as the program's
        // pointers, then the flags.
        let wide = if u32::from(header.Flags) & EVENT_HEADER_FLAG_32_BIT_HEADER != 0 { 4 } else { 8 };
        if record.UserData.is_null() || usize::from(record.UserDataLength) < wide + 4 {
            return;
        }
        let data = std::slice::from_raw_parts(record.UserData as *const u8, wide + 4);
        let mut chain = [0u8; 8];
        chain[..wide].copy_from_slice(&data[..wide]);
        let flags = u32::from_le_bytes([data[wide], data[wide + 1], data[wide + 2], data[wide + 3]]);
        if dxgi && flags & PRESENT_TEST != 0 {
            return;
        }
        let Some(presents) = (record.UserContext as *const Presents).as_ref() else { return };
        if let Ok(mut presents) = presents.lock() {
            presents.entry((header.ProcessId, u64::from_le_bytes(chain))).or_default().push(header.TimeStamp);
        }
    }
}

/// The properties block, with room for the session's name after it.
#[repr(C)]
struct Properties {
    head: EVENT_TRACE_PROPERTIES,
    name: [u16; 64],
}

fn properties() -> Box<Properties> {
    let mut p = Box::new(Properties { head: EVENT_TRACE_PROPERTIES::default(), name: [0; 64] });
    p.head.Wnode.BufferSize = size_of::<Properties>() as u32;
    p.head.Wnode.Flags = WNODE_FLAG_TRACED_GUID;
    // The clock: the performance counter.
    p.head.Wnode.ClientContext = 1;
    p.head.LogFileMode = EVENT_TRACE_REAL_TIME_MODE;
    p.head.LoggerNameOffset = size_of::<EVENT_TRACE_PROPERTIES>() as u32;
    p
}

/// The trace session; it outlives the process unless stopped, so it is
/// stopped when this goes, and any left from before is stopped first.
struct Session(CONTROLTRACE_HANDLE);

impl Session {
    fn stop_named() {
        let mut p = properties();
        // SAFETY: the block and the name outlive the call.
        let _ =
            unsafe { ControlTraceW(CONTROLTRACE_HANDLE::default(), SESSION, &mut p.head, EVENT_TRACE_CONTROL_STOP) };
    }

    fn start() -> Result<Session, String> {
        Session::stop_named();
        let mut p = properties();
        let mut handle = CONTROLTRACE_HANDLE::default();
        // SAFETY: as above.
        unsafe { StartTraceW(&mut handle, SESSION, &mut p.head) }.ok().map_err(|e| e.message())?;
        let session = Session(handle);
        for provider in [DXGI, D3D9] {
            // SAFETY: the handle is the live session and the GUID outlives the call.
            unsafe { EnableTraceEx2(handle, &provider, EVENT_CONTROL_CODE_ENABLE_PROVIDER.0, 5, 0, 0, 0, None) }
                .ok()
                .map_err(|e| e.message())?;
        }
        Ok(session)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let mut p = properties();
        // SAFETY: as in `stop_named`.
        let _ = unsafe { ControlTraceW(self.0, PCWSTR::null(), &mut p.head, EVENT_TRACE_CONTROL_STOP) };
    }
}

/// The performance counters read once a second.
struct Counters {
    query: PDH_HQUERY,
    gpu: Option<PDH_HCOUNTER>,
    cores: Option<PDH_HCOUNTER>,
}

impl Counters {
    fn open() -> Option<Counters> {
        let mut query = PDH_HQUERY::default();
        // SAFETY: `query` outlives the call.
        if unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &mut query) } != 0 {
            return None;
        }
        let add = |path: PCWSTR| {
            let mut counter = PDH_HCOUNTER::default();
            // SAFETY: the query is open and the path is a wide string.
            (unsafe { PdhAddEnglishCounterW(query, path, 0, &mut counter) } == 0).then_some(counter)
        };
        let gpu = add(w!("\\GPU Engine(*engtype_3D)\\Utilization Percentage"));
        let cores = add(w!("\\Processor Information(*)\\% Processor Time"));
        // SAFETY: as above. Rates need a first reading to count from.
        unsafe { PdhCollectQueryData(query) };
        Some(Counters { query, gpu, cores })
    }

    fn values(counter: Option<PDH_HCOUNTER>) -> Vec<(String, f64)> {
        let Some(counter) = counter else { return Vec::new() };
        let (mut bytes, mut count) = (0u32, 0u32);
        // SAFETY: asking for the size writes only the two numbers.
        let status = unsafe { PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut bytes, &mut count, None) };
        if status != PDH_MORE_DATA || bytes == 0 {
            return Vec::new();
        }
        // In u64s, so the items are aligned.
        let mut buffer = vec![0u64; (bytes as usize).div_ceil(8)];
        let items = buffer.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
        // SAFETY: the buffer is the size just asked for.
        if unsafe { PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut bytes, &mut count, Some(items)) } != 0 {
            return Vec::new();
        }
        // SAFETY: Windows wrote `count` items, whose names point into the buffer.
        unsafe { std::slice::from_raw_parts(items, count as usize) }
            .iter()
            .filter(|item| item.FmtValue.CStatus == 0 || item.FmtValue.CStatus == 1)
            .filter_map(|item| {
                // SAFETY: a zero-ended name inside the buffer, and the value
                // was asked for as a double.
                unsafe { Some((PWSTR::to_string(&item.szName).ok()?, item.FmtValue.Anonymous.doubleValue)) }
            })
            .collect()
    }

    /// The busiest graphics card and processor core since the last reading.
    fn read(&self) -> (Option<f64>, Option<f64>) {
        // SAFETY: the query is open.
        if unsafe { PdhCollectQueryData(self.query) } != 0 {
            return (None, None);
        }
        let mut cards: HashMap<String, f64> = HashMap::new();
        for (name, busy) in Counters::values(self.gpu) {
            // pid_1_luid_0x0_0x1_phys_0_eng_0_engtype_3D: programs add up on a card.
            let card = name.find("luid_").and_then(|a| name.find("_eng_").map(|b| name.get(a..b)));
            if let Some(Some(card)) = card {
                *cards.entry(card.to_owned()).or_default() += busy;
            }
        }
        let gpu = cards.into_values().reduce(f64::max);
        let cores = Counters::values(self.cores);
        let core = cores.into_iter().filter(|(name, _)| !name.contains("_Total")).map(|(_, v)| v).reduce(f64::max);
        (gpu, core)
    }
}

impl Drop for Counters {
    fn drop(&mut self) {
        // SAFETY: opened once, closed once.
        unsafe { PdhCloseQuery(self.query) };
    }
}

fn memory_free() -> Option<f32> {
    let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: the struct carries its own size.
    unsafe { GlobalMemoryStatusEx(&mut status) }.ok()?;
    let free = status.ullAvailPhys as f64 / status.ullTotalPhys as f64 * 100.0;
    (status.ullTotalPhys > 0).then_some(free as f32)
}

/// The main screen's refresh rate.
pub fn refresh_rate() -> Option<u32> {
    let mut mode = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
    // SAFETY: the struct carries its own size.
    let ok = unsafe { EnumDisplaySettingsW(PCWSTR::null(), ENUM_CURRENT_SETTINGS, &mut mode) };
    (ok.as_bool() && mode.dmDisplayFrequency > 1).then_some(mode.dmDisplayFrequency)
}

/// How many different graphics cards the PC has.
pub fn graphics_cards() -> usize {
    let mut names = std::collections::BTreeSet::new();
    for index in 0..32 {
        let mut device = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
        // SAFETY: the struct carries its own size.
        if !unsafe { EnumDisplayDevicesW(PCWSTR::null(), index, &mut device, 0) }.as_bool() {
            break;
        }
        if device.StateFlags.0 & DISPLAY_DEVICE_MIRRORING_DRIVER.0 == 0 {
            names.insert(device.DeviceString.to_vec());
        }
    }
    names.len()
}

/// The gaps between one program's frames, on the swap chain it drew most to.
fn frames(presents: HashMap<(u32, u64), Vec<i64>>) -> HashMap<u32, Vec<f32>> {
    let mut most: HashMap<u32, Vec<i64>> = HashMap::new();
    for ((pid, _), times) in presents {
        let held = most.entry(pid).or_default();
        if times.len() > held.len() {
            *held = times;
        }
    }
    most.into_iter()
        .map(|(pid, mut times)| {
            times.sort_unstable();
            (pid, times.windows(2).map(|w| (w[1] - w[0]) as f32 / 10_000.0).collect())
        })
        .collect()
}

/// Sleeps in short steps; false when cancelled.
fn rest(length: Duration, cancel: &Cancel) -> bool {
    let until = Instant::now() + length;
    while Instant::now() < until {
        if cancel.is_cancelled() {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    !cancel.is_cancelled()
}

/// Waits, so the person can get back to the game, then records for `length`.
pub fn capture(wait: Duration, length: Duration, cancel: &Cancel) -> Result<Capture, String> {
    const CANCELLED: &str = "cancelled";
    if !rest(wait, cancel) {
        return Err(CANCELLED.into());
    }
    let presents: Presents = Mutex::default();
    let session = Session::start()?;
    let mut name: Vec<u16> = "PruneFrames\0".encode_utf16().collect();
    let mut log = EVENT_TRACE_LOGFILEW { LoggerName: PWSTR(name.as_mut_ptr()), ..Default::default() };
    log.Anonymous1.ProcessTraceMode = PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD;
    log.Anonymous2.EventRecordCallback = Some(on_event);
    log.Context = (&raw const presents) as *mut c_void;
    // SAFETY: `log`, the name and `presents` outlive the trace, which is
    // closed below before they go.
    let trace = unsafe { OpenTraceW(&mut log) };
    if trace.Value == u64::MAX {
        return Err(windows::core::Error::from_thread().message());
    }
    let counters = Counters::open();
    let mut sums = [(0.0f64, 0u32); 3];
    let done = std::thread::scope(|scope| {
        // SAFETY: the handle is the open trace; this returns when the session stops.
        let reader = scope.spawn(move || unsafe { ProcessTrace(&[trace], None, None) });
        let until = Instant::now() + length;
        let mut done = true;
        while done && Instant::now() < until {
            done = rest(Duration::from_secs(1).min(until.saturating_duration_since(Instant::now())), cancel);
            let (gpu, core) = counters.as_ref().map_or((None, None), Counters::read);
            for (sum, value) in sums.iter_mut().zip([gpu, core, memory_free().map(f64::from)]) {
                if let Some(value) = value {
                    sum.0 += value;
                    sum.1 += 1;
                }
            }
        }
        drop(session);
        let _ = reader.join();
        done
    });
    // SAFETY: the trace is open and ProcessTrace has returned.
    let _ = unsafe { CloseTrace(trace) };
    if !done {
        return Err(CANCELLED.into());
    }
    let mean = |(sum, n): (f64, u32)| (n > 0).then(|| (sum / f64::from(n)).min(100.0) as f32);
    let load = Load { gpu: mean(sums[0]), core: mean(sums[1]), memory_free: mean(sums[2]) };
    let own = std::process::id();
    let mut seen: Vec<Seen> = frames(presents.into_inner().unwrap_or_default())
        .into_iter()
        .filter(|(pid, frame_ms)| *pid != own && frame_ms.len() >= 60)
        .filter_map(|(pid, frame_ms)| {
            let exe = process_path(pid);
            let name = exe.as_deref().and_then(|p| p.rsplit('\\').next()).map(str::to_owned);
            let name = name.unwrap_or_else(|| format!("PID {pid}"));
            (!NOT_GAMES.iter().any(|n| name.eq_ignore_ascii_case(n))).then_some(Seen { name, exe, frame_ms })
        })
        .collect();
    seen.sort_by_key(|s| std::cmp::Reverse(s.frame_ms.len()));
    Ok(Capture { seen, load, refresh: refresh_rate() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaps_come_from_the_swap_chain_drawn_to_most() {
        let presents =
            HashMap::from([((7, 1), vec![0, 100_000, 300_000]), ((7, 2), vec![0]), ((9, 1), vec![50_000, 0])]);
        let frames = frames(presents);
        assert_eq!(frames[&7], [10.0, 20.0]);
        assert_eq!(frames[&9], [5.0]);
    }
}
