//! What a command line asks of Prune, and what a notification says (3.x
//! `explorerRequests.test.cjs`, `startMinimized.test.cjs`). No notification is
//! shown here.
use prune_core::notify::toast_xml;
use prune_core::open_request::OpenRequest::{Find, Shred};
use prune_core::open_request::{StartMode, parse, start_mode};
use prune_core::programs::view::format_gigabytes_fixed;
use prune_core::settings::SizeUnits;

fn args(rest: &[&str]) -> Vec<String> {
    ["Prune.exe"].iter().chain(rest).map(|a| a.to_string()).collect()
}

#[test]
fn a_menu_entry_asks_for_one_thing() {
    assert_eq!(parse(&args(&["--shred", r"C:\a b\ü.txt"])), Some(Shred(r"C:\a b\ü.txt".into())));
    assert_eq!(parse(&args(&["--x", "--find-program", r"D:\Game.lnk"])), Some(Find(r"D:\Game.lnk".into())));
    assert_eq!(parse(&args(&[])), None);
    assert_eq!(parse(&["--shred".into(), r"C:\a".into()]), None, "the program's own name is no flag");
}

#[test]
fn anything_else_is_no_request() {
    for bad in [
        vec!["--shred"],
        vec!["--shred", "notes.txt"],
        vec!["--shred", r"\\server\share\a.txt"],
        vec!["--shred", r"C:\a\..\Windows"],
        vec!["--shred", r"C:\a.txt:stream"],
        vec!["--shred", "C:\\a\nb"],
        vec!["--shred", r"C:\*"],
        vec![r"--shred=C:\a.txt"],
        vec!["--shred", r"C:\a.txt", "--find-program", r"C:\b.exe"],
        vec!["--shred", r"C:\a.txt", "--shred", r"C:\b.txt"],
        // The flag after it is taken as its path, not as a second request.
        vec!["--shred", "--find-program", r"C:\b.exe"],
        vec!["--SHRED", r"C:\a.txt"],
    ] {
        assert_eq!(parse(&args(&bad)), None, "{bad:?}");
    }
}

#[test]
fn a_start_at_sign_in_stays_away_unless_something_is_asked() {
    assert_eq!(start_mode(&args(&[]), true), StartMode::Normal);
    assert_eq!(start_mode(&args(&["--start-minimized"]), true), StartMode::Tray);
    assert_eq!(start_mode(&args(&["--start-minimized"]), false), StartMode::Taskbar);
    assert_eq!(start_mode(&args(&["--start-minimized", "--shred", r"C:\a.txt"]), true), StartMode::Normal);
    assert_eq!(start_mode(&args(&["--start-minimized", "--shred", "bad"]), true), StartMode::Tray);
}

#[test]
fn a_notification_is_sound_xml_whatever_it_says() {
    let xml = toast_xml("Low <disk> & \"C:\"", "it's\u{7}5 GB");
    assert!(xml.contains("<text>Low &lt;disk&gt; &amp; &quot;C:&quot;</text><text>it&apos;s 5 GB</text>"), "{xml}");
}

#[test]
fn a_fixed_figure_keeps_its_decimal() {
    assert_eq!(format_gigabytes_fixed(16 << 30, SizeUnits::Windows), "16.0 GB");
    assert_eq!(format_gigabytes_fixed(1_500_000_000, SizeUnits::Decimal), "1.5 GB");
    assert_eq!(format_gigabytes_fixed(1 << 29, SizeUnits::Binary), "0.5 GiB");
}
