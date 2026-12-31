//! The notification-area icon and "close hides to the tray".
//!
//! 3.x (`backend/src/lib/trayManager.js`) always shows the icon, with a menu
//! of "Open Prune", "Quick Clean (Temp Files)" and "Quit", and a left click
//! opens the window. Closing the
//! window hides it when `minimizeToTray` is on and quits otherwise. The menu
//! labels are English-only, as in 3.x.
//!
//! The icon is created on the UI thread, whose Win32 message loop is the one
//! winit already runs, so nothing here polls. tray-icon calls a handler from
//! that loop when the icon or the menu is used; the handler pushes a
//! [`TrayCommand`] down a channel that a `Task` started at boot listens to,
//! the same way later launches arrive. At rest there is no subscription and
//! no timer: a hidden Prune costs 0% CPU.

use std::time::{Duration, Instant};

use iced::futures::channel::mpsc::UnboundedReceiver;
use prune_core::clean::local_drives::drive_space;
use prune_core::programs::view::format_gigabytes_fixed;
use prune_core::settings::SizeUnits;

/// What the person asked of the tray, or is about to read in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    Open,
    /// Cleans the temporary files, without a window.
    QuickClean,
    Quit,
    /// An installer is waiting for Prune to close.
    Replaced,
    /// The pointer came to the icon: its tooltip is due.
    Pointed,
}

/// 3.x's menu labels, verbatim.
pub const OPEN_LABEL: &str = "Open Prune";
pub const QUICK_CLEAN_LABEL: &str = "Quick Clean (Temp Files)";
pub const QUIT_LABEL: &str = "Quit";

/// The tooltip over the icon: each pair is what is free and what there is.
pub fn tooltip(memory: Option<(u64, u64)>, disk: Option<(u64, u64)>, units: SizeUnits) -> String {
    let line = |name: &str, space: Option<(u64, u64)>| match space {
        Some((free, total)) => {
            let gb = |bytes| format_gigabytes_fixed(bytes, units);
            format!("{name}: {} free / {}", gb(free), gb(total))
        }
        None => format!("{name}: unavailable"),
    };
    format!("Prune - System Optimizer\n{}\n{}", line("RAM", memory), line("Disk", disk))
}

/// The tooltip as things are now.
pub fn tooltip_now(units: SizeUnits) -> String {
    let disk = drive_space(std::path::Path::new(&format!("{}\\", system_drive()))).ok();
    tooltip(prune_core::system::memory(), disk, units)
}

fn system_drive() -> String {
    std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into())
}

/// Menu item ids, in the order of the menu.
pub const OPEN_ID: &str = "prune-tray-open";
pub const QUICK_CLEAN_ID: &str = "prune-tray-quick-clean";
pub const QUIT_ID: &str = "prune-tray-quit";

/// The menu as (id, label) rows.
pub const MENU: [(&str, &str); 3] = [(OPEN_ID, OPEN_LABEL), (QUICK_CLEAN_ID, QUICK_CLEAN_LABEL), (QUIT_ID, QUIT_LABEL)];

/// What closing the window does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseAction {
    /// Hide the window; the tray icon is how it comes back.
    HideToTray,
    /// Save and exit.
    Quit,
}

/// Closing hides only when the setting is on and the icon is really there:
/// a hidden window with no icon would be a window nobody can get back
/// (3.x's `waitForTray` guards the same thing).
pub fn close_action(minimize_to_tray: bool, tray_present: bool) -> CloseAction {
    if minimize_to_tray && tray_present { CloseAction::HideToTray } else { CloseAction::Quit }
}

/// The command a menu item stands for.
pub fn command_for_menu_id(id: &str) -> Option<TrayCommand> {
    match id {
        OPEN_ID => Some(TrayCommand::Open),
        QUICK_CLEAN_ID => Some(TrayCommand::QuickClean),
        QUIT_ID => Some(TrayCommand::Quit),
        _ => None,
    }
}

/// A click opens on the left button's release, once (Windows reports the
/// press and the release; the press alone would fire before the person lets
/// go, and a double click would otherwise open twice).
pub fn command_for_click(left_button: bool, released: bool) -> Option<TrayCommand> {
    (left_button && released).then_some(TrayCommand::Open)
}

/// How old what the tooltip says may be when the pointer comes to it.
const TOOLTIP_AGE: Duration = Duration::from_secs(5);

/// Whether the tooltip is read again now that the pointer is over the icon.
/// Any movement there asks: tray-icon seldom notices the pointer leaving, so it
/// tells of it arriving only once.
pub fn tooltip_due(read_at: Option<Instant>, now: Instant) -> bool {
    read_at.is_none_or(|at| now.duration_since(at) >= TOOLTIP_AGE)
}

