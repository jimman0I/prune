//! The table's grid, worked out the way 3.x's CSS grid works it out
//! (`ProgramList.jsx`: `COLUMNS`, `NARROW_HIDDEN`, `tableFloor`), and which
//! rows to build for the part of the list that is on screen.
//!
//! 3.x's tracks are `30px minmax(190px,1fr) 72px 128px 52px 74px 46px
//! minmax(112px,0.7fr) minmax(92px,0.6fr) 164px` with a 10 px gap and 16 px
//! of padding each side. Version and Website are the two columns that can go:
//! the narrow grid drops them and the wide one is used from a 1380 px window
//! (CSS `min-[1380px]`). Measured on the real 3.x at a 1264 px window: the
//! pane is 1096 px, the row 1084 px, and Name and Company come out 320 and
//! 224 px, which the test below reproduces.

use prune_core::programs::model::Program;

pub const GAP: f32 = 10.0;
pub const ROW_PAD_X: f32 = 16.0;
/// The window width (CSS `min-[1380px]`) from which Version and Website show.
pub const WIDE_WINDOW: f32 = 1380.0;
/// What surrounds the pane inside the window: the 72 px rail and 48 px of
/// gutter each side. The page area is the window minus this.
pub const PANE_INSET: f32 = 72.0 + 96.0;

/// What the pane's own width loses before the row sees it: the panel's 1 px
/// border each side and the 10 px vertical scrollbar of the scroll area
/// (`::-webkit-scrollbar { width: 10px }`). Measured: a 1096 px pane holds a
/// 1084 px row.
pub const PANE_CHROME: f32 = 2.0 + 10.0;

/// A header is 32 px of button and a 1 px rule.
pub const HEADER_HEIGHT: f32 = 33.0;

/// Measured on the real 3.x (1264 x 800, 2026-12-06): a row with a Folder
/// button is 51.5 px from one divider to the next (the button keeps
/// `.btn-ghost`'s 8 px padding), one with only Uninstall 44.25. Those figures
/// include the row's 1 px divider (`divide-y` is a top border on every row
/// but the first), which is laid out separately, so the row itself is 50.5 and
/// 43.25. Rows are laid out with their action cell always present (it is
/// invisible, not absent, until hover or focus), so the height is a property
/// of the row.
pub const ROW_WITH_FOLDER: f32 = 50.5;
pub const ROW_PLAIN: f32 = 43.25;

pub fn row_height(program: &Program) -> f32 {
    crate::density::row(if program.install_location.is_some() { ROW_WITH_FOLDER } else { ROW_PLAIN })
}

/// Track widths in pixels, for a pane (the panel's outer width). `version` and `website` are `None` in the narrow grid.
#[derive(Debug, Clone, PartialEq)]
pub struct Columns {
    pub select: f32,
    pub name: f32,
    pub size: f32,
    pub version: Option<f32>,
    pub kind: f32,
    pub installed: f32,
    pub new: f32,
    pub publisher: f32,
    pub website: Option<f32>,
    pub action: f32,
    /// The whole row, padding included. Wider than the pane when the floors do
    /// not fit: the table then scrolls sideways, as 3.x's does.
    pub total: f32,
    /// The columns between the name and the buttons that show, in order.
    pub order: Vec<&'static str>,
}

/// A pane's width as the window's (what the media query sees).
pub fn is_wide(pane_width: f32) -> bool {
    pane_width + PANE_INSET >= WIDE_WINDOW
}

