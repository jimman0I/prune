//! Similar photos: pictures that look alike once size and encoding are set
//! aside, found by a difference hash of their edges, their colours and their
//! shape. The score is a hint only. It reads, and nothing is written.
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use crate::clean::cancel::Cancel;
use crate::disk::exclude::Exclusions;
use crate::storage_watch::{elsewhere, is_link};

pub const MAX_CANDIDATES: usize = 50_000;
pub const MAX_PAIRS: usize = 500;
pub const MAX_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_PIXELS: u64 = 48_000_000;
/// The side of the small copy a print is made from.
const SIDE: u32 = 32;
const KINDS: [&str; 8] = ["jpg", "jpeg", "png", "gif", "webp", "bmp", "tif", "tiff"];
/// How many other plain pictures one plain picture is compared with.
const PLAIN_AT_MOST: usize = 100;

/// Pixels held in memory only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone, Copy)]
pub struct Print {
    edges: u128,
    colour: [u8; 12],
    ratio: f32,
    /// So little in it that its edges say nothing.
    plain: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Photo {
    pub path: String,
    pub bytes: u64,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pair {
    pub a: usize,
    pub b: usize,
    pub score: u8,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Found {
    /// Only those that are in a pair.
    pub photos: Vec<Photo>,
    /// The likeliest first.
    pub pairs: Vec<Pair>,
    pub looked: u64,
    /// Too large, or not readable as a picture.
    pub skipped: u64,
    /// More were there than are looked at or listed.
    pub capped: bool,
}

/// `rgba` is the picture stretched to 32 by 32; `width` and `height` are its own.
pub fn print(rgba: &[u8], width: u32, height: u32) -> Print {
    let side = SIDE as usize;
    let grey: Vec<u32> = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .take(side * side)
        .map(|p| (u32::from(p[0]) * 299 + u32::from(p[1]) * 587 + u32::from(p[2]) * 114) / 1000)
        .collect();
    let mean = |from_x: usize, to_x: usize, from_y: usize, to_y: usize, of: &dyn Fn(usize) -> u32| -> u32 {
        let mut sum = 0;
        for y in from_y..to_y {
            for x in from_x..to_x {
                sum += of(y * side + x);
            }
        }
        sum / (((to_x - from_x) * (to_y - from_y)) as u32).max(1)
    };
    let cells = |across: usize, down: usize| -> Vec<u32> {
        let cell = |x: usize, y: usize| {
            mean(x * side / across, (x + 1) * side / across, y * side / down, (y + 1) * side / down, &|i| grey[i])
        };
        (0..down).flat_map(|y| (0..across).map(move |x| (x, y))).map(|(x, y)| cell(x, y)).collect()
    };
    let (wide, tall) = (cells(9, 8), cells(8, 9));
    let mut edges = 0u128;
    for i in 0..64 {
        let across = wide[i / 8 * 9 + i % 8] < wide[i / 8 * 9 + i % 8 + 1];
        let down = tall[i] < tall[i + 8];
        edges |= u128::from(across) << i | u128::from(down) << (64 + i);
    }
    let mut colour = [0; 12];
    let half = side / 2;
    for (at, value) in colour.iter_mut().enumerate() {
        let (quarter, channel) = (at / 3, at % 3);
        let (x, y) = (quarter % 2 * half, quarter / 2 * half);
        *value = mean(x, x + half, y, y + half, &|i| u32::from(rgba[i * 4 + channel])) as u8;
    }
    let average = grey.iter().sum::<u32>() / grey.len().max(1) as u32;
    let spread = grey.iter().map(|g| g.abs_diff(average).pow(2)).sum::<u32>() / grey.len().max(1) as u32;
    Print { edges, colour, ratio: width as f32 / height.max(1) as f32, plain: spread < 64 }
}

/// How alike two are, in percent; `None` when they are not.
pub fn score(a: &Print, b: &Print) -> Option<u8> {
    let (low, high) = if a.ratio < b.ratio { (a.ratio, b.ratio) } else { (b.ratio, a.ratio) };
    if high > low * 1.03 {
        return None;
    }
    let edges = (a.edges ^ b.edges).count_ones();
    let colour = a.colour.iter().zip(&b.colour).map(|(x, y)| u32::from(x.abs_diff(*y))).sum::<u32>() / 12;
    let (most_edges, most_colour) = if a.plain || b.plain { (6, 4) } else { (14, 20) };
    (edges <= most_edges && colour <= most_colour).then(|| 100u32.saturating_sub(edges * 100 / 128 + colour / 4) as u8)
}

/// Every alike pair, the likeliest first, and whether some were left out.
fn pairs(prints: &[Print], cancel: &Cancel) -> (Vec<Pair>, bool) {
    let mut order: Vec<usize> = (0..prints.len()).collect();
    order.sort_by(|a, b| prints[*a].ratio.total_cmp(&prints[*b].ratio));
    let mut out: Vec<Pair> = Vec::new();
    let mut left_out = false;
    let best = |out: &mut Vec<Pair>| {
        out.sort_by(|x, y| y.score.cmp(&x.score).then((x.a, x.b).cmp(&(y.a, y.b))));
        out.truncate(MAX_PAIRS);
    };
    for (at, &first) in order.iter().enumerate() {
        if cancel.is_cancelled() {
            break;
        }
        let one = &prints[first];
        let mut plain = 0;
        for &second in order[at + 1..].iter().take_while(|j| prints[**j].ratio <= one.ratio * 1.03) {
            if one.plain && prints[second].plain {
                plain += 1;
                if plain > PLAIN_AT_MOST {
                    break;
                }
            }
            if let Some(score) = score(one, &prints[second]) {
                out.push(Pair { a: first.min(second), b: first.max(second), score });
            }
        }
        // Held down as it goes, so that thousands of copies cannot fill memory.
        if out.len() > MAX_PAIRS * 20 {
            left_out = true;
            best(&mut out);
        }
    }
    left_out |= out.len() > MAX_PAIRS;
    best(&mut out);
    (out, left_out)
}

/// The picture files under `folder`: those to read, those too large, and
/// whether there were more than are looked at.
fn candidates(folder: &Path, exclusions: &Exclusions, cancel: &Cancel) -> (Vec<(PathBuf, u64)>, u64, bool) {
    let (mut out, mut large) = (Vec::new(), 0);
    let mut waiting = vec![folder.to_path_buf()];
    while let Some(dir) = waiting.pop() {
        if cancel.is_cancelled() {
            break;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else { continue };
            let path = entry.path();
            if is_link(&meta) || exclusions.matches(&path.to_string_lossy()) {
                continue;
            }
            if meta.is_dir() {
                waiting.push(path);
                continue;
            }
            let kind = path.extension().map(|e| e.to_string_lossy().to_lowercase());
            // One kept only in the cloud would be fetched by being opened.
            if elsewhere(&meta) || !kind.is_some_and(|k| KINDS.contains(&k.as_str())) {
                continue;
            }
            if meta.len() > MAX_BYTES {
                large += 1;
            } else if out.len() == MAX_CANDIDATES {
                return (out, large, true);
            } else {
                out.push((path, meta.len()));
            }
        }
    }
    (out, large, false)
}

/// Reads the pictures under `folder` and pairs the alike ones. `progress` is
/// told how many of how many have been read.
pub fn find(
    folder: &str,
    exclusions: &Exclusions,
    cancel: &Cancel,
    progress: &(dyn Fn(u64, u64) + Sync),
) -> Result<Found, String> {
    if !Path::new(folder).is_dir() {
        return Err(format!("{folder} is not a folder."));
    }
    let (files, large, more) = candidates(Path::new(folder), exclusions, cancel);
    #[cfg(windows)]
    let _mta = crate::programs::loader::KeepMta::hold();
    let (next, done) = (AtomicUsize::new(0), AtomicU64::new(0));
    let read = Mutex::new(Vec::with_capacity(files.len()));
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get().saturating_sub(1).clamp(1, 6));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while !cancel.is_cancelled() {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some((path, bytes)) = files.get(at) else { break };
                    if let Some((width, height, small)) = decode(path, |_, _| (SIDE, SIDE)) {
                        let photo = Photo { path: path.to_string_lossy().into_owned(), bytes: *bytes, width, height };
                        let held = (at, photo, print(&small.rgba, width, height));
                        read.lock().unwrap_or_else(|e| e.into_inner()).push(held);
                    }
                    progress(done.fetch_add(1, Ordering::Relaxed) + 1, files.len() as u64);
                }
            });
        }
    });
    let mut read = read.into_inner().unwrap_or_else(|e| e.into_inner());
    read.sort_by_key(|(at, ..)| *at);
    let prints: Vec<Print> = read.iter().map(|(.., p)| *p).collect();
    let (mut pairs, left_out) = pairs(&prints, cancel);
    let mut kept = std::collections::HashMap::new();
    let mut photos = Vec::new();
    for pair in &mut pairs {
        for index in [&mut pair.a, &mut pair.b] {
            *index = *kept.entry(*index).or_insert_with(|| {
                photos.push(read[*index].1.clone());
                photos.len() - 1
            });
        }
    }
    Ok(Found {
        photos,
        pairs,
        looked: files.len() as u64 + large,
        skipped: files.len() as u64 - read.len() as u64 + large,
        capped: more || left_out,
    })
}

