//! Drive health, Windows' own tools and the low-disk warning (3.x
//! `diskHealth.test.js`, `smartLog.test.js`, `healthScore.test.js`,
//! `windowsTools.test.js`, `lowDisk.test.js`, `lowDiskWatch.test.js`). Nothing
//! is started and nothing is told.
use prune_core::clean::local_drives::FixedDrive;
use prune_core::health::{Band, Disk, Smart, Verdict, band, count, disk_of, life_left};
use prune_core::low_disk::{self, LowDrive, Told, is_low, look, low_of, message, percent};
use prune_core::settings::SizeUnits;
use prune_core::windows_tools::{GROUPS, Start, TOOLS, is_here, plan};
use prune_core::wmi::Cell;
use serde_json::json;

const GB: u64 = 1 << 30;

// ---------------------------------------------------------------------- health

fn page() -> Vec<u8> {
    let mut page = vec![0u8; 512];
    page[1..3].copy_from_slice(&(273u16 + 41).to_le_bytes());
    page[3] = 100;
    page[5] = 12;
    for (at, value) in [(32, 1000u64), (48, 2000), (112, 5), (128, 9000), (144, 7), (160, 0), (176, 3)] {
        page[at..at + 8].copy_from_slice(&value.to_le_bytes());
    }
    page
}

fn text(t: &str) -> Cell {
    Cell::Text(t.into())
}

fn disk() -> Disk {
    let row =
        [text("0"), text(" Fast 1TB "), Cell::Number(4), Cell::Number(17), text("1024209543168"), Cell::Number(0)];
    disk_of(&row).unwrap()
}

#[test]
fn a_smart_log_is_read_as_the_drive_wrote_it() {
    let smart = Smart::parse(&page()).unwrap();
    assert_eq!((smart.temperature_c, smart.percentage_used, smart.available_spare_percent), (Some(41), 12, 100));
    assert_eq!((smart.bytes_read, smart.bytes_written), (512_000_000, 1_024_000_000));
    assert_eq!((smart.power_cycles, smart.power_on_hours, smart.unsafe_shutdowns), (5, 9000, 7));
    assert_eq!((smart.media_errors, smart.error_log_entries), (0, 3));
    let mut silent = page();
    silent[1..3].fill(0);
    assert_eq!(Smart::parse(&silent).unwrap().temperature_c, None, "0 kelvin is no answer");
    assert!(Smart::parse(&page()[..511]).is_none());
}

#[test]
fn life_never_goes_below_nothing() {
    assert_eq!([0, 12, 100, 255].map(life_left), [100, 88, 0, 0]);
}

#[test]
fn a_disk_is_named_the_way_windows_names_it() {
    let d = disk();
    assert_eq!((d.model.as_str(), d.media.as_deref(), d.bus.as_deref()), ("Fast 1TB", Some("SSD"), Some("NVMe")));
    assert_eq!((d.size_bytes, d.verdict), (Some(1_024_209_543_168), Some(Verdict::Healthy)));
    let strange = [text("1"), Cell::Blank, Cell::Number(99), Cell::Blank, Cell::Blank, Cell::Number(5)];
    let d = disk_of(&strange).unwrap();
    assert_eq!(
        (d.model.as_str(), d.media, d.bus, d.size_bytes, d.verdict),
        ("", None, None, None, Some(Verdict::Unknown))
    );
    assert!(disk_of(&[Cell::Blank, Cell::Blank]).is_none());
}

#[test]
fn counters_go_to_their_own_disk_and_the_drives_log_comes_first() {
    let mut d = disk();
    let row = |id: &str| [text(id), Cell::Number(3), Cell::Number(35), Cell::Blank, text("2"), Cell::Number(0)];
    assert!(!count(&mut d, &row("1")) && d.life_left.is_none());
    assert!(count(&mut d, &row("0")));
    assert_eq!((d.life_left, d.temperature_c, d.power_on_hours), (Some(97), Some(35), None));
    assert_eq!((d.read_errors, d.write_errors), (Some(2), Some(0)));
    let d = d.with_smart(Smart::parse(&page()).unwrap());
    assert_eq!((d.life_left, d.temperature_c, d.power_on_hours), (Some(88), Some(41), Some(9000)));
}

#[test]
fn the_score_is_the_life_left_unless_something_could_not_be_read() {
    let with = |life, verdict, errors| Disk { life_left: life, verdict, read_errors: errors, ..disk() };
    assert_eq!(with(Some(88), Some(Verdict::Healthy), None).score(), Some(88));
    assert_eq!(with(None, Some(Verdict::Healthy), None).score(), Some(100));
    assert_eq!(with(None, Some(Verdict::Warning), None).score(), Some(50));
    assert_eq!(with(None, Some(Verdict::Unhealthy), None).score(), Some(0));
    assert_eq!(with(None, None, None).score(), None, "nothing known is no score");
    assert_eq!(with(Some(20), None, None).score(), Some(20), "the drive's own figure needs no verdict");
    assert_eq!(with(Some(88), Some(Verdict::Healthy), Some(1)).score(), Some(40));
    assert_eq!(with(Some(10), Some(Verdict::Healthy), Some(1)).score(), Some(10));
    assert_eq!([75, 74, 50, 49].map(band), [Band::Good, Band::Caution, Band::Caution, Band::Problem]);
}

