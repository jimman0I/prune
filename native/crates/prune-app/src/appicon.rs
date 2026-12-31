//! The app's icon: four to pick from.
//!
//! Today's icon is a picture, so its shape is kept by recolouring the pixels
//! of its leaf to the accent and leaving the navy circle alone. The one-colour
//! ones are vectors and take the colour of what is behind them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};

use iced::widget::image::Handle;
use prune_core::accent::Accent;
use prune_core::settings::Settings;
use prune_core::startup::shortcut;
use resvg::{tiny_skia, usvg};
use serde_json::Value;

use crate::tray::decode_png_rgba;

/// Where the choice is kept in `settings.json`.
pub const KEY: &str = "appIcon";

/// The sizes an icon file of ours holds.
pub const SIZES: [u32; 6] = [16, 24, 32, 48, 64, 256];

/// Near black, for a light taskbar.
const DARK_INK: [u8; 3] = [23, 23, 26];

/// The icon Prune ships with, as a file and as a picture.
static SHIPPED_ICO: &[u8] = include_bytes!("../../../../electron/build/icon.ico");
static SHIPPED_PNG: &[u8] = include_bytes!("../../../../electron/build/icon.png");
static LINES: &str = include_str!("../assets/icon/prune-white-lines.svg");
static SOLID: &str = include_str!("../assets/icon/prune-white-solid.svg");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Design {
    #[default]
    Today,
    WhiteLines,
    WhiteSolid,
    DarkSolid,
}

impl Design {
    /// In the order they are shown.
    pub const ALL: [Design; 4] = [Design::Today, Design::WhiteLines, Design::WhiteSolid, Design::DarkSolid];

    /// How it is kept in `settings.json`.
    pub fn word(self) -> &'static str {
        match self {
            Design::Today => "today",
            Design::WhiteLines => "lines",
            Design::WhiteSolid => "solid",
            Design::DarkSolid => "dark",
        }
    }

    /// The choice in `settings`; anything unknown is today's.
    pub fn of(settings: &Settings) -> Design {
        let word = settings.rest.get(KEY).and_then(Value::as_str);
        Design::ALL.into_iter().find(|d| Some(d.word()) == word).unwrap_or_default()
    }

    /// White on a dark taskbar and near black on a light one.
    pub fn follows_background(self) -> bool {
        matches!(self, Design::WhiteLines | Design::WhiteSolid)
    }
}

/// One icon as it is to be drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Look {
    pub design: Design,
    /// `None`: teal, as drawn.
    pub accent: Option<[u8; 3]>,
    /// What it sits on is light.
    pub light: bool,
}

/// The accent an icon is drawn in; `None` for teal, which is how it is drawn.
pub fn accent_of(settings: &Settings) -> Option<[u8; 3]> {
    let accent = Accent::of(settings);
    (accent != Accent::Teal).then(|| accent.tones(true).accent)
}

/// The side of the pictures shown inside Prune.
const SHOWN: u32 = 64;

/// The icon as a picture for a view. Kept, as a view is built every frame.
pub fn picture(look: Look) -> Handle {
    static MADE: LazyLock<Mutex<HashMap<Look, Handle>>> = LazyLock::new(Mutex::default);
    let mut made = MADE.lock().unwrap_or_else(PoisonError::into_inner);
    made.entry(look).or_insert_with(|| Handle::from_rgba(SHOWN, SHOWN, pixels(look, SHOWN))).clone()
}

