//! The crosshair window, driven by its own messages: what it reports for
//! Escape, the cross, a drop on a window, a release on itself and a close from
//! outside. It really opens (for a moment, at the top of the screen).
#![cfg(windows)]

use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use prune_app::hunter_widget::{Event, Handle, run};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowRect, PostMessageW, WM_CLOSE, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP,
};

const VK_ESCAPE: usize = 0x1B;

struct Open {
    handle: Handle,
    events: Receiver<Event>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Open {
    fn new() -> Open {
        let handle = Handle::new();
        let (tx, events) = channel();
        let h = handle.clone();
        let thread = std::thread::spawn(move || run("Drag onto a window", &h, &|e| tx.send(e).unwrap()));
        let started = Instant::now();
        while !handle.is_open() {
            assert!(started.elapsed() < Duration::from_secs(5), "the crosshair never opened");
            std::thread::sleep(Duration::from_millis(10));
        }
        Open { handle, events, thread: Some(thread) }
    }

    fn hwnd(&self) -> HWND {
        HWND(self.handle.hwnd() as *mut _)
    }

    fn post(&self, msg: u32, wparam: usize, x: i32, y: i32) {
        let lparam = ((y as u32 & 0xFFFF) << 16) | (x as u32 & 0xFFFF);
        // SAFETY: a window this test opened.
        unsafe { PostMessageW(Some(self.hwnd()), msg, WPARAM(wparam), LPARAM(lparam as isize)).unwrap() };
    }

    fn next(&self) -> Option<Event> {
        self.events.recv_timeout(Duration::from_secs(3)).ok()
    }

    fn rect(&self) -> RECT {
        let mut r = RECT::default();
        // SAFETY: a window this test opened.
        unsafe { GetWindowRect(self.hwnd(), &mut r).unwrap() };
        r
    }

    /// The thread has ended: the window is gone.
    fn finished(mut self) -> bool {
        let t = self.thread.take().unwrap();
        let started = Instant::now();
        while !t.is_finished() {
            if started.elapsed() > Duration::from_secs(3) {
                return false;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        t.join().is_ok()
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        self.handle.close();
    }
}

#[test]
fn escape_cancels_and_closes() {
    let c = Open::new();
    c.post(WM_KEYDOWN, VK_ESCAPE, 0, 0);
    assert_eq!(c.next(), Some(Event::Cancelled));
    assert!(c.finished());
}

#[test]
fn the_cross_in_the_corner_cancels() {
    let c = Open::new();
    // The cross sits in the top-right corner (about 66, 12 at 100 %); scaled
    // displays scale it, so aim at the corner's own proportion.
    let r = c.rect();
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    c.post(WM_LBUTTONDOWN, 1, w * 66 / 80, h * 12 / 88);
    assert_eq!(c.next(), Some(Event::Cancelled));
    assert!(c.finished());
}

#[test]
fn closing_it_some_other_way_is_a_cancel_and_says_so_once() {
    let c = Open::new();
    c.post(WM_CLOSE, 0, 0, 0);
    assert_eq!(c.next(), Some(Event::Cancelled));
    assert_eq!(c.next(), None, "told once");
    assert!(c.finished());
}

#[test]
fn letting_go_outside_reports_the_screen_point_and_hides() {
    let c = Open::new();
    let r = c.rect();
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    // Press on the mark, then release 300 px below and 40 px left of the
    // window: a client point outside it, which is a screen point we can name.
    c.post(WM_LBUTTONDOWN, 1, w / 2, h * 34 / 88);
    c.post(WM_LBUTTONUP, 0, -40, h + 300);
    assert_eq!(c.next(), Some(Event::Dropped { x: r.left - 40, y: r.top + h + 300 }));
    assert_eq!(c.next(), None, "one event");
    // Hidden, but still the owner's to close.
    assert!(c.handle.is_open());
    c.handle.close();
    assert!(c.finished());
}

#[test]
fn letting_go_on_the_crosshair_itself_chooses_nothing() {
    let c = Open::new();
    let r = c.rect();
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    c.post(WM_LBUTTONDOWN, 1, w / 2, h * 34 / 88);
    c.post(WM_LBUTTONUP, 0, w / 2, h / 2);
    assert_eq!(c.next(), None, "still waiting");
    assert!(c.handle.is_open());
    // And it can still be used: a real drop afterwards counts.
    c.post(WM_LBUTTONDOWN, 1, w / 2, h * 34 / 88);
    c.post(WM_LBUTTONUP, 0, w + 200, h / 2);
    assert_eq!(c.next(), Some(Event::Dropped { x: r.left + w + 200, y: r.top + h / 2 }));
    c.handle.close();
    assert!(c.finished());
}

#[test]
fn the_owner_can_close_it_without_a_word() {
    let c = Open::new();
    c.handle.close();
    assert_eq!(c.next(), None, "nothing is announced to the one who closed it");
    assert!(c.finished());
}
