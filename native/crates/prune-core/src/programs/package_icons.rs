//! Icons for the rows that do not come from the registry: Store apps and
//! browser extensions (`services/packageIcons.js`). They arrived with
//! lettered tiles beside registry programs showing their real icons, which made
//! the new rows look half-finished. Their icons are ordinary image files inside
//! the package or extension folder, so this is file reading and image
//! decoding, not icon extraction.
//!
//! Decoding goes through the Windows Imaging Component, which Windows already
//! ships (PNG, JPEG, GIF, and WebP where its codec is installed): no image
//! decoder is added to Prune. SVG is kept as SVG for the renderer to draw.

use std::collections::HashMap;
use std::path::Path;

use serde_json::Value;

use super::icons::{IconImage, RowIcon, pick_extension_icon, pick_logo_file};
use super::model::{Program, Source};

/// The row renders at 20 px, so a 64 px bitmap is crisp up to 300% scaling
/// and small enough that two hundred of them stay a few megabytes.
const MAX_EDGE: u32 = 64;

/// An icon this large is not an icon; refusing it keeps one odd package from
/// inflating everything.
const MAX_ICON_BYTES: u64 = 256 * 1024;

/// Decodes an image file to straight RGBA, no larger than [`MAX_EDGE`].
#[cfg(windows)]
pub fn decode_raster(path: &Path) -> Option<IconImage> {
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};

    // SAFETY: COM is initialized before any interface exists and, when this
    // call did the initializing, uninitialized after `decode` has dropped them all.
    unsafe {
        let initialized = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let image = decode(path);
        if initialized {
            CoUninitialize();
        }
        image
    }
}

#[cfg(windows)]
fn decode(path: &Path) -> Option<IconImage> {
    use windows::Win32::Foundation::GENERIC_READ;
    use windows::Win32::Graphics::Imaging::{
        CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, GUID_WICPixelFormat32bppRGBA, IWICBitmapSource,
        IWICImagingFactory, WICBitmapInterpolationModeFant, WICConvertBitmapSource, WICDecodeMetadataCacheOnDemand,
    };
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
    use windows::core::{HSTRING, Interface};

    // SAFETY: COM is initialized by the caller; every interface is dropped
    // before returning, and `pixels` is sized for the stride and height asked for.
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let decoder = factory
            .CreateDecoderFromFilename(
                &HSTRING::from(path.as_os_str()),
                None,
                GENERIC_READ,
                WICDecodeMetadataCacheOnDemand,
            )
            .ok()?;
        let frame = decoder.GetFrame(0).ok()?;
        let (mut width, mut height) = (0u32, 0u32);
        frame.GetSize(&mut width, &mut height).ok()?;
        if width == 0 || height == 0 {
            return None;
        }
        let mut source: IWICBitmapSource = frame.cast().ok()?;
        if width.max(height) > MAX_EDGE {
            let scale = f64::from(MAX_EDGE) / f64::from(width.max(height));
            let (w, h) = (
                ((f64::from(width) * scale).round() as u32).max(1),
                ((f64::from(height) * scale).round() as u32).max(1),
            );
            // Scale premultiplied: the scaler blends channels independently, and
            // straight alpha would pull the colour of transparent neighbours into
            // the edge. It also turns a palette (GIF) frame into pixels first.
            let premultiplied = WICConvertBitmapSource(&GUID_WICPixelFormat32bppPBGRA, &source).ok()?;
            let scaler = factory.CreateBitmapScaler().ok()?;
            scaler.Initialize(&premultiplied, w, h, WICBitmapInterpolationModeFant).ok()?;
            source = scaler.cast().ok()?;
            (width, height) = (w, h);
        }
        let converted = WICConvertBitmapSource(&GUID_WICPixelFormat32bppRGBA, &source).ok()?;
        let mut pixels = vec![0u8; (width * height * 4) as usize];
        converted.CopyPixels(std::ptr::null(), width * 4, &mut pixels).ok()?;
        Some(IconImage { width, height, rgba: pixels })
    }
}