#[test]
fn a_disk_survives_the_trip_to_the_elevated_copy_and_back() {
    let d = disk().with_smart(Smart::parse(&page()).unwrap());
    let there = serde_json::to_value(vec![d.clone()]).unwrap();
    assert_eq!(serde_json::from_value::<Vec<Disk>>(there).unwrap(), [d]);
}

// ----------------------------------------------------------------------- tools

#[test]
fn the_tools_come_group_by_group_and_every_one_has_its_words() {
    let order: Vec<usize> = TOOLS.iter().map(|t| GROUPS.iter().position(|g| *g == t.group).unwrap()).collect();
    assert!(order.is_sorted());
    let mut ids: Vec<_> = TOOLS.iter().map(|t| t.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 22);
    let words = prune_core::i18n::Catalog::load("en");
    for tool in TOOLS {
        for part in ["name", "description"] {
            let key = format!("windowsToolsV1.tools.{}.{part}", tool.id);
            assert!(words.has_id(&prune_core::i18n::fluent_id(&key)), "{key}");
        }
    }
}

#[test]
fn a_tool_is_offered_only_where_windows_has_all_of_it() {
    let dir = std::env::temp_dir().join(format!("prune-tools-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let here = |id: &str| is_here(TOOLS.iter().find(|t| t.id == id).unwrap(), &dir, |p| p == "windowsdefender");
    std::fs::write(dir.join("cmd.exe"), "").unwrap();
    assert!(!here("sfc") && !here("groupPolicy") && here("windowsSecurity"));
    std::fs::write(dir.join("sfc.exe"), "").unwrap();
    std::fs::write(dir.join("gpedit.msc"), "").unwrap();
    assert!(here("sfc") && here("groupPolicy") && !here("programsAndFeatures"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn what_windows_is_asked_to_start_is_fixed() {
    let dir = std::path::Path::new(r"C:\Windows\System32");
    let of = |id: &str| plan(TOOLS.iter().find(|t| t.id == id).unwrap(), dir);
    let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    assert_eq!(of("sfc"), pair(r"C:\Windows\System32\cmd.exe", "/k sfc /scannow"));
    assert_eq!(of("services"), pair(r"C:\Windows\System32\services.msc", ""));
    assert_eq!(of("networkConnections"), pair(r"C:\Windows\System32\control.exe", "ncpa.cpl"));
    assert_eq!(of("windowsSecurity"), pair("windowsdefender:", ""));
    assert_eq!(of("flushDns"), pair(r"C:\Windows\System32\ipconfig.exe", "/flushdns"));
    let asks: Vec<_> = TOOLS.iter().filter(|t| t.elevated()).map(|t| t.id).collect();
    assert_eq!(asks, ["sfc", "dism", "chkdsk", "flushDns"]);
    assert!(TOOLS.iter().all(|t| t.is_action() == matches!(t.start, Start::Capture(_))));
    assert!(prune_core::windows_tools::start("format").is_err(), "a name that is not on the list starts nothing");
}

// -------------------------------------------------------------------- low disk

#[test]
fn a_drive_is_low_below_the_chosen_share_and_not_at_it() {
    let low = |total: u64, free: u64, percent| is_low(total * GB, free * GB, percent);
    assert!(low(500, 49, 10) && !low(500, 50, 10) && !low(500, 51, 10));
    assert!(!low(200, 25, 5) && !low(200, 25, 10) && low(200, 25, 15));
    assert!(!low(500, 1, 0), "off");
    assert!(!low(7, 0, 10) && low(8, 0, 10), "too small to matter");
    assert!(!low(4096, 300, 10) && low(4096, 99, 10), "100 GB is room enough");
    assert!(!low(0, 0, 10));
}

#[test]
fn only_an_offered_share_is_taken_and_never_off_by_accident() {
    for share in [0, 5, 10, 15] {
        assert_eq!(u64::from(percent(Some(&json!(share)))), share);
    }
    for odd in [json!(null), json!("10"), json!(7), json!(-1), json!(100), json!({}), json!(true)] {
        assert_eq!(percent(Some(&odd)), 10, "{odd}");
    }
    assert_eq!(percent(None), 10);
}

fn low(drive: &str) -> LowDrive {
    LowDrive { drive: drive.into(), free_bytes: 10 * GB, total_bytes: 250 * GB, percent_free: 4 }
}

#[test]
fn a_low_drive_is_named_with_what_is_left() {
    let of = |drive: &str, total: u64, free: u64| FixedDrive {
        drive: drive.into(),
        label: String::new(),
        total_bytes: total * GB,
        free_bytes: free * GB,
    };
    let found = low_of(&[of("C:", 500, 20), of("D:", 1000, 600), of("R:", 1, 0)], 10);
    assert_eq!(found, [LowDrive { drive: "C:".into(), free_bytes: 20 * GB, total_bytes: 500 * GB, percent_free: 4 }]);
    assert!(low_disk::find(0).is_empty());
    let row = LowDrive { free_bytes: (12.4 * GB as f64) as u64, percent_free: 5, ..low("C:") };
    let (title, body) = message(&row, SizeUnits::Windows);
    assert_eq!(title, "Low disk space on C:");
    assert_eq!(body, "12.4 GB free of 250 GB (5%). Open Prune to free some up.");
    assert!(message(&row, SizeUnits::Binary).1.starts_with("12.4 GiB free of 250 GiB "));
    assert!(message(&row, SizeUnits::Decimal).1.starts_with("13.3 GB free of 268.4 GB "));
}

struct Dir(std::path::PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let dir = std::env::temp_dir().join(format!("prune-lowdisk-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn file(&self) -> std::path::PathBuf {
        self.0.join("lowDiskNotified.json")
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_drive_is_told_of_once_a_day_each_on_its_own() {
    let dir = Dir::new("daily");
    let mut told = Told::new();
    let mut said = Vec::new();
    let mut day = |drives: &[LowDrive], today: &str, told: &mut Told, shown: bool| {
        look(drives, today, &dir.file(), told, |d| {
            said.push(format!("{today} {}", d.drive));
            shown
        });
    };
    day(&[low("C:")], "2026-10-03", &mut told, false); // Not shown: it does not count.
    day(&[low("C:")], "2026-10-03", &mut told, true);
    day(&[low("C:")], "2026-10-03", &mut told, true);
    day(&[], "2026-10-03", &mut told, true);
    day(&[low("C:"), low("D:")], "2026-10-03", &mut told, true);
    // A new run knows from the file; the next day starts over.
    day(&[low("C:")], "2026-10-03", &mut Told::new(), true);
    day(&[low("C:")], "2026-10-04", &mut told, true);
    assert_eq!(said, ["2026-10-03 C:", "2026-10-03 C:", "2026-10-03 D:", "2026-10-04 C:"]);
}

#[test]
fn the_file_is_3x_s_and_a_damaged_one_has_told_nothing() {
    let dir = Dir::new("file");
    assert!(low_disk::load(&dir.file()).is_empty());
    std::fs::write(dir.file(), r#"{"C:":"2026-10-03","c:":"2026-10-03","D:":"yesterday","E:":5}"#).unwrap();
    let kept = low_disk::load(&dir.file());
    assert_eq!(kept, Told::from([("C:".into(), "2026-10-03".into())]));
    low_disk::save(&dir.file(), &kept).unwrap();
    assert_eq!(std::fs::read_to_string(dir.file()).unwrap(), r#"{"C:":"2026-10-03"}"#);
    assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 1, "nothing is left beside it");
    std::fs::write(dir.file(), "[1").unwrap();
    assert!(low_disk::load(&dir.file()).is_empty());
}

#[test]
fn a_file_that_cannot_be_written_does_not_make_it_tell_twice() {
    let dir = Dir::new("locked");
    std::fs::create_dir_all(dir.file()).unwrap(); // A folder where the file goes.
    let (mut told, mut times) = (Told::new(), 0);
    for _ in 0..2 {
        look(&[low("C:")], "2026-10-03", &dir.file(), &mut told, |_| {
            times += 1;
            true
        });
    }
    assert_eq!(times, 1);
}

// Reads this machine: which physical disk the Windows drive is on.
#[cfg(windows)]
#[test]
fn the_windows_drive_is_on_a_disk_with_a_number() {
    use prune_core::clean::local_drives::disk_number;
    let system = std::env::var("SystemDrive").ok().and_then(|d| d.chars().next()).unwrap_or('C');
    assert!(disk_number(system).is_some());
    assert_eq!(disk_number('1'), None);
}

#[test]
fn a_hard_disk_has_no_wear_to_count() {
    let text = |t: &str| Cell::Text(t.into());
    let mut d = disk_of(&[
        text("0"),
        text("Spinning 4TB"),
        Cell::Number(3),
        Cell::Number(11),
        text("4000000000000"),
        Cell::Number(0),
    ])
    .expect("a disk");
    // Windows answers "0 % worn" for a disk that has nothing to wear.
    let row = [text("0"), Cell::Number(0), Cell::Number(34), Cell::Number(900), text("0"), Cell::Number(0)];
    assert!(count(&mut d, &row));
    assert!(d.spins());
    assert_eq!((d.life_left, d.temperature_c, d.power_on_hours), (None, Some(34), Some(900)));
}
