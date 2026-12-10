//! The observer: looks at the uninstaller's windows and acts on the
//! decider's answer (3.x's PowerShell `OBSERVER_SCRIPT`, here in process).
//!
//! Plain Win32 rather than UI Automation, as 3.x settled on: UI Automation
//! saw every button of a real MessageBox (the dialog NSIS and Inno use for
//! "Are you sure?") as an anonymous Pane. Every classic wizard (NSIS, Inno,
//! InstallShield, MFC, WinForms) is built from real child windows, so the
//! window class, the button style bits and the dialog control ID say what
//! each control is, in any language. MSAA's role fills in what the style
//! bits hide: WinForms draws its radios and check boxes as owner-drawn
//! buttons.
//!
//! Only windows of the started process and its descendants are touched.
//! Presses are POSTED (`BM_CLICK`), never sent: a Next that opens a
//! confirmation box would otherwise block this loop until the box closed,
//! the box it is meant to answer. An uninstaller that runs elevated above
//! an unelevated Prune cannot be pressed (UIPI); that is detected, and the
//! wizard is handed back with that reason.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::Duration;

use super::WizardEvent;
use super::decide::{Action, Handover, State, decide};

/// Stops the observer; dropping it does not, so a self-relaunching
/// uninstaller is still answered after the process Prune started exits.
pub struct Observer {
    stop: Arc<AtomicBool>,
}

impl Observer {
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

/// Answers the wizard of the uninstaller running as `root_pid` on a thread
/// of its own, until the process tree is gone, it hands over, or `stop`.
/// Best effort: whatever fails, the uninstaller runs as it would have.
pub fn start(root_pid: u32, events: Sender<WizardEvent>) -> Observer {
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);
    std::thread::spawn(move || run(root_pid, &events, &flag));
    Observer { stop }
}

fn run(root_pid: u32, events: &Sender<WizardEvent>, stop: &AtomicBool) {
    #[cfg(windows)]
    // SAFETY: COM for MSAA on this thread, balanced at the end.
    let initialized = unsafe {
        windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED).is_ok()
    };
    let self_elevated = crate::uninstall::elevate::is_elevated();
    let mut state = State::default();
    while !stop.load(Ordering::SeqCst) {
        let tree = crate::uninstall::foreground::descendants(&win::process_pairs(), root_pid);
        if tree.is_empty() {
            break;
        }
        let snapshot = win::snapshot(&tree, self_elevated);
        let (action, next) = decide(&snapshot, &state);
        state = next;
        let (act, id, label, window) = match action {
            Action::Wait => {
                std::thread::sleep(Duration::from_millis(700));
                continue;
            }
            Action::Handover { reason, window, hwnd } => {
                let _ = events.send(WizardEvent::Handover { reason, window });
                win::bring_forward(hwnd);
                break;
            }
            Action::Invoke { id, label, window } => ("invoke", id, label, window),
            Action::Select { id, label, window } => ("select", id, label, window),
            Action::Toggle { id, label, window } => ("toggle", id, label, window),
        };
        if win::click(&id) {
            let _ = events.send(WizardEvent::Answered { act: act.into(), label, window });
        } else {
            // A press Windows refused: hand it over rather than retry.
            let hwnd = snapshot.windows.iter().find(|w| w.title == window).map_or(0, |w| w.hwnd);
            let _ = events.send(WizardEvent::Handover { reason: Handover::Elevated, window });
            win::bring_forward(hwnd);
            break;
        }
        std::thread::sleep(Duration::from_millis(700));
    }
    #[cfg(windows)]
    if initialized {
        // SAFETY: paired with the CoInitializeEx above.
        unsafe { windows::Win32::System::Com::CoUninitialize() };
    }
}

#[cfg(windows)]
mod win {
    use std::collections::HashSet;