/// The image data of the `size`x`size` entry of an `.ico` file. Prune's icon
/// stores PNG entries, which is what this returns; a BMP entry is not one.
pub fn ico_png(ico: &[u8], size: u32) -> Option<&[u8]> {
    const PNG: [u8; 4] = [0x89, b'P', b'N', b'G'];
    let count = usize::from(u16::from_le_bytes([*ico.get(4)?, *ico.get(5)?]));
    (0..count).find_map(|i| {
        let entry = ico.get(6 + 16 * i..22 + 16 * i)?;
        // A stored width of 0 means 256.
        let width = if entry[0] == 0 { 256 } else { u32::from(entry[0]) };
        if width != size {
            return None;
        }
        let len = u32::from_le_bytes(entry[8..12].try_into().ok()?) as usize;
        let offset = u32::from_le_bytes(entry[12..16].try_into().ok()?) as usize;
        let data = ico.get(offset..offset.checked_add(len)?)?;
        data.starts_with(&PNG).then_some(data)
    })
}

/// Decodes PNG bytes to 8-bit RGBA: pixels, width, height.
pub fn decode_png_rgba(png_bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return None;
    }
    buf.truncate(info.buffer_size());
    Some((buf, info.width, info.height))
}

/// Wires the tray's click and menu events to a channel. Call once, before the
/// icon exists; the receiver is what the app listens to.
#[cfg(windows)]
pub fn install_event_forwarding() -> UnboundedReceiver<TrayCommand> {
    imp::install()
}

#[cfg(not(windows))]
pub fn install_event_forwarding() -> UnboundedReceiver<TrayCommand> {
    iced::futures::channel::mpsc::unbounded().1
}

/// Asks for the window, from any thread: what a click on a notification does.
pub fn ask_to_open() {
    #[cfg(windows)]
    imp::ask(TrayCommand::Open);
}

/// Closes Prune for its installer, from any thread.
pub fn ask_to_make_way() {
    #[cfg(windows)]
    imp::ask(TrayCommand::Replaced);
}

/// The live icon. Dropping it removes the icon from the notification area.
pub struct Tray {
    #[cfg(windows)]
    icon: tray_icon::TrayIcon,
}

impl Tray {
    /// Creates the icon and its menu. Must run on the thread that pumps
    /// Windows messages (the UI thread). `None` if Windows refused.
    #[cfg(windows)]
    pub fn create(tooltip: &str) -> Option<Tray> {
        imp::create(tooltip).map(|icon| Tray { icon })
    }

    /// Shows another picture: `size` by `size` straight RGBA.
    pub fn show(&self, rgba: Vec<u8>, size: u32) {
        #[cfg(windows)]
        if let Ok(picture) = tray_icon::Icon::from_rgba(rgba, size, size) {
            let _ = self.icon.set_icon(Some(picture));
        }
        #[cfg(not(windows))]
        let _ = (rgba, size);
    }

    /// Says something else in the tooltip.
    pub fn say(&self, tooltip: &str) {
        #[cfg(windows)]
        let _ = self.icon.set_tooltip(Some(tooltip));
        #[cfg(not(windows))]
        let _ = tooltip;
    }

    #[cfg(not(windows))]
    pub fn create(_: &str) -> Option<Tray> {
        None
    }
}

#[cfg(windows)]
mod imp {
    use std::sync::{Mutex, OnceLock};
    use std::time::Instant;

    use iced::futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
    use tray_icon::menu::{Menu, MenuEvent, MenuItem};
    use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

    use super::{MENU, TrayCommand, command_for_click, command_for_menu_id, decode_png_rgba, ico_png, tooltip_due};

    static ICO: &[u8] = include_bytes!("../../../../electron/build/icon.ico");

    /// For what is not the icon itself: a click on a notification, and a debug
    /// build posting a command by itself (`PRUNE_TEST_TRAY`).
    static SENDER: OnceLock<UnboundedSender<TrayCommand>> = OnceLock::new();

