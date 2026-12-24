//! Every row's real icon (`services/programIcons.js`, `iconSource.js`,
//! `iconExtract.js`, `genericIcon.js`, `iconTypeFallback.js`,
//! `msiProductIcon.js`, `packageIcons.js`).
//!
//! Where an icon comes from, in descending order of how likely it is to be the
//! one a person would recognise: the DisplayIcon the vendor registered; the
//! real binary in InstallLocation (what rescues Discord and Epic, which
//! register none); the uninstaller; Windows Installer's `ProductIcon`. The
//! order matters more than it looks: with the uninstaller second, Discord got
//! no icon at all, because Squirrel's Update.exe satisfied the fallback and
//! then turned out to carry none.

use std::collections::HashMap;
use std::path::Path;

use serde_json::Value;

use super::model::Program;
use super::paths::{IconSource, icon_source_for, icon_source_from_uninstaller, pack_product_code, product_code_from};
use super::versions::find_main_executable;

/// Straight (not premultiplied) RGBA, row by row.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IconImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// What a row draws: a bitmap, or an SVG the renderer rasterizes at the size
/// it needs (some extensions only ship an SVG).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowIcon {
    Raster(IconImage),
    Svg(Vec<u8>),
}

/* ----------------------------------------------------- the pure decisions */

/// File types whose icon lives inside the file, so the shell's answer for the
/// TYPE is worth nothing: the shell's icon for ".exe" is one generic glyph,
/// and on the startup screen it made two unrelated programs byte-identical.
/// Exactly 3.x's list: a `.lnk` is NOT on it, so a shortcut whose own icon
/// cannot be read falls back to the shell's shortcut glyph, as in 3.x.
const OWN_ICON_TYPES: [&str; 10] = [".exe", ".dll", ".com", ".scr", ".cpl", ".ocx", ".ico", ".mun", ".msi", ".msp"];

/// The extension a file-type icon can usefully be asked for, or `None`
/// (a script is "what a batch file looks like"; `hosts` has no type at all).
pub fn type_icon_extension(path: &str) -> Option<String> {
    let dot = path.rfind('.')?;
    let ext = &path[dot..];
    let valid =
        (2..=13).contains(&ext.len()) && ext[1..].bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    let ext = ext.to_lowercase();
    (valid && !path[dot..].contains(['\\', '/']) && !OWN_ICON_TYPES.contains(&ext.as_str())).then_some(ext)
}

/// `C:\ProgramData\Package Cache` is where WiX keeps the bootstrapper it was
/// installed from, one GUID-named folder per bundle.
pub fn is_bootstrapper_path(path: &str) -> bool {
    path.to_lowercase().replace('/', "\\").contains("\\package cache\\")
}