/// The shortcuts to Prune Windows may have for this person: Start menu,
/// desktop and the taskbar's pins.
pub fn own_shortcuts() -> Vec<PathBuf> {
    let under = |name: &str, rest: &str| std::env::var_os(name).map(|root| PathBuf::from(root).join(rest));
    [
        under("APPDATA", r"Microsoft\Windows\Start Menu\Programs\Prune.lnk"),
        under("APPDATA", r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar\Prune.lnk"),
        under("USERPROFILE", r"Desktop\Prune.lnk"),
        under("OneDrive", r"Desktop\Prune.lnk"),
        under("ProgramData", r"Microsoft\Windows\Start Menu\Programs\Prune.lnk"),
        under("PUBLIC", r"Desktop\Prune.lnk"),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// What the files of the icons made here start with.
const MADE_HERE: &str = "appicon-";

/// Gives each of `shortcuts` that starts `exe` the icon of `look`, from a file
/// written in `dir`. Teal of today's is the program's own, so they get that.
/// A shortcut to anything else is left alone.
pub fn point_shortcuts(shortcuts: &[PathBuf], exe: &Path, dir: &Path, look: Look) {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _held = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    let exe = exe.display().to_string();
    let file = if look.design == Design::Today && look.accent.is_none() {
        None
    } else {
        // A name of its own for each look: Windows keeps the picture it read
        // from a file it has seen.
        let [r, g, b] = look.accent.unwrap_or_default();
        let accent = look.accent.map_or("teal".to_owned(), |_| format!("{r:02x}{g:02x}{b:02x}"));
        let light = if look.light { "light" } else { "dark" };
        let path = dir.join(format!("{MADE_HERE}{}-{accent}-{light}.ico", look.design.word()));
        if !path.is_file() && (std::fs::create_dir_all(dir).is_err() || std::fs::write(&path, ico(look)).is_err()) {
            return;
        }
        Some(path)
    };
    let wanted = file.as_ref().map_or_else(|| exe.clone(), |f| f.display().to_string());
    // Windows keeps a folder's long name in a shortcut, and a program can be
    // started by its short one, so the file is compared, not only the words.
    let on_disk = std::fs::canonicalize(&exe).ok();
    let this_copy = |target: &str| {
        target.eq_ignore_ascii_case(&exe) || (on_disk.is_some() && std::fs::canonicalize(target).ok() == on_disk)
    };
    let mut changed = false;
    for path in shortcuts.iter().filter(|p| p.is_file()) {
        let path = path.display().to_string();
        let Some(found) = shortcut::read(&path) else { continue };
        if !this_copy(&found.target) {
            continue;
        }
        // One nobody gave a picture already shows the program's.
        let has = if found.icon.0.is_empty() { &exe } else { &found.icon.0 };
        if !has.eq_ignore_ascii_case(&wanted) {
            changed |= shortcut::set_icon(&path, &wanted, 0).is_ok();
        }
    }
    let stale = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|entry| entry.path()).filter(|p| {
        let ours = p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(MADE_HERE));
        ours && Some(p) != file.as_ref()
    });
    stale.for_each(|p| {
        let _ = std::fs::remove_file(p);
    });
    if changed {
        refresh_shell();
    }
}

/// Tells Explorer that pictures changed, so it reads them again now.
fn refresh_shell() {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
        // SAFETY: this event takes no items.
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
    }
}

/// Puts `look` on the window `hwnd`, small for its corner and big for the
/// taskbar and Alt+Tab. Windows takes a PNG as an icon's data.
#[cfg(windows)]
pub fn set_window_icons(hwnd: isize, look: Look) {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateIconFromResourceEx, DestroyIcon, HICON, ICON_BIG, ICON_SMALL, LR_DEFAULTCOLOR, SendMessageW, WM_SETICON,
    };
    /// The ones made last, to destroy once they are replaced.
    static HELD: Mutex<[isize; 2]> = Mutex::new([0; 2]);

    let window = HWND(hwnd as *mut core::ffi::c_void);
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    for (slot, (kind, size)) in [(ICON_SMALL, 32), (ICON_BIG, 64)].into_iter().enumerate() {
        let data = png_of(&pixels(look, size), size);
        // SAFETY: `data` is a whole PNG; the handle is Windows' own, and the
        // one it replaces is destroyed only after the window has the new one.
        unsafe {
            let Ok(icon) = CreateIconFromResourceEx(&data, true, 0x0003_0000, 0, 0, LR_DEFAULTCOLOR) else {
                continue;
            };
            let kind = Some(WPARAM(kind as usize));
            SendMessageW(window, WM_SETICON, kind, Some(LPARAM(icon.0 as isize)));
            let before = std::mem::replace(&mut held[slot], icon.0 as isize);
            if before != 0 {
                let _ = DestroyIcon(HICON(before as *mut core::ffi::c_void));
            }
        }
    }
}

/// `size` by `size` straight RGBA.
pub fn pixels(look: Look, size: u32) -> Vec<u8> {
    match look.design {
        Design::Today => today(look.accent, size),
        Design::WhiteLines => tinted(LINES, ink(look.light), size),
        Design::WhiteSolid => tinted(SOLID, ink(look.light), size),
        Design::DarkSolid => tinted(SOLID, DARK_INK, size),
    }
}

/// A Windows icon file holding every size of [`SIZES`].
pub fn ico(look: Look) -> Vec<u8> {
    if look.design == Design::Today && look.accent.is_none() {
        return SHIPPED_ICO.to_vec();
    }
    let pictures: Vec<(u32, Vec<u8>)> = SIZES.iter().map(|&size| (size, png_of(&pixels(look, size), size))).collect();
    let mut out = vec![0, 0, 1, 0, pictures.len() as u8, 0];
    let mut offset = (6 + 16 * pictures.len()) as u32;
    for (size, data) in &pictures {
        // A stored side of 0 means 256.
        let side = if *size >= 256 { 0 } else { *size as u8 };
        out.extend([side, side, 0, 0, 1, 0, 32, 0]);
        out.extend((data.len() as u32).to_le_bytes());
        out.extend(offset.to_le_bytes());
        offset += data.len() as u32;
    }
    pictures.into_iter().for_each(|(_, data)| out.extend(data));
    out
}