    pub fn install() -> UnboundedReceiver<TrayCommand> {
        let (tx, rx) = mpsc::unbounded();
        let _ = SENDER.set(tx.clone());
        let clicks = tx.clone();
        let read_at = Mutex::new(None);
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if let TrayIconEvent::Click { button, button_state, .. } = event {
                let command = command_for_click(button == MouseButton::Left, button_state == MouseButtonState::Up);
                if let Some(command) = command {
                    let _ = clicks.unbounded_send(command);
                }
            } else if let TrayIconEvent::Enter { .. } | TrayIconEvent::Move { .. } = event {
                let mut read_at = read_at.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if tooltip_due(*read_at, Instant::now()) {
                    *read_at = Some(Instant::now());
                    let _ = clicks.unbounded_send(TrayCommand::Pointed);
                }
            }
        }));
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            if let Some(command) = command_for_menu_id(&event.id.0) {
                let _ = tx.unbounded_send(command);
            }
        }));
        rx
    }

    pub fn ask(command: TrayCommand) {
        if let Some(tx) = SENDER.get() {
            let _ = tx.unbounded_send(command);
        }
    }

    pub fn create(tooltip: &str) -> Option<TrayIcon> {
        let (rgba, w, h) = decode_png_rgba(ico_png(ICO, 32)?)?;
        let icon = Icon::from_rgba(rgba, w, h).ok()?;
        let menu = Menu::new();
        for (id, label) in MENU {
            menu.append(&MenuItem::with_id(id, label, true, None)).ok()?;
        }
        let tray = TrayIconBuilder::new()
            .with_icon(icon)
            .with_tooltip(tooltip)
            .with_menu(Box::new(menu))
            // The left click opens the window; the menu is the right click's.
            .with_menu_on_left_click(false)
            .build()
            .ok()?;
        #[cfg(debug_assertions)]
        self_test();
        Some(tray)
    }

    /// Debug builds only: `PRUNE_TEST_TRAY=quit` sends the menu's Quit once
    /// the icon exists, so a script can check the whole path to a clean exit
    /// without anybody clicking the notification area.
    #[cfg(debug_assertions)]
    fn self_test() {
        if std::env::var("PRUNE_TEST_TRAY").is_ok_and(|v| v == "quit")
            && let Some(tx) = SENDER.get()
        {
            let _ = tx.unbounded_send(TrayCommand::Quit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tooltip_is_read_again_each_time_the_pointer_comes_back() {
        let first = Instant::now();
        assert!(tooltip_due(None, first));
        assert!(!tooltip_due(Some(first), first + Duration::from_secs(4)));
        assert!(tooltip_due(Some(first), first + Duration::from_secs(5)));
    }

    #[test]
    fn close_hides_when_minimize_to_tray() {
        assert_eq!(close_action(true, true), CloseAction::HideToTray);
    }

    #[test]
    fn close_quits_otherwise() {
        assert_eq!(close_action(false, true), CloseAction::Quit);
        assert_eq!(close_action(false, false), CloseAction::Quit);
        // No icon, no hiding: the window could not be brought back.
        assert_eq!(close_action(true, false), CloseAction::Quit);
    }

    #[test]
    fn menu_labels_match_3x() {
        let labels: Vec<&str> = MENU.iter().map(|(_, l)| *l).collect();
        assert_eq!(labels, ["Open Prune", "Quick Clean (Temp Files)", "Quit"]);
        let commands: Vec<_> = MENU.iter().filter_map(|(id, _)| command_for_menu_id(id)).collect();
        assert_eq!(commands, [TrayCommand::Open, TrayCommand::QuickClean, TrayCommand::Quit]);
        assert_eq!(command_for_menu_id("something-else"), None);
    }

    #[test]
    fn the_tooltip_says_what_is_free_as_3x_does() {
        const GB: u64 = 1 << 30;
        let words = tooltip(Some((8 * GB + GB / 2, 16 * GB)), Some((120 * GB, 476 * GB)), SizeUnits::Windows);
        assert_eq!(words, "Prune - System Optimizer\nRAM: 8.5 GB free / 16.0 GB\nDisk: 120.0 GB free / 476.0 GB");
        assert!(words.encode_utf16().count() < 128, "Windows cuts a longer one");
        assert!(tooltip(None, None, SizeUnits::Windows).ends_with("RAM: unavailable\nDisk: unavailable"));
        assert!(!tooltip_now(SizeUnits::Windows).contains("unavailable"), "this PC can be read");
    }

    #[test]
    fn left_click_opens_once_on_release() {
        assert_eq!(command_for_click(true, true), Some(TrayCommand::Open));
        assert_eq!(command_for_click(true, false), None, "the press alone does nothing");
        assert_eq!(command_for_click(false, true), None, "right click is the menu's");
    }

    #[test]
    fn the_icon_file_holds_a_decodable_32px_png() {
        let ico = include_bytes!("../../../../electron/build/icon.ico");
        let (pixels, w, h) = decode_png_rgba(ico_png(ico, 32).expect("a 32x32 entry")).expect("decodes");
        assert_eq!((w, h), (32, 32));
        assert_eq!(pixels.len(), 32 * 32 * 4);
        assert!(pixels.chunks(4).any(|p| p[3] > 0), "not blank");
        assert!(ico_png(ico, 7).is_none());
        assert!(ico_png(&[0, 0, 1], 32).is_none(), "a truncated file is not an icon");
    }
}