/// A preview no larger than `edge` on its long side, in its own shape.
pub fn thumbnail(path: &str, edge: u32) -> Option<Picture> {
    #[cfg(windows)]
    let _mta = crate::programs::loader::KeepMta::hold();
    let fit = |width: u32, height: u32| {
        let scale = (f64::from(edge) / f64::from(width.max(height))).min(1.0);
        let side = |s: u32| ((f64::from(s) * scale).round() as u32).max(1);
        (side(width), side(height))
    };
    decode(Path::new(path), fit).map(|(.., picture)| picture)
}

/// The first frame, scaled to what `to` asks for its size; with its own size.
/// The Windows Imaging Component reads it: no decoder of Prune's own.
#[cfg(windows)]
fn decode(path: &Path, to: impl Fn(u32, u32) -> (u32, u32)) -> Option<(u32, u32, Picture)> {
    use windows::Win32::Foundation::GENERIC_READ;
    use windows::Win32::Graphics::Imaging::{
        CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, GUID_WICPixelFormat32bppRGBA, IWICImagingFactory,
        WICBitmapInterpolationModeFant, WICConvertBitmapSource, WICDecodeMetadataCacheOnDemand,
    };
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
    use windows::core::HSTRING;

    // SAFETY: the caller keeps the multithreaded apartment alive; every
    // interface is dropped before returning, and `rgba` is sized for the stride
    // and height asked for.
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let name = HSTRING::from(path.as_os_str());
        let decoder =
            factory.CreateDecoderFromFilename(&name, None, GENERIC_READ, WICDecodeMetadataCacheOnDemand).ok()?;
        let frame = decoder.GetFrame(0).ok()?;
        let (mut width, mut height) = (0u32, 0u32);
        frame.GetSize(&mut width, &mut height).ok()?;
        if width == 0 || height == 0 || u64::from(width) * u64::from(height) > MAX_PIXELS {
            return None;
        }
        let (w, h) = to(width, height);
        let premultiplied = WICConvertBitmapSource(&GUID_WICPixelFormat32bppPBGRA, &frame).ok()?;
        let scaler = factory.CreateBitmapScaler().ok()?;
        scaler.Initialize(&premultiplied, w, h, WICBitmapInterpolationModeFant).ok()?;
        let converted = WICConvertBitmapSource(&GUID_WICPixelFormat32bppRGBA, &scaler).ok()?;
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        converted.CopyPixels(std::ptr::null(), w * 4, &mut rgba).ok()?;
        Some((width, height, Picture { width: w, height: h, rgba }))
    }
}

#[cfg(not(windows))]
fn decode(_: &Path, _: impl Fn(u32, u32) -> (u32, u32)) -> Option<(u32, u32, Picture)> {
    None
}
