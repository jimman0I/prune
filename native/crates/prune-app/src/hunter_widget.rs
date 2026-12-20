//! Hunter's crosshair: a small always-on-top window the person drags onto any
//! window to learn which program it belongs to (3.x `electron/hunterWidget.cjs`).
//!
//! The crosshair is a window of its own with its own message loop, on its own
//! thread. The person presses it, drags and lets go over a window. It hears
//! only its own mouse messages (the button stays captured while dragging), and
//! where it was dropped comes from the mouse-up message itself: nothing here
//! polls the pointer or the keyboard, reads input from other windows or
//! installs a hook, and `prune-core/tests/no_input_polling.rs` keeps it so.
//! Escape and the cross cancel; closing the window some other way (Alt+F4) is
//! a cancel too. On a drop it hides itself first, so it is not what the lookup
//! hits.
#![cfg(windows)]

use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BS_SOLID, BeginPaint, BitBlt, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateCompatibleBitmap, CreateCompatibleDC,
    CreateFontW, CreatePen, CreateRoundRectRgn, CreateSolidBrush, DEFAULT_CHARSET, DEFAULT_PITCH, DT_CENTER,
    DT_EDITCONTROL, DT_END_ELLIPSIS, DT_NOPREFIX, DT_WORDBREAK, DeleteDC, DeleteObject, DrawTextW, Ellipse, EndPaint,
    ExtCreatePen, FF_DONTCARE, FW_NORMAL, FillRect, GetStockObject, HGDIOBJ, InvalidateRect, LOGBRUSH, LineTo,
    MoveToEx, NULL_BRUSH, NULL_PEN, OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_ENDCAP_ROUND, PS_GEOMETRIC, PS_SOLID, PtInRect,
    RoundRect, SRCCOPY, SelectObject, SetBkMode, SetTextColor, SetWindowRgn, TRANSPARENT,
};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForSystem, SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture, SetFocus, VK_ESCAPE};
use windows::Win32::UI::WindowsAndMessaging::{
    CREATESTRUCTW, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWLP_USERDATA, GetClientRect,
    GetMessageW, GetWindowLongPtrW, IDC_ARROW, IDC_CROSS, LoadCursorW, MSG, PostMessageW, PostQuitMessage,
    RegisterClassExW, SPI_GETWORKAREA, SW_HIDE, SW_SHOW, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SetCursor,
    SetForegroundWindow, SetWindowLongPtrW, ShowWindow, SystemParametersInfoW, TranslateMessage, WM_APP, WM_CLOSE,
    WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_NCCREATE, WM_PAINT, WM_SETCURSOR,
    WNDCLASSEXW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{PCWSTR, w};

/// What the crosshair reports. Only these: it names no coordinates until a drop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// Let go outside the crosshair: the screen point, in physical pixels.
    Dropped { x: i32, y: i32 },
    /// Escape, the cross, or the window closed some other way.
    Cancelled,
    /// The window could not be made.
    Failed,
}

/// The crosshair's window, from outside: enough to close it.
#[derive(Debug, Clone, Default)]
pub struct Handle(Arc<AtomicIsize>);

const WM_CLOSE_QUIETLY: u32 = WM_APP + 1;

impl Handle {
    pub fn new() -> Self {
        Handle::default()
    }

    /// Closes the crosshair without reporting anything (the dialog already knows).
    pub fn close(&self) {
        let hwnd = self.0.swap(0, Ordering::SeqCst);
        if hwnd != 0 {
            // SAFETY: a window handle this process made; a stale one fails harmlessly.
            unsafe {
                let _ = PostMessageW(Some(HWND(hwnd as *mut _)), WM_CLOSE_QUIETLY, WPARAM(0), LPARAM(0));
            }
        }
    }

    pub fn is_open(&self) -> bool {
        self.0.load(Ordering::SeqCst) != 0
    }

    /// The window handle as a number (0 when closed), for tests.
    pub fn hwnd(&self) -> isize {
        self.0.load(Ordering::SeqCst)
    }
}

/// The crosshair's size, in device-independent pixels.
pub const WIDTH: i32 = 80;
pub const HEIGHT: i32 = 88;
/// The hint's longest length (3.x `LABEL_MAX`).
pub const LABEL_MAX: usize = 40;

/// One plain-text label: without control characters, trimmed and cut to
/// [`LABEL_MAX`], or the fallback (3.x `sanitizeLabel`).
pub fn sanitize_label(value: &str, fallback: &str) -> String {
    let clean: String = value.chars().filter(|c| !c.is_control()).collect();
    let clean: String = clean.trim().chars().take(LABEL_MAX).collect();
    if clean.is_empty() { fallback.to_owned() } else { clean }
}

