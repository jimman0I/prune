//! Which colour each type of file has on the map (3.x `lib/fileTypeColors.js`).
use std::collections::HashMap;

use super::fold::extension_of;
use super::view::{Row, TypeRow, What};

pub type Rgb = [u8; 3];

pub const PALETTE: [Rgb; 16] = [
    [0xe0, 0x68, 0x5f],
    [0x4a, 0x92, 0xe0],
    [0x5f, 0xb8, 0x5f],
    [0xd9, 0xb0, 0x3a],
    [0x93, 0x66, 0xd9],
    [0x3b, 0xb3, 0xc4],
    [0xe0, 0x8a, 0x3c],
    [0xd9, 0x5f, 0x9e],
    [0xa8, 0xbf, 0x3f],
    [0x6d, 0x7f, 0xe0],
    [0x3f, 0xbf, 0x95],
    [0xc0, 0x64, 0xcc],
    [0xc4, 0x7a, 0x5a],
    [0x5f, 0xa8, 0xa0],
    [0xb5, 0x8f, 0xd4],
    [0x8a, 0x9b, 0xb0],
];
pub const NO_EXTENSION: Rgb = [0x6b, 0x76, 0x84];
pub const FOLDER: Rgb = [0x54, 0x5f, 0x6c];
pub const UNSCANNED: Rgb = [0x2b, 0x34, 0x40];

const INK_DARK: Rgb = [0x09, 0x09, 0x0b];
const INK_LIGHT: Rgb = [0xff, 0xff, 0xff];

/// The types that take the most space get the sixteen colours in order; the rest
/// share them, each always the same one.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TypeColors(HashMap<String, Rgb>);

impl TypeColors {
    pub fn new(rows: &[TypeRow]) -> TypeColors {
        let types = rows.iter().filter(|r| !r.extension.is_empty()).zip(PALETTE);
        TypeColors(types.map(|(r, color)| (r.extension.clone(), color)).collect())
    }

    /// `.dll`, or empty for no type.
    pub fn of(&self, extension: &str) -> Rgb {
        if extension.is_empty() {
            return NO_EXTENSION;
        }
        self.0.get(extension).copied().unwrap_or_else(|| {
            let hash = extension
                .trim_start_matches('.')
                .bytes()
                .fold(0x811c_9dc5_u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
            PALETTE[hash as usize % PALETTE.len()]
        })
    }

    pub fn of_row(&self, row: &Row) -> Rgb {
        match row.what {
            _ if row.mark == super::Mark::Unscanned => UNSCANNED,
            What::File => self.of(&extension_of(&row.name).unwrap_or_default()),
            What::SmallerFiles(_) => NO_EXTENSION,
            _ => FOLDER,
        }
    }
}

fn luminance(c: Rgb) -> f64 {
    let channel = |v: u8| {
        let c = f64::from(v) / 255.0;
        if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * channel(c[0]) + 0.7152 * channel(c[1]) + 0.0722 * channel(c[2])
}

pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Black or white, whichever reads better on `fill`.
pub fn ink(fill: Rgb) -> Rgb {
    if contrast(INK_DARK, fill) >= contrast(INK_LIGHT, fill) { INK_DARK } else { INK_LIGHT }
}