fn is_version_token(token: &str) -> bool {
    let body = token.strip_prefix('v').unwrap_or(token);
    !body.is_empty() && body.split('.').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

fn is_architecture_token(token: &str) -> bool {
    matches!(token, "x64" | "x86" | "amd64" | "arm64" | "win32" | "32-bit" | "64-bit")
}

/// The product a name belongs to, with version and architecture removed. Only
/// used to ask one question: do the programs sharing a picture belong to one
/// product or several? ".NET" is dotted and is a product, so version-ness is
/// digits and dots only.
pub fn product_family(name: &str) -> String {
    let text = name.trim();
    if text.is_empty() {
        return String::new();
    }
    let without_suffix = before_dash_suffix(text);
    let stripped = strip_parentheses(without_suffix);
    let tokens: Vec<String> = stripped
        .to_lowercase()
        .split_whitespace()
        .flat_map(|t| {
            // "7.6.5.0-x64" arrives as one token: split a version welded to an architecture.
            match t.rsplit_once('-') {
                Some((head, arch)) if matches!(arch, "x64" | "x86" | "amd64" | "arm64" | "win32") => {
                    vec![head.to_owned(), arch.to_owned()]
                }
                _ => vec![t.to_owned()],
            }
        })
        .filter(|t| !t.is_empty() && !is_version_token(t) && !is_architecture_token(t))
        .collect();
    let family = tokens.join(" ");
    if family.is_empty() { text.to_lowercase() } else { family }
}

/// `text.split(/\s+-\s+/)[0]`: everything before the first hyphen that has
/// whitespace on both sides, with the whitespace before it dropped too.
fn before_dash_suffix(text: &str) -> &str {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    for i in 1..chars.len().saturating_sub(1) {
        if chars[i].1 == '-' && chars[i - 1].1.is_whitespace() && chars[i + 1].1.is_whitespace() {
            let mut first = i - 1;
            while first > 0 && chars[first - 1].1.is_whitespace() {
                first -= 1;
            }
            return &text[..chars[first].0];
        }
    }
    text
}

/// `replace(/\([^)]*\)/g, ' ')`: each "(" up to the FIRST ")" after it, so
/// nesting is not tracked (as in 3.x) and an unclosed "(" is left alone.
fn strip_parentheses(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('(') {
        let Some(close) = rest[open..].find(')') else { break };
        out.push_str(&rest[..open]);
        out.push(' ');
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    out
}

/// One extracted picture of one program, for judging whether it identifies it.
pub struct IconEntry<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub path: &'a str,
    pub picture: u64,
}

/// The ids whose icon should be thrown away: nineteen programs here (every
/// Visual C++ redistributable, .NET runtime and SDK) rendered as one
/// byte-identical WiX setup glyph, each row claiming to be the other
/// eighteen. Two signals, and BOTH must fire: the picture came from an
/// installer (not from the product's own folder), and the programs sharing it
/// are not versions or architectures of one product. A picture that fails
/// either test is kept, because this removes icons and an uncertain case must
/// end with the icon still there.
pub fn generic_icon_ids(entries: &[IconEntry]) -> std::collections::HashSet<String> {
    let mut groups: HashMap<u64, Vec<&IconEntry>> = HashMap::new();
    for entry in entries {
        groups.entry(entry.picture).or_default().push(entry);
    }
    let mut rejected = std::collections::HashSet::new();
    for members in groups.values().filter(|m| m.len() >= 2) {
        if !members.iter().all(|m| is_bootstrapper_path(m.path)) {
            continue;
        }
        let families: std::collections::HashSet<String> = members.iter().map(|m| product_family(m.name)).collect();
        if families.len() >= 2 {
            rejected.extend(members.iter().map(|m| m.id.to_owned()));
        }
    }
    rejected
}

/// The best available file for a declared Store logo. A manifest names
/// "Assets\PaintAppList.png", and that exact file frequently does not exist:
/// Windows ships only the scaled and target-size variants beside it, so the
/// declared name is a stem to match against. "unplated" drops the coloured tile
/// behind the glyph, which suits a list row.
pub fn pick_logo_file(declared: &str, available: &[String]) -> Option<String> {
    if declared.is_empty() || available.is_empty() {
        return None;
    }
    let wanted = declared.rsplit(['\\', '/']).next().unwrap_or(declared);
    if let Some(exact) = available.iter().find(|n| n.eq_ignore_ascii_case(wanted)) {
        return Some(exact.clone());
    }
    // Node's extname: the last dot counts unless it is the first character.
    let stem = match wanted.rfind('.') {
        Some(dot) if dot > 0 => &wanted[..dot],
        _ => wanted,
    }
    .to_lowercase();
    let variants: Vec<&String> =
        available.iter().filter(|n| n.to_lowercase().starts_with(&format!("{stem}."))).collect();
    for qualifier in ["targetsize-32", "targetsize-48", "targetsize-24", "targetsize-16", "scale-100", "scale-200"] {
        let has = |n: &&String, extra: bool| {
            let l = n.to_lowercase();
            l.contains(qualifier) && (!extra || l.contains("unplated"))
        };
        if let Some(v) = variants.iter().find(|n| has(n, true)).or_else(|| variants.iter().find(|n| has(n, false))) {
            return Some((*v).clone());
        }
    }
    variants.first().map(|v| (*v).clone())
}

/// An extension's icon from its manifest `icons` map (keyed by pixel size as
/// strings): the size closest to 48, and on a tie the LARGER, because 64
/// scales down to a 20 px row cleanly and 32 scaled up does not.
pub fn pick_extension_icon(icons: &Value) -> Option<String> {
    let mut sizes: Vec<(f64, &str)> = icons
        .as_object()?
        .iter()
        .filter_map(|(k, v)| {
            let size = k.trim().parse::<f64>().ok().filter(|n| n.is_finite())?;
            Some((size, v.as_str().filter(|p| !p.is_empty())?))
        })
        .collect();
    sizes.sort_by(|a, b| (a.0 - 48.0).abs().total_cmp(&(b.0 - 48.0).abs()).then(b.0.total_cmp(&a.0)));
    sizes.first().map(|(_, p)| (*p).to_owned())
}

/* -------------------------------------------------------- resolving sources */

/// Where each program's icon comes from, in the four-step order. `msi` maps a
/// product code to the file Windows Installer cached for it.
pub fn icon_source_ladder(program: &Program, msi: &HashMap<String, IconSource>) -> Option<IconSource> {
    icon_source_for(program)
        .or_else(|| {
            let location = program.install_location.as_deref()?;
            find_main_executable(location, &program.name).map(|path| IconSource { path, index: 0 })
        })
        .or_else(|| icon_source_from_uninstaller(program))
        .or_else(|| msi.get(&product_code_from(program.uninstall_string.as_deref()?)?).cloned())
}

/// A `ProductIcon` value, in `msiProductIcon.js`'s order, which is not
/// `parse_icon_source`'s: trim, strip one quote at each end, THEN take the
/// `,N` index off the end, then trim. So `"C:\x.ico",0` keeps a stray quote on
/// the path (3.x drops that icon as a missing file) and `"C:\x.ico,0"` is
/// path and index 0.
pub fn parse_product_icon(raw: &str) -> Option<IconSource> {
    let text = raw.trim();
    let text = text.strip_prefix('"').unwrap_or(text);
    let text = text.strip_suffix('"').unwrap_or(text);
    let mut path = text;
    let mut index = 0;
    if let Some(comma) = text.rfind(',') {
        let tail = text[comma + 1..].trim();
        let digits = tail.strip_prefix('-').unwrap_or(tail);
        if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
            index = tail.parse().unwrap_or(0);
            path = &text[..comma];
        }
    }
    let path = path.trim();
    (!path.is_empty()).then(|| IconSource { path: path.to_owned(), index })
}