/// Top centre of a work area, a little below its edge (3.x `widgetPosition`),
/// for a window of `size` pixels and a scale of `scale`.
pub fn position(work: (i32, i32, i32, i32), size: (i32, i32), scale: f32) -> (i32, i32) {
    let (left, top, right, _) = work;
    let x = left + (((right - left) - size.0) as f32 / 2.0).round() as i32;
    let y = top + (24.0 * scale).round() as i32;
    (x, y)
}

struct State<'a> {
    hint: Vec<u16>,
    emit: &'a dyn Fn(Event),
    scale: f32,
    dragging: bool,
    /// Windows is in light mode: the light crosshair.
    light: bool,
    /// An event has been sent: the window is closing, nothing more is said.
    done: bool,
}

fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF(u32::from(r) | (u32::from(g) << 8) | (u32::from(b) << 16))
}

fn lparam_point(lparam: LPARAM) -> POINT {
    // Signed 16-bit halves: with the button captured the pointer can be left
    // of or above the window.
    POINT { x: (lparam.0 & 0xFFFF) as i16 as i32, y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32 }
}

unsafe fn state<'a>(hwnd: HWND) -> Option<&'a mut State<'a>> {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut State<'a>;
    // SAFETY: set once at creation to a State that outlives the window.
    unsafe { ptr.as_mut() }
}