fn png_of(rgba: &[u8], size: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, size, size);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    // Writing to memory fails only on a wrong length, which this cannot be.
    let written = encoder.write_header().and_then(|mut w| w.write_image_data(rgba));
    debug_assert!(written.is_ok());
    out
}

fn ink(light: bool) -> [u8; 3] {
    if light { DARK_INK } else { [255; 3] }
}

/// A vector at `size`, straight RGBA.
fn drawn(svg: &str, size: u32) -> Vec<u8> {
    let empty = || vec![0; (size * size * 4) as usize];
    let Ok(tree) = usvg::Tree::from_str(svg, &usvg::Options::default()) else { return empty() };
    let Some(mut map) = tiny_skia::Pixmap::new(size, size) else { return empty() };
    let scale = size as f32 / tree.size().width();
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut map.as_mut());
    map.pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect()
}

/// A drawing's shape in one colour.
fn tinted(svg: &str, ink: [u8; 3], size: u32) -> Vec<u8> {
    let mut rgba = drawn(svg, size);
    for pixel in rgba.as_chunks_mut::<4>().0 {
        let colour = if pixel[3] == 0 { [0; 3] } else { ink };
        pixel[..3].copy_from_slice(&colour);
    }
    rgba
}

/// Today's icon at `size`, its leaf in `accent`.
fn today(accent: Option<[u8; 3]>, size: u32) -> Vec<u8> {
    let Some((mut rgba, width, _)) = decode_png_rgba(SHIPPED_PNG) else { return vec![0; (size * size * 4) as usize] };
    if let Some(accent) = accent {
        rgba.as_chunks_mut::<4>().0.iter_mut().for_each(|pixel| recolour(pixel, accent));
    }
    shrink(&rgba, width, size)
}

/// Moves a pixel of the teal leaf to `accent`, as far as it is leaf: an edge
/// pixel is part navy. The leaf's two halves stay a light one and a dark one.
fn recolour(pixel: &mut [u8], accent: [u8; 3]) {
    const LIGHT: [f32; 3] = [54.0, 202.0, 205.0];
    const DARK: [f32; 3] = [19.0, 163.0, 166.0];
    let [r, g] = [f32::from(pixel[0]), f32::from(pixel[1])];
    // The navy has green and red close; the teal has them far apart.
    let leaf = ((g - r - 24.0) / 86.0).clamp(0.0, 1.0);
    if leaf == 0.0 {
        return;
    }
    let light = ((g - DARK[1]) / (LIGHT[1] - DARK[1])).clamp(0.0, 1.0);
    for i in 0..3 {
        let was = DARK[i] + (LIGHT[i] - DARK[i]) * light;
        let base = f32::from(accent[i]);
        let is = base + (255.0 - base) * 0.18 * light;
        pixel[i] = (f32::from(pixel[i]) + leaf * (is - was)).round().clamp(0.0, 255.0) as u8;
    }
}

/// A square picture made smaller: each new pixel is the mean of what it
/// covers, weighted by how much of each old one that is and how solid it is.
fn shrink(rgba: &[u8], from: u32, to: u32) -> Vec<u8> {
    if from == to {
        return rgba.to_vec();
    }
    let step = from as f32 / to as f32;
    let covered = |at: u32| {
        let (start, end) = (at as f32 * step, (at + 1) as f32 * step);
        (start as u32..(end.ceil() as u32).min(from)).map(move |i| {
            let part = (end.min((i + 1) as f32) - start.max(i as f32)).max(0.0);
            (i, part)
        })
    };
    let mut out = Vec::with_capacity((to * to * 4) as usize);
    for y in 0..to {
        for x in 0..to {
            let (mut colour, mut alpha, mut area) = ([0.0f32; 3], 0.0f32, 0.0f32);
            for (sy, wy) in covered(y) {
                for (sx, wx) in covered(x) {
                    let i = ((sy * from + sx) * 4) as usize;
                    let weight = wx * wy;
                    let solid = weight * f32::from(rgba[i + 3]);
                    (0..3).for_each(|c| colour[c] += solid * f32::from(rgba[i + c]));
                    alpha += solid;
                    area += weight;
                }
            }
            out.extend(colour.map(|c| if alpha > 0.0 { (c / alpha).round() as u8 } else { 0 }));
            out.push((alpha / area).round() as u8);
        }
    }
    out
}