/// CSS grid's `minmax(floor, Nfr)` sharing: free space goes out by fr; a
/// track that would fall under its floor is frozen at it and the rest share
/// what is left.
pub fn share(free: f32, tracks: &[(f32, f32)]) -> Vec<f32> {
    let mut frozen = vec![false; tracks.len()];
    let mut widths = vec![0.0; tracks.len()];
    loop {
        let fixed: f32 = tracks.iter().zip(&frozen).filter(|(_, f)| **f).map(|(t, _)| t.0).sum();
        let fr: f32 = tracks.iter().zip(&frozen).filter(|(_, f)| !**f).map(|(t, _)| t.1).sum();
        if fr == 0.0 {
            break;
        }
        let per_fr = ((free - fixed) / fr).max(0.0);
        let mut changed = false;
        for (i, t) in tracks.iter().enumerate() {
            if !frozen[i] && per_fr * t.1 < t.0 {
                frozen[i] = true;
                changed = true;
            }
        }
        if !changed {
            for (i, t) in tracks.iter().enumerate() {
                widths[i] = if frozen[i] { t.0 } else { per_fr * t.1 };
            }
            return widths;
        }
    }
    tracks.iter().map(|t| t.0).collect()
}

pub fn columns(pane_width: f32) -> Columns {
    arranged(pane_width, &["size", "version", "type", "installed", "new", "company", "website"])
}

/// The same with the columns Edit layout has showing, in its order. Version
/// and Website still give way in a narrow window.
pub fn arranged(pane_width: f32, shown: &[&'static str]) -> Columns {
    let wide = is_wide(pane_width);
    let order: Vec<&'static str> =
        shown.iter().copied().filter(|id| wide || !matches!(*id, "version" | "website")).collect();
    let has = |id: &str| order.contains(&id);
    let fixed_width = |id: &str| match id {
        "size" => 72.0,
        "version" => 128.0,
        "type" => 52.0,
        "installed" => 74.0,
        "new" => 46.0,
        _ => 0.0,
    };
    // The box and the buttons, and the fixed columns that show.
    let fixed = 30.0 + 164.0 + order.iter().map(|id| fixed_width(id)).sum::<f32>();
    // Those two, the name, and the rest.
    let gaps = (order.len() + 2) as f32 * GAP;
    let mut tracks = vec![(190.0, 1.0)];
    tracks.extend(has("company").then_some((112.0, 0.7)));
    tracks.extend(has("website").then_some((92.0, 0.6)));
    let free = pane_width - PANE_CHROME - 2.0 * ROW_PAD_X - fixed - gaps;
    let mut flex = share(free, &tracks).into_iter();
    let name = flex.next().unwrap_or_default();
    let publisher = if has("company") { flex.next().unwrap_or_default() } else { 0.0 };
    let website = has("website").then(|| flex.next().unwrap_or_default());
    // The flexible tracks fill the pane exactly, or sit on their floors (and
    // the row is then wider than the pane).
    let total = 2.0 * ROW_PAD_X + fixed + gaps + name + publisher + website.unwrap_or_default();
    Columns {
        select: 30.0,
        name,
        size: 72.0,
        version: has("version").then_some(128.0),
        kind: 52.0,
        installed: 74.0,
        new: 46.0,
        publisher,
        website,
        action: 164.0,
        total,
        order,
    }
}

/// Which rows to build: the ones that touch the viewport, plus a screenful
/// either side so scrolling never shows a blank. `heights` are each row's own
/// height in display order; returns `(first, last_exclusive, space_above,
/// space_below)`. 210+ rows with a dozen widgets each would be laid out and
/// drawn on every frame otherwise.
pub fn window(heights: &[f32], scroll: f32, viewport: f32) -> (usize, usize, f32, f32) {
    let overscan = viewport.max(400.0);
    let (lo, hi) = (scroll - overscan, scroll + viewport + overscan);
    let mut top = 0.0;
    let (mut first, mut last, mut above, mut below) = (0, heights.len(), 0.0, 0.0);
    let mut started = false;
    for (i, h) in heights.iter().enumerate() {
        let bottom = top + h;
        if !started && bottom > lo {
            first = i;
            above = top;
            started = true;
        }
        if started && top >= hi {
            last = i;
            below = heights[i..].iter().sum();
            break;
        }
        top = bottom;
    }
    if !started {
        return (heights.len(), heights.len(), heights.iter().sum(), 0.0);
    }
    (first, last, above, below)
}