fn cancel_rect(scale: f32) -> RECT {
    let s = |v: f32| (v * scale).round() as i32;
    RECT { left: s(56.0), top: s(2.0), right: s(78.0), bottom: s(24.0) }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: a window procedure on the thread that made the window.
    unsafe {
        if msg == WM_NCCREATE {
            let create = &*(lparam.0 as *const CREATESTRUCTW);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize);
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let Some(st) = state(hwnd) else { return DefWindowProcW(hwnd, msg, wparam, lparam) };
        match msg {
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                paint(hwnd, st);
                LRESULT(0)
            }
            WM_SETCURSOR => {
                let cursor = LoadCursorW(None, if st.dragging { IDC_CROSS } else { IDC_ARROW }).ok();
                SetCursor(cursor);
                LRESULT(1)
            }
            WM_LBUTTONDOWN => {
                let p = lparam_point(lparam);
                if PtInRect(&cancel_rect(st.scale), p).as_bool() {
                    finish(hwnd, st, Event::Cancelled);
                } else {
                    st.dragging = true;
                    SetCapture(hwnd);
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                if st.dragging {
                    st.dragging = false;
                    let _ = ReleaseCapture();
                    let mut client = RECT::default();
                    let _ = GetClientRect(hwnd, &mut client);
                    let mut p = lparam_point(lparam);
                    if PtInRect(&client, p).as_bool() {
                        // Let go on the crosshair itself: nothing was chosen.
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    } else {
                        // The pointer at the time of the message, in screen
                        // pixels; hidden first so the crosshair is not what
                        // gets hit.
                        let _ = windows::Win32::Graphics::Gdi::ClientToScreen(hwnd, &mut p);
                        let _ = ShowWindow(hwnd, SW_HIDE);
                        finish(hwnd, st, Event::Dropped { x: p.x, y: p.y });
                    }
                }
                LRESULT(0)
            }
            WM_KEYDOWN if wparam.0 == usize::from(VK_ESCAPE.0) => {
                finish(hwnd, st, Event::Cancelled);
                LRESULT(0)
            }
            // Alt+F4, the system: a cancel.
            WM_CLOSE => {
                finish(hwnd, st, Event::Cancelled);
                LRESULT(0)
            }
            WM_CLOSE_QUIETLY => {
                st.done = true;
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

/// Tells the owner once, then closes.
unsafe fn finish(hwnd: HWND, st: &mut State, event: Event) {
    if !st.done {
        st.done = true;
        (st.emit)(event);
    }
    // A drop leaves the (hidden) window for the owner to close; anything else
    // closes now.
    if !matches!(event, Event::Dropped { .. }) {
        // SAFETY: this thread's own window.
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }
}

/// The crosshair's colours: 3.x's page, dark, and light when Windows is.
struct Colours {
    panel: COLORREF,
    edge: COLORREF,
    ink_soft: COLORREF,
    accent: COLORREF,
}

fn colours(light: bool) -> Colours {
    if light {
        Colours {
            panel: rgb(255, 255, 255),
            edge: rgb(217, 216, 214),
            ink_soft: rgb(87, 83, 78),
            accent: rgb(14, 116, 144),
        }
    } else {
        Colours {
            panel: rgb(19, 19, 22),
            edge: rgb(66, 66, 69),
            ink_soft: rgb(161, 161, 170),
            accent: rgb(6, 182, 212),
        }
    }
}

/// `over` at `alpha` (0 to 1) on `under`: the mark dims while it is held.
fn blend(over: COLORREF, under: COLORREF, alpha: f32) -> COLORREF {
    let (o, u) = (over.0, under.0);
    let mix = |shift: u32| {
        let (a, b) = (((o >> shift) & 0xFF) as f32, ((u >> shift) & 0xFF) as f32);
        (a * alpha + b * (1.0 - alpha)).round() as u8
    };
    rgb(mix(0), mix(8), mix(16))
}

unsafe fn paint(hwnd: HWND, st: &State) {
    // SAFETY: GDI objects made here are deleted here; the paint struct is
    // paired with its End.
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut client = RECT::default();
        let _ = GetClientRect(hwnd, &mut client);
        let (w, h) = (client.right, client.bottom);
        // Off screen, then one blit: no flicker while dragging.
        let mem = CreateCompatibleDC(Some(hdc));
        let bitmap = CreateCompatibleBitmap(hdc, w, h);
        let old_bitmap = SelectObject(mem, HGDIOBJ(bitmap.0));
        let s = |v: f32| (v * st.scale).round() as i32;
        let c = colours(st.light);

        // The window is the panel (3.x draws it 2 px inside a transparent
        // window; here the rounded region does the same job).
        let panel = CreateSolidBrush(c.panel);
        FillRect(mem, &client, panel);
        let _ = DeleteObject(HGDIOBJ(panel.0));
        let edge = CreatePen(PS_SOLID, 1, c.edge);
        let old_pen = SelectObject(mem, HGDIOBJ(edge.0));
        let old_brush = SelectObject(mem, GetStockObject(NULL_BRUSH));
        let _ = RoundRect(mem, 0, 0, w, h, s(32.0), s(32.0));

        // The mark (3.x's 40 px SVG): a ring, four ticks and a dot, 2 px
        // strokes with round caps; at 35 % while it is held.
        let ink = if st.dragging { blend(c.accent, c.panel, 0.35) } else { c.accent };
        let stroke = ExtCreatePen(
            PS_GEOMETRIC | PS_SOLID | PS_ENDCAP_ROUND,
            s(2.0).max(2) as u32,
            &LOGBRUSH { lbStyle: BS_SOLID, lbColor: ink, lbHatch: 0 },
            None,
        );
        SelectObject(mem, HGDIOBJ(stroke.0));
        // The SVG's box: 40 px, centred over the target at (40, 32).
        let (ox, oy) = (40.0 - 20.0, 32.0 - 20.0);
        let (cx, cy, r) = (s(ox + 20.0), s(oy + 20.0), s(11.0));
        let _ = Ellipse(mem, cx - r, cy - r, cx + r, cy + r);
        for (x0, y0, x1, y1) in
            [(20.0, 2.0, 20.0, 10.0), (20.0, 30.0, 20.0, 38.0), (2.0, 20.0, 10.0, 20.0), (30.0, 20.0, 38.0, 20.0)]
        {
            let _ = MoveToEx(mem, s(ox + x0), s(oy + y0), None);
            let _ = LineTo(mem, s(ox + x1), s(oy + y1));
        }
        let dot = CreateSolidBrush(ink);
        SelectObject(mem, HGDIOBJ(dot.0));
        SelectObject(mem, GetStockObject(NULL_PEN));
        let d = s(2.4);
        let _ = Ellipse(mem, cx - d, cy - d, cx + d, cy + d);
        let _ = DeleteObject(HGDIOBJ(dot.0));

        // The cross that cancels: 13 px glyph, soft ink.
        let cancel = CreatePen(PS_SOLID, 1, c.ink_soft);
        SelectObject(mem, HGDIOBJ(cancel.0));
        let (x0, y0, x1, y1) = (s(62.0), s(10.0), s(70.0), s(18.0));
        let _ = MoveToEx(mem, x0, y0, None);
        let _ = LineTo(mem, x1, y1);
        let _ = MoveToEx(mem, x1, y0, None);
        let _ = LineTo(mem, x0, y1);

        SelectObject(mem, old_brush);
        SelectObject(mem, old_pen);
        for pen in [edge, stroke, cancel] {
            let _ = DeleteObject(HGDIOBJ(pen.0));
        }

        // The hint under it: 10.5 px, at most two lines, 72 px wide, centred.
        let font = CreateFontW(
            -s(10.5),
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
            w!("Segoe UI"),
        );
        let old_font = SelectObject(mem, HGDIOBJ(font.0));
        SetBkMode(mem, TRANSPARENT);
        SetTextColor(mem, c.ink_soft);
        let mut rect = RECT { left: s(4.0), top: s(57.0), right: w - s(4.0), bottom: s(57.0 + 25.0) };
        let mut hint = st.hint.clone();
        DrawTextW(mem, &mut hint, &mut rect, DT_CENTER | DT_WORDBREAK | DT_END_ELLIPSIS | DT_NOPREFIX | DT_EDITCONTROL);
        SelectObject(mem, old_font);
        let _ = DeleteObject(HGDIOBJ(font.0));

        let _ = BitBlt(hdc, 0, 0, w, h, Some(mem), 0, 0, SRCCOPY);
        SelectObject(mem, old_bitmap);
        let _ = DeleteObject(HGDIOBJ(bitmap.0));
        let _ = DeleteDC(mem);
        let _ = EndPaint(hwnd, &ps);
    }
}

/// Opens the crosshair and runs its message loop until it closes. Blocks:
/// call it on a thread of its own. `handle` is filled in with the window so
/// the owner can close it; `emit` is told what happened, at most once.
pub fn run(hint: &str, handle: &Handle, emit: &dyn Fn(Event)) {
    // SAFETY: one window class and one window, both made and destroyed on this
    // thread; the state pointer outlives the window (it is on this frame).
    unsafe {
        // Physical pixels, so the point read at the drop lands on the window
        // the person saw, on a scaled display too.
        let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let scale = GetDpiForSystem() as f32 / 96.0;
        let class = w!("PruneHunterCrosshair");
        let instance = windows::Win32::System::LibraryLoader::GetModuleHandleW(PCWSTR::null()).ok();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(proc),
            hInstance: instance.map(Into::into).unwrap_or_default(),
            lpszClassName: class,
            ..Default::default()
        };
        // Registering twice (a second hunt) is fine: it fails and the class stays.
        let _ = RegisterClassExW(&wc);

        let size = ((WIDTH as f32 * scale).round() as i32, (HEIGHT as f32 * scale).round() as i32);
        let mut work = RECT::default();
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&raw mut work).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        let (x, y) = position((work.left, work.top, work.right, work.bottom), size, scale);

        let mut st = State {
            hint: hint.encode_utf16().collect(),
            emit,
            scale,
            dragging: false,
            light: crate::theme::os_prefers_light().unwrap_or(false),
            done: false,
        };
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class,
            w!("Prune Hunter"),
            WS_POPUP,
            x,
            y,
            size.0,
            size.1,
            None,
            None,
            instance.map(Into::into),
            Some((&raw mut st).cast()),
        );
        let Ok(hwnd) = hwnd else {
            emit(Event::Failed);
            return;
        };
        let radius = (14.0 * scale).round() as i32;
        SetWindowRgn(hwnd, Some(CreateRoundRectRgn(0, 0, size.0 + 1, size.1 + 1, radius * 2, radius * 2)), true);
        handle.0.store(hwnd.0 as isize, Ordering::SeqCst);
        let _ = ShowWindow(hwnd, SW_SHOW);
        // So Escape reaches it.
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(Some(hwnd));

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        handle.0.store(0, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_is_short_plain_text_or_the_fallback() {
        assert_eq!(sanitize_label("  Drag onto a window \u{7} ", "x"), "Drag onto a window");
        assert_eq!(sanitize_label("", "Cancel"), "Cancel");
        assert_eq!(sanitize_label("\u{1}\u{2}", "Cancel"), "Cancel");
        assert_eq!(sanitize_label(&"a".repeat(100), "x").chars().count(), LABEL_MAX);
    }

    #[test]
    fn it_sits_at_the_top_centre_of_the_work_area() {
        // 1920 wide, 80 px crosshair: left edge 920; 24 px down.
        assert_eq!(position((0, 0, 1920, 1040), (80, 88), 1.0), (920, 24));
        // A second monitor to the left keeps its own origin.
        assert_eq!(position((-1920, 0, 0, 1040), (80, 88), 1.0), (-1000, 24));
        // 150 %: the gap scales too.
        assert_eq!(position((0, 0, 2560, 1400), (120, 132), 1.5), (1220, 36));
    }

    #[test]
    fn the_cross_is_where_the_corner_is() {
        let r = cancel_rect(1.0);
        assert!(r.left > 40 && r.right <= WIDTH && r.top >= 0 && r.bottom < 40);
    }
}