    use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WPARAM};
    use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
    use windows::Win32::System::Threading::{OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION};
    use windows::Win32::UI::Accessibility::{AccessibleObjectFromWindow, IAccessible};
    use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
    use windows::Win32::UI::WindowsAndMessaging::{
        ASFW_ANY, AllowSetForegroundWindow, EnumChildWindows, EnumWindows, GWL_STYLE, GetClassNameW, GetDlgCtrlID,
        GetWindowLongW, GetWindowThreadProcessId, IsWindowVisible, OBJID_CLIENT, PostMessageW, SMTO_ABORTIFHUNG,
        SW_RESTORE, SendMessageTimeoutW, SetForegroundWindow, ShowWindow, WM_GETTEXT, WM_GETTEXTLENGTH,
    };
    use windows::core::{BOOL, Interface};

    use crate::uninstall::wizard::decide::{Button, Choice, Snapshot, Window};

    const BM_GETCHECK: u32 = 0x00F0;
    const BM_CLICK: u32 = 0x00F5;
    const ES_READONLY: i32 = 0x0800;
    const STATE_SYSTEM_CHECKED: i32 = 0x10;

    pub fn process_pairs() -> Vec<(u32, u32)> {
        crate::uninstall::foreground::process_pairs()
    }

    unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
        // SAFETY: lparam is the Vec handed in by `list`.
        unsafe { (*(lparam.0 as *mut Vec<HWND>)).push(hwnd) };
        BOOL(1)
    }

    fn top_windows() -> Vec<HWND> {
        let mut found: Vec<HWND> = Vec::new();
        // SAFETY: the callback only pushes into `found`, which outlives it.
        unsafe {
            let _ = EnumWindows(Some(collect), LPARAM(&mut found as *mut Vec<HWND> as isize));
        }
        found
    }

    fn children(parent: HWND) -> Vec<HWND> {
        let mut found: Vec<HWND> = Vec::new();
        // SAFETY: as above.
        unsafe {
            let _ = EnumChildWindows(Some(parent), Some(collect), LPARAM(&mut found as *mut Vec<HWND> as isize));
        }
        found
    }

    fn class_of(h: HWND) -> String {
        let mut buf = [0u16; 256];
        // SAFETY: a fixed buffer.
        let n = unsafe { GetClassNameW(h, &mut buf) } as usize;
        String::from_utf16_lossy(&buf[..n.min(buf.len())])
    }

    fn send(h: HWND, msg: u32, wparam: usize, lparam: isize) -> Option<usize> {
        let mut result = 0usize;
        // SAFETY: a message with a timeout, to a window that may be hung.
        let ok = unsafe {
            SendMessageTimeoutW(h, msg, WPARAM(wparam), LPARAM(lparam), SMTO_ABORTIFHUNG, 500, Some(&mut result))
        };
        (ok.0 != 0).then_some(result)
    }

    fn text_of(h: HWND) -> String {
        let Some(len) = send(h, WM_GETTEXTLENGTH, 0, 0) else { return String::new() };
        let n = len.min(4000);
        let mut buf = vec![0u16; n + 1];
        let got = send(h, WM_GETTEXT, n + 1, buf.as_mut_ptr() as isize).unwrap_or(0);
        String::from_utf16_lossy(&buf[..got.min(n)])
    }

    /// MSAA role and state: 43 push button, 44 check box, 45 radio button;
    /// `(0, 0)` when the control will not say.
    fn role_of(h: HWND) -> (i32, i32) {
        let mut raw: *mut core::ffi::c_void = std::ptr::null_mut();
        // SAFETY: the out pointer receives an AddRef'd IAccessible or nothing.
        let ok = unsafe { AccessibleObjectFromWindow(h, OBJID_CLIENT.0 as u32, &IAccessible::IID, &mut raw) };
        if ok.is_err() || raw.is_null() {
            return (0, 0);
        }
        // SAFETY: owned from here; released on drop.
        let acc = unsafe { IAccessible::from_raw(raw) };
        let me = windows::Win32::System::Variant::VARIANT::from(0i32);
        // SAFETY: plain property reads.
        let role = unsafe { acc.get_accRole(&me) }.ok().and_then(|v| i32::try_from(&v).ok()).unwrap_or(0);
        let state = unsafe { acc.get_accState(&me) }.ok().and_then(|v| i32::try_from(&v).ok()).unwrap_or(0);
        (role, state)
    }

    /// Runs elevated, or its token cannot even be read (SYSTEM, protected):
    /// above us either way.
    fn is_elevated(pid: u32) -> bool {
        // SAFETY: handles opened and closed here.
        unsafe {
            let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return true };
            let mut token = HANDLE::default();
            let answer = if OpenProcessToken(process, TOKEN_QUERY, &mut token).is_err() {
                true
            } else {
                let mut info = TOKEN_ELEVATION::default();
                let mut len = 0u32;
                let read = GetTokenInformation(
                    token,
                    TokenElevation,
                    Some(&mut info as *mut _ as *mut _),
                    size_of::<TOKEN_ELEVATION>() as u32,
                    &mut len,
                );
                let _ = CloseHandle(token);
                read.is_err() || info.TokenIsElevated != 0
            };
            let _ = CloseHandle(process);
            answer
        }
    }

    pub fn snapshot(tree: &HashSet<u32>, self_elevated: bool) -> Snapshot {
        let mut windows = Vec::new();
        for top in top_windows() {
            let mut owner = 0u32;
            // SAFETY: plain queries on enumerated handles.
            let visible = unsafe {
                GetWindowThreadProcessId(top, Some(&mut owner));
                IsWindowVisible(top).as_bool()
            };
            if !visible || !tree.contains(&owner) {
                continue;
            }
            let mut w = Window {
                hwnd: top.0 as isize,
                title: text_of(top),
                class_name: class_of(top),
                // SAFETY: as above.
                enabled: unsafe { IsWindowEnabled(top).as_bool() },
                cannot_control: !self_elevated && is_elevated(owner),
                ..Window::default()
            };
            for h in children(top) {
                // SAFETY: as above.
                let (visible, enabled, style) = unsafe {
                    (IsWindowVisible(h).as_bool(), IsWindowEnabled(h).as_bool(), GetWindowLongW(h, GWL_STYLE))
                };
                if !visible {
                    continue;
                }
                let class = class_of(h).to_lowercase();
                let text = text_of(h);
                if class.contains("button") {
                    let (role, state) = role_of(h);
                    let kind = match role {
                        44 => 3,
                        45 => 9,
                        43 => 0,
                        _ => style & 0x0F,
                    };
                    if kind == 7 {
                        continue; // a group box
                    }
                    let id = (h.0 as isize).to_string();
                    // SAFETY: as above.
                    let automation_id = unsafe { GetDlgCtrlID(h) }.to_string();
                    let checked = || send(h, BM_GETCHECK, 0, 0) == Some(1) || state & STATE_SYSTEM_CHECKED != 0;
                    match kind {
                        2 | 3 | 5 | 6 => w.checkboxes.push(Choice { id, name: text, checked: checked(), enabled }),
                        4 | 9 => w.radios.push(Choice { id, name: text, checked: checked(), enabled }),
                        _ => w.buttons.push(Button { id, name: text, automation_id, enabled }),
                    }
                } else if class.contains("edit") {
                    if style & ES_READONLY == 0 && enabled {
                        w.edits += 1;
                    }
                } else if !text.is_empty() {
                    w.texts.push(text);
                }
            }
            windows.push(w);
        }
        Snapshot { windows }
    }

    /// Posts a click; false when Windows refused the message.
    pub fn click(id: &str) -> bool {
        let Ok(raw) = id.parse::<isize>() else { return false };
        // SAFETY: a post to a window of the uninstaller's tree.
        unsafe { PostMessageW(Some(HWND(raw as *mut _)), BM_CLICK, WPARAM(0), LPARAM(0)) }.is_ok()
    }

    pub fn bring_forward(hwnd: isize) {
        if hwnd == 0 {
            return;
        }
        let h = HWND(hwnd as *mut _);
        // SAFETY: plain window calls.
        unsafe {
            let _ = AllowSetForegroundWindow(ASFW_ANY);
            let _ = ShowWindow(h, SW_RESTORE);
            let _ = SetForegroundWindow(h);
        }
    }
}

#[cfg(not(windows))]
mod win {
    use std::collections::HashSet;

    use crate::uninstall::wizard::decide::Snapshot;

    pub fn process_pairs() -> Vec<(u32, u32)> {
        Vec::new()
    }
    pub fn snapshot(_: &HashSet<u32>, _: bool) -> Snapshot {
        Snapshot::default()
    }
    pub fn click(_: &str) -> bool {
        false
    }
    pub fn bring_forward(_: isize) {}
}