/// The icon Windows Installer registered for each MSI product, from
/// `HKLM\SOFTWARE\Classes\Installer\Products\<packed code>\ProductIcon`. A path
/// that is no longer on disk (C:\Windows\Installer gets cleaned out) is dropped
/// here rather than discovered later as a failed extraction.
#[cfg(windows)]
pub fn read_msi_product_icons(codes: &[String]) -> HashMap<String, IconSource> {
    use crate::winreg::{Key, Root};
    let mut found = HashMap::new();
    for code in codes {
        let Some(packed) = pack_product_code(code) else { continue };
        let Some(raw) = Key::open(Root::LocalMachine, &format!(r"SOFTWARE\Classes\Installer\Products\{packed}"))
            .and_then(|k| k.string("ProductIcon"))
        else {
            continue;
        };
        if let Some(source) = parse_product_icon(&raw).filter(|s| Path::new(&s.path).exists()) {
            found.insert(code.clone(), source);
        }
    }
    found
}

#[cfg(not(windows))]
pub fn read_msi_product_icons(_: &[String]) -> HashMap<String, IconSource> {
    let _ = (pack_product_code(""), parse_product_icon(""), Path::new(""));
    HashMap::new()
}

fn hash_picture(image: &IconImage) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    image.hash(&mut hasher);
    hasher.finish()
}

/// Every installed program's icon, as `{ programId: IconImage }`. A program
/// with no icon is simply absent and keeps its lettered tile.
pub fn resolve_program_icons(programs: &[Program]) -> HashMap<String, IconImage> {
    let codes: Vec<String> =
        programs.iter().filter_map(|p| product_code_from(p.uninstall_string.as_deref()?)).collect();
    let msi = read_msi_product_icons(&codes);

    // One extraction per distinct file and index: several entries legitimately
    // point at the same executable.
    let mut source_of: HashMap<&str, IconSource> = HashMap::new();
    for program in programs {
        if let Some(source) = icon_source_ladder(program, &msi) {
            source_of.insert(&program.id, source);
        }
    }
    let mut distinct: Vec<(String, i32)> = source_of.values().map(|s| (s.path.clone(), s.index)).collect();
    distinct.sort();
    distinct.dedup();
    let extracted: HashMap<(String, i32), Option<IconImage>> = extract_many(&distinct).into_iter().collect();

    let names: HashMap<&str, &str> = programs.iter().map(|p| (p.id.as_str(), p.name.as_str())).collect();
    let entries: Vec<IconEntry> = source_of
        .iter()
        .filter_map(|(id, s)| {
            let picture = extracted.get(&(s.path.clone(), s.index))?.as_ref()?;
            Some(IconEntry {
                id,
                name: names.get(id).copied().unwrap_or(""),
                path: &s.path,
                picture: hash_picture(picture),
            })
        })
        .collect();
    let rejected = generic_icon_ids(&entries);

    let mut icons = HashMap::new();
    let mut needs_type: Vec<(&str, String)> = Vec::new();
    for (id, source) in &source_of {
        match extracted.get(&(source.path.clone(), source.index)).cloned().flatten() {
            Some(image) if !rejected.contains(*id) => {
                icons.insert((*id).to_owned(), image);
            }
            // Only where the type says something the file's own icon cannot.
            _ => needs_type.extend(type_icon_extension(&source.path).map(|ext| (*id, ext))),
        }
    }
    let wanted: Vec<String> = {
        let mut e: Vec<String> = needs_type.iter().map(|(_, e)| e.clone()).collect();
        e.sort();
        e.dedup();
        e
    };
    let by_type: HashMap<String, IconImage> =
        wanted.iter().filter_map(|e| Some((e.clone(), file_type_icon(e)?))).collect();
    for (id, ext) in needs_type {
        if let Some(image) = by_type.get(&ext) {
            icons.insert(id.to_owned(), image.clone());
        }
    }
    icons
}

