//! Text measured by iced's own text engine, and cut to a width where 3.x cuts.
//!
//! 3.x's table cells `truncate` (CSS `text-overflow: ellipsis`): a name that
//! is wider than its cell ends in "…", and one that fits is left alone. iced
//! clips but never ellipsizes, and 2a estimated each glyph's width from the
//! font size, so the cut fell a character early or late. This measures the
//! real shaped width with the same paragraph code the renderer draws with, so
//! the cut falls where the text really stops fitting.
//!
//! Measuring is not free (shaping), and a table asks for the same cells on
//! every redraw, so answers are cached by text, size, font and width. The
//! cache holds a few thousand entries and is cleared when it is full.
use std::cell::RefCell;
use std::collections::HashMap;

use iced::advanced::text::{Alignment, LineHeight, Paragraph as _, Shaping, Text, Wrapping};
use iced::{Pixels, Size, alignment, font};
use iced_tiny_skia::graphics::text::Paragraph;

use crate::applications::widgets::LINE;
use crate::screen::{geist, mono};

const CACHE_LIMIT: usize = 4096;

type WidthKey = (String, u32, bool);
type FitKey = (String, u32, bool, u32);

thread_local! {
    static WIDTHS: RefCell<HashMap<WidthKey, f32>> = RefCell::new(HashMap::new());
    static FITS: RefCell<HashMap<FitKey, String>> = RefCell::new(HashMap::new());
}

/// The shaped width of `text` on one line at `size` px, in Geist or (when
/// `monospace`) JetBrains Mono at regular weight: what `plain` and `mono_label`
/// draw.
pub fn width(text: &str, size: f32, monospace: bool) -> f32 {
    let key = (text.to_owned(), size.to_bits(), monospace);
    if let Some(w) = WIDTHS.with(|c| c.borrow().get(&key).copied()) {
        return w;
    }
    let paragraph = Paragraph::with_text(Text {
        content: text,
        bounds: Size::new(f32::INFINITY, f32::INFINITY),
        size: Pixels(size),
        line_height: LineHeight::Relative(LINE),
        font: if monospace { mono(font::Weight::Normal) } else { geist(font::Weight::Normal) },
        align_x: Alignment::Default,
        align_y: alignment::Vertical::Top,
        shaping: Shaping::Advanced,
        wrapping: Wrapping::None,
    });
    let measured = paragraph.min_width();
    WIDTHS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() >= CACHE_LIMIT {
            c.clear();
        }
        c.insert(key, measured);
    });
    measured
}

/// `text` as it fits in `room` px at `size`: unchanged when it fits, else the
/// longest start of it that, with a trailing "…", still fits. At least the
/// "…" itself is always kept.
pub fn fit(text: &str, room: f32, size: f32, monospace: bool) -> String {
    let room = room.max(0.0);
    let key = (text.to_owned(), size.to_bits(), monospace, room.to_bits());
    if let Some(done) = FITS.with(|c| c.borrow().get(&key).cloned()) {
        return done;
    }
    let answer = if width(text, size, monospace) <= room {
        text.to_owned()
    } else {
        // The widest prefix that fits is found by bisection: width only grows
        // as characters are added, one character at a time.
        let chars: Vec<char> = text.chars().collect();
        let with_ellipsis = |kept: usize| {
            let start: String = chars[..kept].iter().collect();
            format!("{}\u{2026}", start.trim_end())
        };
        let (mut low, mut high) = (0usize, chars.len());
        while low < high {
            let middle = (low + high).div_ceil(2);
            if width(&with_ellipsis(middle), size, monospace) <= room {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        with_ellipsis(low)
    };
    FITS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() >= CACHE_LIMIT {
            c.clear();
        }
        c.insert(key, answer.clone());
    });
    answer
}

/// A path as it fits in `room` px at `size`: unchanged when it fits, else cut in
/// the middle, so where it is and the file's own name both stay. Two thirds of
/// what is kept is the end, which is what tells two files of one folder apart.
pub fn fit_middle(text: &str, room: f32, size: f32, monospace: bool) -> String {
    if width(text, size, monospace) <= room {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let cut = |kept: usize| {
        let head = kept / 3;
        let (start, end) = (&chars[..head], &chars[chars.len() - (kept - head)..]);
        format!("{}\u{2026}{}", start.iter().collect::<String>(), end.iter().collect::<String>())
    };
    let (mut low, mut high) = (0usize, chars.len().saturating_sub(1));
    while low < high {
        let middle = (low + high).div_ceil(2);
        if width(&cut(middle), size, monospace) <= room {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    cut(low)
}

type ClampKey = (String, u32, u32, u32, usize);

thread_local! {
    static CLAMPS: RefCell<HashMap<ClampKey, String>> = RefCell::new(HashMap::new());
}

/// `text` as it fits on `lines` lines of `room` px, broken at words: unchanged
/// when it fits, else cut with a trailing "…" (CSS `line-clamp`).
pub fn clamp(text: &str, room: f32, size: f32, line: f32, lines: usize) -> String {
    let key = (text.to_owned(), room.to_bits(), size.to_bits(), line.to_bits(), lines);
    if let Some(done) = CLAMPS.with(|c| c.borrow().get(&key).cloned()) {
        return done;
    }
    let fits = |text: &str| {
        let paragraph = Paragraph::with_text(Text {
            content: text,
            bounds: Size::new(room, f32::INFINITY),
            size: Pixels(size),
            line_height: LineHeight::Relative(line),
            font: geist(font::Weight::Normal),
            align_x: Alignment::Default,
            align_y: alignment::Vertical::Top,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::Word,
        });
        paragraph.min_height() < size * line * (lines as f32 + 0.5)
    };
    let answer = if fits(text) {
        text.to_owned()
    } else {
        let chars: Vec<char> = text.chars().collect();
        let cut = |kept: usize| format!("{}\u{2026}", chars[..kept].iter().collect::<String>().trim_end());
        let (mut low, mut high) = (0usize, chars.len());
        while low < high {
            let middle = (low + high).div_ceil(2);
            if fits(&cut(middle)) { low = middle } else { high = middle - 1 }
        }
        cut(low)
    };
    CLAMPS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() >= CACHE_LIMIT {
            c.clear();
        }
        c.insert(key, answer.clone());
    });
    answer
}