#[cfg(not(windows))]
pub fn decode_raster(_: &Path) -> Option<IconImage> {
    None
}

/// A file as the icon of a row, by what it is.
fn read_icon(path: &Path) -> Option<RowIcon> {
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    let size = std::fs::metadata(path).ok()?.len();
    if size == 0 || size > MAX_ICON_BYTES {
        return None;
    }
    match ext.as_str() {
        "svg" => std::fs::read(path).ok().map(RowIcon::Svg),
        "png" | "jpg" | "jpeg" | "gif" | "webp" => decode_raster(path).map(RowIcon::Raster),
        _ => None,
    }
}

/// The declared logo in an `AppxManifest.xml`: `Square44x44Logo="..."`, else
/// `<Logo>...</Logo>`. Read with string search rather than an XML parser: the
/// only thing wanted is one attribute. Ported from 3.x's two regexes, so a
/// single-quoted attribute is not a logo, and an occurrence that does not fit
/// the pattern is skipped for the next one rather than ending the search.
pub fn declared_store_logo(xml: &str) -> Option<String> {
    // ASCII lowering keeps every byte offset valid in `xml`.
    let lower = xml.to_ascii_lowercase();
    let attribute = "square44x44logo";
    let mut from = 0;
    while let Some(found) = lower[from..].find(attribute) {
        let after = from + found + attribute.len();
        from = after;
        let Some(rest) = xml[after..].trim_start().strip_prefix('=') else { continue };
        let Some(rest) = rest.trim_start().strip_prefix('"') else { continue };
        if let Some(value) = rest.split('"').next().filter(|v| !v.is_empty() && rest.len() > v.len()) {
            return Some(value.to_owned());
        }
    }
    let mut from = 0;
    while let Some(found) = lower[from..].find("<logo>") {
        let start = from + found + "<logo>".len();
        from = start;
        let value = &xml[start..start + xml[start..].find('<').unwrap_or(xml.len() - start)];
        if !value.is_empty() && lower[start + value.len()..].starts_with("</logo>") {
            return Some(value.to_owned());
        }
    }
    None
}

pub fn store_icon(install_location: &str) -> Option<RowIcon> {
    let xml = String::from_utf8_lossy(&std::fs::read(Path::new(install_location).join("AppxManifest.xml")).ok()?)
        .into_owned();
    let declared = declared_store_logo(&xml)?;
    let relative = declared.replace('/', "\\");
    let folder = Path::new(install_location).join(Path::new(&relative).parent().unwrap_or(Path::new("")));
    let names: Vec<String> =
        std::fs::read_dir(&folder).ok()?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    read_icon(&folder.join(pick_logo_file(&declared, &names)?))
}

/// `install_location` is the extension's id folder; the manifest lives one
/// level down, in the version folder. The newest-looking folder is tried first.
pub fn extension_icon(install_location: &str) -> Option<RowIcon> {
    let mut versions: Vec<_> = std::fs::read_dir(install_location)
        .ok()?
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .collect();
    versions.reverse();
    for version in versions {
        let root = version.path();
        let Some(manifest) =
            std::fs::read(root.join("manifest.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        else {
            continue;
        };
        let relative = pick_extension_icon(&manifest["icons"])
            .or_else(|| pick_extension_icon(&manifest["browser_action"]["default_icon"]))
            .or_else(|| pick_extension_icon(&manifest["action"]["default_icon"]));
        if let Some(icon) = relative.and_then(|r| read_icon(&root.join(r.trim_start_matches(['/', '\\'])))) {
            return Some(icon);
        }
    }
    None
}

/// `{ rowId: icon }` for every Store app and extension that has a readable one.
pub fn resolve_package_icons(rows: &[Program]) -> HashMap<String, RowIcon> {
    rows.iter()
        .filter_map(|row| {
            let location = row.install_location.as_deref()?;
            let icon = match row.source {
                Source::Store => store_icon(location),
                Source::Extension => extension_icon(location),
                _ => None,
            }?;
            Some((row.id.clone(), icon))
        })
        .collect()
}