/// Extracts the distinct icons on a few threads: opening a hundred executables
/// is I/O, and nothing in it depends on another file.
pub(crate) fn extract_many(distinct: &[(String, i32)]) -> Vec<((String, i32), Option<IconImage>)> {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let next = AtomicUsize::new(0);
    let out = Mutex::new(Vec::with_capacity(distinct.len()));
    std::thread::scope(|scope| {
        for _ in 0..distinct.len().clamp(1, 4) {
            scope.spawn(|| {
                while let Some((path, index)) = distinct.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let image = extract_icon(path, *index);
                    if let Ok(mut out) = out.lock() {
                        out.push(((path.clone(), *index), image));
                    }
                }
            });
        }
    });
    out.into_inner().unwrap_or_default()
}

/* --------------------------------------------------------------- Windows */

/// The icon at `index` in `path` at 64x64, from an .exe or .dll resource or an
/// .ico file. `PrivateExtractIconsW` takes the size as an argument, where
/// `ExtractAssociatedIcon` always returns 32x32, visibly soft on a high-DPI
/// screen. Every handle is destroyed: these are real GDI objects.
#[cfg(windows)]
pub fn extract_icon(path: &str, index: i32) -> Option<IconImage> {
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, HICON, PrivateExtractIconsW};
    if !Path::new(path).exists() {
        return None;
    }
    let mut name = [0u16; 260];
    let wide: Vec<u16> = path.encode_utf16().collect();
    if wide.len() >= name.len() {
        return None;
    }
    name[..wide.len()].copy_from_slice(&wide);
    let mut icons = [HICON::default()];
    // SAFETY: `name` is NUL-terminated and `icons` holds the one handle asked for.
    let count = unsafe { PrivateExtractIconsW(&name, index, 64, 64, Some(&mut icons), None, 0) };
    if count == 0 || icons[0].is_invalid() {
        return None;
    }
    let image = hicon_to_image(icons[0]);
    // SAFETY: the handle came from PrivateExtractIconsW.
    unsafe {
        let _ = DestroyIcon(icons[0]);
    }
    image
}

#[cfg(windows)]
fn hicon_to_image(icon: windows::Win32::UI::WindowsAndMessaging::HICON) -> Option<IconImage> {
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits, GetObjectW,
        HBITMAP, ReleaseDC,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetIconInfo, ICONINFO};

    // SAFETY: the ICONINFO bitmaps are deleted, the device context released,
    // and every buffer is sized to the bitmap it receives.
    unsafe {
        let mut info = ICONINFO::default();
        GetIconInfo(icon, &mut info).ok()?;
        let result = (|| {
            let mut bitmap = BITMAP::default();
            if GetObjectW(info.hbmColor.into(), size_of::<BITMAP>() as i32, Some((&raw mut bitmap).cast())) == 0 {
                return None;
            }
            let (width, height) = (bitmap.bmWidth, bitmap.bmHeight);
            if width <= 0 || height <= 0 || width > 512 || height > 512 {
                return None;
            }
            let dc = GetDC(None);
            let read = |bitmap: HBITMAP| -> Vec<u8> {
                let mut header = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: width,
                        // Negative: top-down rows.
                        biHeight: -height,
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB.0,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let mut pixels = vec![0u8; (width * height * 4) as usize];
                let got = GetDIBits(
                    dc,
                    bitmap,
                    0,
                    height as u32,
                    Some(pixels.as_mut_ptr().cast()),
                    &mut header,
                    DIB_RGB_COLORS,
                );
                if got == 0 { Vec::new() } else { pixels }
            };
            let bgra = read(info.hbmColor);
            let mask = if info.hbmMask.is_invalid() { Vec::new() } else { read(info.hbmMask) };
            ReleaseDC(None, dc);
            let rgba = icon_pixels(bgra, &mask)?;
            Some(IconImage { width: width as u32, height: height as u32, rgba })
        })();
        let _ = DeleteObject(info.hbmColor.into());
        if !info.hbmMask.is_invalid() {
            let _ = DeleteObject(info.hbmMask.into());
        }
        result
    }
}

