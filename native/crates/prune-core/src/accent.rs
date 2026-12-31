//! The accent colour: the five Prune offers, or any colour at all, and the
//! tones each one paints with. A colour that could not be read where words
//! need it is lightened (dark theme) or darkened (light theme) until it can.

use serde_json::Value;

use crate::settings::Settings;

/// Where the choice is kept in `settings.json`: a name, or `#rrggbb`.
pub const KEY: &str = "accent";

pub type Rgb = [u8; 3];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Accent {
    #[default]
    Teal,
    Blue,
    Purple,
    Pink,
    Grey,
    Custom(Rgb),
}

/// What one accent paints with in one theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tones {
    /// Words, lines and filled buttons.
    pub accent: Rgb,
    /// A filled button under the pointer.
    pub deep: Rgb,
    /// The words on a filled button.
    pub ink: Rgb,
}

/// What the accent is read against, the same values as the app's palette.
#[derive(Debug, Clone, Copy)]
pub struct Surfaces {
    pub page: Rgb,
    pub panel: Rgb,
    /// How strong the accent's soft fill is.
    pub soft_alpha: f32,
}

pub const fn surfaces(dark: bool) -> Surfaces {
    if dark {
        Surfaces { page: [0x09, 0x09, 0x0b], panel: [0x13, 0x13, 0x16], soft_alpha: 0.12 }
    } else {
        Surfaces { page: [0xf7, 0xf6, 0xf4], panel: [0xff, 0xff, 0xff], soft_alpha: 0.07 }
    }
}

/// The smallest contrast words may have.
const READABLE: f32 = 4.5;

/// `a` mixed toward `b` by `t`, 0 to 1.
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t).round() as u8)
}

/// `top` at `alpha` over `under`, as it lands on screen.
pub fn over(top: Rgb, alpha: f32, under: Rgb) -> Rgb {
    mix(under, top, alpha)
}

fn luminance(c: Rgb) -> f32 {
    let linear = |v: u8| {
        let s = f32::from(v) / 255.0;
        if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * linear(c[0]) + 0.7152 * linear(c[1]) + 0.0722 * linear(c[2])
}

/// The WCAG contrast of two colours, 1 to 21.
pub fn contrast(a: Rgb, b: Rgb) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// A colour as typed: `#rgb`, `#rrggbb` with or without the `#`, or three
/// numbers to 255, bare or in `rgb(...)`.
pub fn read_colour(typed: &str) -> Option<Rgb> {
    let typed = typed.trim().to_ascii_lowercase();
    let listed = typed.strip_prefix("rgb(").and_then(|t| t.strip_suffix(')')).unwrap_or(&typed);
    if listed.contains([',', ' ']) {
        let mut parts = listed.split([',', ' ']).filter(|p| !p.is_empty()).map(str::parse::<u8>);
        let rgb = [parts.next()?.ok()?, parts.next()?.ok()?, parts.next()?.ok()?];
        return parts.next().is_none().then_some(rgb);
    }
    let hex = typed.strip_prefix('#').unwrap_or(&typed);
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let wide: String = match hex.len() {
        3 => hex.chars().flat_map(|c| [c, c]).collect(),
        6 => hex.to_owned(),
        _ => return None,
    };
    let value = u32::from_str_radix(&wide, 16).ok()?;
    let [_, r, g, b] = value.to_be_bytes();
    Some([r, g, b])
}

impl Accent {
    /// The five Prune offers, in the order they are shown.
    pub const PRESETS: [Accent; 5] = [Accent::Teal, Accent::Blue, Accent::Purple, Accent::Pink, Accent::Grey];

    /// The choice in `settings`; anything unknown is teal.
    pub fn of(settings: &Settings) -> Accent {
        settings.rest.get(KEY).and_then(Value::as_str).and_then(Self::read).unwrap_or_default()
    }

    fn read(stored: &str) -> Option<Accent> {
        if let Some(one) = Self::PRESETS.into_iter().find(|a| a.stored() == stored) {
            return Some(one);
        }
        stored.starts_with('#').then(|| read_colour(stored)).flatten().map(Accent::Custom)
    }

    /// How it is kept in `settings.json`.
    pub fn stored(self) -> String {
        match self {
            Accent::Teal => "teal".into(),
            Accent::Blue => "blue".into(),
            Accent::Purple => "purple".into(),
            Accent::Pink => "pink".into(),
            Accent::Grey => "grey".into(),
            Accent::Custom([r, g, b]) => format!("#{r:02x}{g:02x}{b:02x}"),
        }
    }

    /// The colour itself in one theme, before anything is done for reading.
    pub fn picked(self, dark: bool) -> Rgb {
        let (on_dark, on_light) = match self {
            Accent::Teal => ([0x18, 0xa9, 0xc2], [0x11, 0x72, 0x8d]),
            Accent::Blue => ([0x5b, 0x9c, 0xf5], [0x1d, 0x5f, 0xc4]),
            Accent::Purple => ([0xa7, 0x8b, 0xfa], [0x6d, 0x3f, 0xd0]),
            Accent::Pink => ([0xf0, 0x7a, 0xb5], [0xb0, 0x2a, 0x6f]),
            Accent::Grey => ([0xa1, 0xa1, 0xaa], [0x55, 0x55, 0x5e]),
            Accent::Custom(c) => (c, c),
        };
        if dark { on_dark } else { on_light }
    }

    pub fn tones(self, dark: bool) -> Tones {
        let s = surfaces(dark);
        let ink = if dark { s.page } else { s.panel };
        let toward = if dark { [255; 3] } else { [0; 3] };
        let picked = self.picked(dark);
        let reads = |c: Rgb| {
            let soft = over(c, s.soft_alpha, s.panel);
            [s.page, s.panel, soft].iter().all(|under| contrast(c, *under) >= READABLE) && contrast(ink, c) >= READABLE
        };
        // The last step is white or black, which always reads.
        let accent = (0..=100).map(|step| mix(picked, toward, step as f32 / 100.0)).find(|c| reads(*c));
        let accent = accent.unwrap_or(toward);
        // Teal's own hover tone, kept exact; the rest by the same rule.
        let deep = match self {
            Accent::Teal if dark => [0x14, 0x8b, 0x9f],
            Accent::Teal => [0x0e, 0x5d, 0x73],
            _ => {
                let deeper = mix(accent, [0; 3], 0.17);
                if contrast(ink, deeper) >= READABLE { deeper } else { mix(accent, [255; 3], 0.12) }
            }
        };
        Tones { accent, deep, ink }
    }

    /// Whether it is close to Prune's red or amber, the colours of warnings.
    pub fn looks_like_a_warning(self) -> bool {
        let Accent::Custom([r, g, b]) = self else { return false };
        let (r, g, b) = (f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0);
        let (high, low) = (r.max(g).max(b), r.min(g).min(b));
        let (spread, light) = (high - low, (high + low) / 2.0);
        if spread == 0.0 || !(0.2..=0.8).contains(&light) {
            return false;
        }
        let saturation = spread / (1.0 - (2.0 * light - 1.0).abs());
        // Red is the highest channel from magenta-red to amber.
        let hue = if high == r { 60.0 * (g - b) / spread } else { return false };
        saturation >= 0.45 && (-15.0..=50.0).contains(&hue)
    }
}