/// An icon's colour bitmap (BGRA, as `GetDIBits` gives it) as RGBA, with an
/// icon from before alpha channels given its transparency from the mask
/// (also BGRA, black where the icon is drawn). `None` when there is nothing
/// to draw: no colour bitmap, or one with no alpha and no mask to supply it
/// (a fully transparent icon would hide the row's letter tile).
pub fn icon_pixels(mut bgra: Vec<u8>, mask: &[u8]) -> Option<Vec<u8>> {
    if bgra.is_empty() {
        return None;
    }
    if bgra.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
        if mask.len() < bgra.len() {
            return None;
        }
        for (px, m) in bgra.as_chunks_mut::<4>().0.iter_mut().zip(mask.as_chunks::<4>().0) {
            px[3] = if m[0] == 0 { 255 } else { 0 };
        }
    }
    for px in bgra.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    Some(bgra)
}

/// The shell's icon for a file TYPE (`SHGetFileInfo` with
/// `SHGFI_USEFILEATTRIBUTES` resolves from the name alone, so "x.cmd" gives the
/// script icon without any such file existing).
#[cfg(windows)]
pub fn file_type_icon(extension: &str) -> Option<IconImage> {
    let extension = extension.to_lowercase();
    if !is_type_extension(&extension) {
        return None;
    }
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
    use windows::Win32::UI::Shell::SHFILEINFOW;
    use windows::core::HSTRING;

    let mut info = SHFILEINFOW::default();
    // SAFETY: `info` is a valid SHFILEINFOW; the icon handle is destroyed; COM
    // is uninitialized only when this call did the initializing.
    unsafe {
        // `SHGetFileInfoW` requires COM on the calling thread. Without it the
        // shell's COM servers (Windows.System.Launcher.dll) are loaded into the
        // implicit MTA, which this thread does not keep alive: when another
        // thread's CoUninitialize ends the last apartment (a WIC decode in
        // `package_icons`), COM unloads those DLLs while this thread is still
        // running their code, and the process dies with an access violation.
        // Single-threaded, as in 3.x's PowerShell host, which also ran the
        // lookup in an STA. A thread already in the MTA gets RPC_E_CHANGED_MODE
        // and keeps its own apartment alive for the call.
        let initialized = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let image = {
            // One shell icon lookup at a time: called from several threads at once,
            // `SHGetFileInfoW` reports success and hands back a null icon.
            static SHELL: std::sync::Mutex<()> = std::sync::Mutex::new(());
            let _one_at_a_time = SHELL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            shell_type_icon(&HSTRING::from(format!("file{extension}")), &mut info)
        };
        if initialized {
            CoUninitialize();
        }
        image
    }
}

/// # Safety
/// Callers hold the shell lock.
#[cfg(windows)]
unsafe fn shell_type_icon(
    name: &windows::core::HSTRING,
    info: &mut windows::Win32::UI::Shell::SHFILEINFOW,
) -> Option<IconImage> {
    use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
    use windows::Win32::UI::Shell::{SHFILEINFOW, SHGFI_ICON, SHGFI_USEFILEATTRIBUTES, SHGetFileInfoW};
    use windows::Win32::UI::WindowsAndMessaging::DestroyIcon;
    // SAFETY: per the contract above; the icon handle is destroyed.
    unsafe {
        let result = SHGetFileInfoW(
            name,
            FILE_ATTRIBUTE_NORMAL,
            Some(info),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_USEFILEATTRIBUTES,
        );
        if result == 0 || info.hIcon.is_invalid() {
            return None;
        }
        let image = hicon_to_image(info.hIcon);
        let _ = DestroyIcon(info.hIcon);
        image
    }
}

/// 3.x's `getFileTypeIcons` filter: ".ext" of one to twelve letters, digits,
/// underscores or hyphens, with at least one letter (so a version folder such
/// as "app-1.0.9255" is never mistaken for a ".9255" file).
#[cfg(windows)]
fn is_type_extension(extension: &str) -> bool {
    let Some(body) = extension.strip_prefix('.') else { return false };
    (1..=12).contains(&body.len())
        && body.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
        && body.bytes().any(|b| b.is_ascii_lowercase())
}

#[cfg(not(windows))]
pub fn extract_icon(_: &str, _: i32) -> Option<IconImage> {
    None
}

#[cfg(not(windows))]
pub fn file_type_icon(_: &str) -> Option<IconImage> {
    None
}
