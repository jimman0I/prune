//! What the Applications table shows and in what order: filter, search,
//! hiding, sorting, the New badge, batch eligibility, counts, size text and
//! the lettered tile (`ProgramList.jsx`, `sortPrograms.js`,
//! `recentPrograms.js`, `batchSelection.js`, `sizeBadgeTone.js`,
//! `formatBytes.js`, `iconTileLetter.js`, `programTileColor.js`). Pure: the
//! UI draws what this returns and holds no rules of its own.

use std::cmp::Ordering;
use std::collections::HashSet;

use crate::settings::SizeUnits;

use super::collate::{Mode, compare};
use super::hidden::is_program_hidden;
use super::model::{Program, Source};

/// JavaScript's `String.prototype.trim`: its whitespace set is not Rust's
/// (it has the byte order mark and lacks U+0085).
fn js_trim(text: &str) -> &str {
    text.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
}

/* ---------------------------------------------------------------- dates */

/// How recent an install has to be to be flagged New: a fixed week, so the
/// answer is always "what landed on this machine recently" whether or not
/// Prune has run before.
pub const RECENT_DAYS: i64 = 7;

/// A calendar day as a day number (days since 1970-01-01).
pub fn day_number(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `YYYY-MM-DD` as year, month, day, or `None` for anything that is not on
/// the calendar (Squirrel's minutes-for-month dates must never count as new).
pub fn parse_install_date(value: &str) -> Option<(i64, i64, i64)> {
    let b = value.as_bytes();
    let shaped = b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());
    if !shaped {
        return None;
    }
    let (y, m, d) = (value[0..4].parse().ok()?, value[5..7].parse().ok()?, value[8..10].parse().ok()?);
    let days = [
        31,
        if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    ((1..=12).contains(&m) && d >= 1 && d <= days[(m - 1) as usize]).then_some((y, m, d))
}

fn install_day(program: &Program) -> Option<i64> {
    let (y, m, d) = parse_install_date(program.install_date.as_deref()?)?;
    Some(day_number(y, m, d))
}

/// Whether this program landed within the window. Whole days, not a rolling
/// 168 hours: an install date carries no time of day. No date, never recent.
pub fn is_recently_installed(program: &Program, today: i64) -> bool {
    install_day(program).is_some_and(|d| d >= today - RECENT_DAYS)
}

/* -------------------------------------------------------------- sorting */

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Name,
    SizeBytes,
    Version,
    Architecture,
    InstallDate,
    Recent,
    Publisher,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Asc,
    Desc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortState {
    pub column: SortColumn,
    pub direction: Direction,
}

impl Default for SortState {
    fn default() -> Self {
        SortState { column: SortColumn::SizeBytes, direction: Direction::Desc }
    }
}

/// What clicking a header does: reverse if it is the sorted column, else
/// switch to it in the direction someone clicking that column almost always
/// wants (largest, newest first).
pub fn next_sort_state(current: SortState, column: SortColumn) -> SortState {
    if current.column == column {
        let direction = if current.direction == Direction::Asc { Direction::Desc } else { Direction::Asc };
        return SortState { column, direction };
    }
    let first_desc = matches!(column, SortColumn::SizeBytes | SortColumn::InstallDate | SortColumn::Recent);
    SortState { column, direction: if first_desc { Direction::Desc } else { Direction::Asc } }
}

/// Unknown values sink to the bottom in BOTH directions: an unknown size is
/// not a zero-byte program. The New column is derived, never unknown: a
/// program with no date is not new, which is an answer.
fn is_unknown(p: &Program, column: SortColumn) -> bool {
    match column {
        SortColumn::Recent => false,
        SortColumn::Name => p.name.is_empty(),
        SortColumn::Publisher => p.publisher.is_empty(),
        SortColumn::Version => p.version.is_empty(),
        SortColumn::Architecture => p.architecture.is_none(),
        SortColumn::SizeBytes => p.size_bytes.is_none(),
        SortColumn::InstallDate => p.install_date.is_none(),
    }
}

fn compare_by(a: &Program, b: &Program, column: SortColumn, today: i64) -> Ordering {
    match column {
        SortColumn::Name => compare(&a.name, &b.name, Mode::Base),
        SortColumn::Publisher => compare(&a.publisher, &b.publisher, Mode::Base),
        SortColumn::Version => compare(&a.version, &b.version, Mode::Numeric),
        SortColumn::Architecture => {
            compare(a.architecture.map_or("", |x| x.label()), b.architecture.map_or("", |x| x.label()), Mode::Default)
        }
        SortColumn::SizeBytes => a.size_bytes.cmp(&b.size_bytes),
        SortColumn::InstallDate => a.install_date.cmp(&b.install_date),
        // New first within the column, then by date so both halves read the way
        // the arrow says; an undated program is as far from new as it gets.
        SortColumn::Recent => is_recently_installed(a, today)
            .cmp(&is_recently_installed(b, today))
            .then_with(|| install_day(a).cmp(&install_day(b))),
    }
}

/// Indices into `list`, sorted. Stable: ties keep the order they arrived in.
pub fn sort_indices(list: &[&Program], state: SortState, today: i64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..list.len()).collect();
    order.sort_by(|&i, &j| {
        let (a, b) = (list[i], list[j]);
        match (is_unknown(a, state.column), is_unknown(b, state.column)) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => {
                let o = compare_by(a, b, state.column, today);
                if state.direction == Direction::Desc { o.reverse() } else { o }
            }
        }
    });
    order
}

/* ------------------------------------------------------------- filtering */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    #[default]
    All,
    Store,
    Chocolatey,
    Extensions,
    Unregistered,
    Windows,
    OtherUsers,
    Unused,
    Unsigned,
    Broken,
}

impl Filter {
    /// The id the catalog keys use: `applications.filters.<id>`.
    pub fn key(self) -> &'static str {
        match self {
            Filter::All => "all",
            Filter::Store => "store",
            Filter::Chocolatey => "chocolatey",
            Filter::Extensions => "extensions",
            Filter::Unregistered => "unregistered",
            Filter::Windows => "windows",
            Filter::OtherUsers => "otherUsers",
            Filter::Unused => "unused",
            Filter::Unsigned => "unsigned",
            Filter::Broken => "broken",
        }
    }
}

/// The five lists the screen holds. Extensions, unregistered folders, Windows'
/// features and updates and other accounts' programs are lists of their own:
/// none is an installed program in the sense the count and the total mean,
/// and mixing them in would dilute both.
#[derive(Debug, Clone, Default)]
pub struct Lists {
    /// Registry programs, Store apps and package-only Chocolatey rows, in that order.
    pub programs: Vec<Program>,
    pub extensions: Vec<Program>,
    pub unregistered: Vec<Program>,
    pub windows_items: Vec<Program>,
    pub other_users: Vec<Program>,
}

impl Lists {
    pub fn list_for(&self, filter: Filter) -> &[Program] {
        match filter {
            Filter::Extensions => &self.extensions,
            Filter::Unregistered => &self.unregistered,
            Filter::Windows => &self.windows_items,
            Filter::OtherUsers => &self.other_users,
            _ => &self.programs,
        }
    }
}

fn is_chocolatey(p: &Program) -> bool {
    p.source == Source::Chocolatey || p.chocolatey_id.is_some()
}

/// Chip counts. A chip is offered only when its count is above zero (a
/// permanently-empty view teaches people to ignore it). 3.x's Unused filter
/// is on that list but nothing in the backend ever sets `unused`, so it is
/// never offered and 4.0 has no field for it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChipCounts {
    pub store: usize,
    pub chocolatey: usize,
    pub extensions: usize,
    pub unregistered: usize,
    pub windows: usize,
    pub other_users: usize,
    pub unsigned: usize,
    pub broken: usize,
}

pub fn chip_counts(lists: &Lists) -> ChipCounts {
    let p = &lists.programs;
    ChipCounts {
        store: p.iter().filter(|x| x.source == Source::Store).count(),
        chocolatey: p.iter().filter(|x| is_chocolatey(x)).count(),
        extensions: lists.extensions.len(),
        unregistered: lists.unregistered.len(),
        windows: lists.windows_items.len(),
        other_users: lists.other_users.len(),
        unsigned: p.iter().filter(|x| x.is_unsigned()).count(),
        broken: p.iter().filter(|x| x.is_orphaned()).count(),
    }
}

fn in_filter(p: &Program, filter: Filter) -> bool {
    match filter {
        Filter::Store => p.source == Source::Store,
        Filter::Chocolatey => is_chocolatey(p),
        Filter::Unsigned => p.is_unsigned(),
        Filter::Broken => p.is_orphaned(),
        Filter::Unused => false,
        _ => true,
    }
}

/// Everything the table, the heading and the footer need for one state of the
/// controls.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Visible {
    /// Indices into `Lists::list_for(filter)`, in display order.
    pub rows: Vec<usize>,
    /// Hidden rows the current filter would show with "Show hidden" on. Counted
    /// before the search, like the chips, so typing does not make it jump.
    pub hidden_count: usize,
    /// How many rows are in the filter, before search and hiding.
    pub in_filter: usize,
    pub total_bytes: u64,
    /// Rows carrying the New badge.
    pub new_count: usize,
    /// Whether the search, filter or hiding narrows the list (the heading then
    /// says "N of M shown").
    pub narrowed: bool,
    /// The whole list's length, for "showing N of M".
    pub shown_of: usize,
}

pub struct Controls<'a> {
    pub filter: Filter,
    pub query: &'a str,
    pub sort: SortState,
    pub show_hidden: bool,
    pub hidden: &'a HashSet<String>,
    pub today: i64,
}

/// The pipeline: the list for the filter, narrowed by the filter chip, then
/// the search (name or publisher, case-insensitive), then hiding, then sorted.
pub fn visible(lists: &Lists, c: &Controls) -> Visible {
    let source = lists.list_for(c.filter);
    let candidates: Vec<usize> = (0..source.len()).filter(|&i| in_filter(&source[i], c.filter)).collect();
    let hidden_count = candidates.iter().filter(|&&i| is_program_hidden(&source[i], c.hidden)).count();
    let q = js_trim(c.query).to_lowercase();
    let matched: Vec<usize> = candidates
        .iter()
        .copied()
        .filter(|&i| {
            q.is_empty()
                || source[i].name.to_lowercase().contains(&q)
                || source[i].publisher.to_lowercase().contains(&q)
        })
        .filter(|&i| c.show_hidden || !is_program_hidden(&source[i], c.hidden))
        .collect();
    let refs: Vec<&Program> = matched.iter().map(|&i| &source[i]).collect();
    let rows: Vec<usize> = sort_indices(&refs, c.sort, c.today).into_iter().map(|k| matched[k]).collect();
    Visible {
        total_bytes: rows.iter().map(|&i| source[i].size_bytes.unwrap_or(0)).sum(),
        new_count: rows.iter().filter(|&&i| is_recently_installed(&source[i], c.today)).count(),
        narrowed: !q.is_empty() || c.filter != Filter::All || (!c.show_hidden && hidden_count > 0),
        shown_of: source.len(),
        in_filter: candidates.len(),
        hidden_count,
        rows,
    }
}

/* ---------------------------------------------------------------- batch */

/// Why a row cannot be ticked, as the catalog key under
/// `applications.batchReasons`. A batch runs uninstallers back to back with no
/// one reviewing each, so the bar is higher than for a single click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchReason {
    Orphaned,
    Extension,
    StoreNoPackage,
    StoreProtected,
    StoreUnknown,
    NoCommand,
    Chocolatey,
    Unregistered,
    Windows,
    OtherUser,
}

impl BatchReason {
    pub fn key(self) -> &'static str {
        match self {
            BatchReason::Orphaned => "applications.batchReasons.orphaned",
            BatchReason::Extension => "applications.batchReasons.extension",
            BatchReason::StoreNoPackage => "applications.batchReasons.storeNoPackage",
            BatchReason::StoreProtected => "applications.batchReasons.storeProtected",
            BatchReason::StoreUnknown => "applications.batchReasons.storeUnknown",
            BatchReason::NoCommand => "applications.batchReasons.noCommand",
            BatchReason::Chocolatey => "applications.batchReasons.chocolatey",
            BatchReason::Unregistered => "applications.batchReasons.unregistered",
            BatchReason::Windows => "applications.batchReasons.windows",
            BatchReason::OtherUser => "applications.batchReasons.otherUser",
        }
    }
}

pub fn batch_ineligible_reason(p: &Program) -> Option<BatchReason> {
    if p.is_orphaned() {
        return Some(BatchReason::Orphaned);
    }
    match p.source {
        Source::Extension => return Some(BatchReason::Extension),
        Source::Chocolatey => return Some(BatchReason::Chocolatey),
        Source::Unregistered => return Some(BatchReason::Unregistered),
        Source::Feature | Source::Update => return Some(BatchReason::Windows),
        Source::OtherUser => return Some(BatchReason::OtherUser),
        Source::Store => {
            // Only an app Windows has EXPLICITLY said may be removed is let in:
            // unknown means out, the same lopsided default the removal uses.
            if p.package_full_name.as_deref().is_none_or(str::is_empty) {
                return Some(BatchReason::StoreNoPackage);
            }
            return match p.non_removable {
                Some(false) => None,
                Some(true) => Some(BatchReason::StoreProtected),
                None => Some(BatchReason::StoreUnknown),
            };
        }
        Source::Registry => {}
    }
    p.uninstall_string.as_deref().is_none_or(str::is_empty).then_some(BatchReason::NoCommand)
}

pub fn can_batch(p: &Program) -> bool {
    batch_ineligible_reason(p).is_none()
}

/// Count and total of a selection. A missing size is unknown, not zero: it is
/// counted separately so the bar can say "and some of unknown size".
pub fn batch_summary(selected: &[&Program]) -> (usize, u64, usize) {
    let total = selected.iter().filter_map(|p| p.size_bytes).sum();
    (selected.len(), total, selected.iter().filter(|p| p.size_bytes.is_none()).count())
}

/// What the line under the Applications heading says (`applicationsSummary`).
/// The screen owns the wording; this decides which sentence and with what.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heading {
    /// Nothing narrows the list: "N installed applications, size", with the
    /// whole programs list's own count and total (not part of the view).
    Whole,
    /// "N of M shown, size", the size of just those rows.
    Filtered { shown: usize, total: usize, bytes: u64 },
    /// Windows' features and updates have no size to add up: "N of M shown".
    NoSize { shown: usize, total: usize },
}

pub fn heading(view: &Visible, filter: Filter) -> Heading {
    if !view.narrowed {
        return Heading::Whole;
    }
    let (shown, total) = (view.rows.len(), view.shown_of);
    if filter == Filter::Windows {
        Heading::NoSize { shown, total }
    } else {
        Heading::Filtered { shown, total, bytes: view.total_bytes }
    }
}

/// Rows the header checkbox may tick: eligible for a batch and not hidden, even
/// while hidden rows are shown. "Leave this out" is the one choice nothing
/// acting on rows nobody looks at may override; ticked one by one, a shown
/// hidden row is a deliberate choice and counts like any other.
pub fn selectable(list: &[Program], rows: &[usize], hidden: &HashSet<String>) -> Vec<usize> {
    rows.iter().copied().filter(|&i| can_batch(&list[i]) && !is_program_hidden(&list[i], hidden)).collect()
}

/// A selection is a statement about what is in front of you: only the ticked
/// rows still in the table. A tick filtered, searched or hidden away is not
/// carried into a batch (and comes back with its row, as in 3.x).
pub fn selected_in_view(list: &[Program], rows: &[usize], selected: &HashSet<String>) -> Vec<usize> {
    rows.iter().copied().filter(|&i| selected.contains(&list[i].id)).collect()
}

pub fn all_selected(list: &[Program], selectable: &[usize], selected: &HashSet<String>) -> bool {
    !selectable.is_empty() && selectable.iter().all(|&i| selected.contains(&list[i].id))
}

/// The header checkbox: unticks every selectable row when all are ticked, else
/// ticks them all. Acts on the rows in view only.
pub fn toggle_all(list: &[Program], selectable: &[usize], selected: &mut HashSet<String>) {
    let all = all_selected(list, selectable, selected);
    for &i in selectable {
        if all {
            selected.remove(&list[i].id);
        } else {
            selected.insert(list[i].id.clone());
        }
    }
}

/* ---------------------------------------------------------- text and look */

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Low,
    Moderate,
    High,
    Peak,
}

/// Which severity band a size falls in: a ramp from neutral to amber and never
/// red (red here would read as "broken"; a 105 GB game is not broken, it is
/// big). Unknown or zero is the quietest band.
pub fn size_tone(bytes: Option<u64>) -> Tone {
    const MB: u64 = 1 << 20;
    const GB: u64 = 1 << 30;
    match bytes.unwrap_or(0) {
        0 => Tone::Low,
        b if b < 250 * MB => Tone::Low,
        b if b < 2 * GB => Tone::Moderate,
        b if b < 15 * GB => Tone::High,
        _ => Tone::Peak,
    }
}

/// Bytes as the app writes them everywhere: one decimal at most, and a dash,
/// never a zero, for a value nobody measured (`formatBytes`).
pub fn format_bytes(bytes: Option<u64>, units: SizeUnits) -> String {
    let Some(bytes) = bytes else { return "\u{2014}".to_owned() };
    if bytes == 0 {
        return "0 B".to_owned();
    }
    let (base, labels): (f64, [&str; 5]) = match units {
        SizeUnits::Windows => (1024.0, ["B", "KB", "MB", "GB", "TB"]),
        SizeUnits::Binary => (1024.0, ["B", "KiB", "MiB", "GiB", "TiB"]),
        SizeUnits::Decimal => (1000.0, ["B", "KB", "MB", "GB", "TB"]),
    };
    let value = bytes as f64;
    // `Math.floor(Math.log(bytes) / Math.log(base))`, clamped both ways.
    let i = ((value.ln() / base.ln()).floor().max(0.0) as usize).min(4);
    let figure = to_fixed_1(value / base.powi(i as i32));
    format!("{figure} {}", labels[i])
}

/// A figure always in gigabytes, one decimal at most, so that "0.8 GB free of
/// 250 GB" compares at a glance (`formatGigabytes`).
pub fn format_gigabytes(bytes: u64, units: SizeUnits) -> String {
    let (gigabyte, label) = gigabyte(units);
    format!("{} {label}", to_fixed_1(bytes as f64 / gigabyte))
}

/// The same with its one decimal always there, for figures under each other.
pub fn format_gigabytes_fixed(bytes: u64, units: SizeUnits) -> String {
    let (gigabyte, label) = gigabyte(units);
    format!("{:.1} {label}", bytes as f64 / gigabyte)
}

fn gigabyte(units: SizeUnits) -> (f64, &'static str) {
    match units {
        SizeUnits::Windows => (1024f64.powi(3), "GB"),
        SizeUnits::Binary => (1024f64.powi(3), "GiB"),
        SizeUnits::Decimal => (1e9, "GB"),
    }
}

/// `parseFloat(x.toFixed(1))`. `toFixed` rounds the exact value of the double
/// and takes the larger of two equally near results; Rust's `{:.1}` takes the
/// even one, so 1.25 would print "1.2" where 3.x prints "1.3". The only exact
/// ties are quarters (x * 4 an odd whole number), which are rounded up here.
/// Every other value, 1.45 included (it is a hair under), goes through Rust's
/// exact decimal rounding.
fn to_fixed_1(x: f64) -> f64 {
    let quarters = x * 4.0;
    let text = if quarters.fract() == 0.0 && quarters % 2.0 != 0.0 {
        format!("{:.1}", ((x * 10.0).floor() + 1.0) / 10.0)
    } else {
        format!("{x:.1}")
    };
    text.parse().unwrap_or(x)
}

const PALETTE: [&str; 16] = [
    "#e0685f", "#4a92e0", "#5fb85f", "#d9b03a", "#9366d9", "#3bb3c4", "#e08a3c", "#d95f9e", "#a8bf3f", "#6d7fe0",
    "#3fbf95", "#c064cc", "#c47a5a", "#5fa8a0", "#b58fd4", "#8a9bb0",
];

/// The ink on a tile: the dark ground token, not white. White clears WCAG AA on
/// none of the sixteen palette entries; this clears nearly all.
pub const TILE_INK: [u8; 3] = [0x09, 0x09, 0x0b];

fn luminance(rgb: [u8; 3]) -> f64 {
    let lin = |c: u8| {
        let c = f64::from(c) / 255.0;
        if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(rgb[0]) + 0.7152 * lin(rgb[1]) + 0.0722 * lin(rgb[2])
}

fn hex(h: &str) -> [u8; 3] {
    let n = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0);
    [n(1), n(3), n(5)]
}

/// The palette entries a letter can be read on (4.5:1 against the ink),
/// derived rather than listed so a palette change cannot reintroduce an
/// illegible tile.
pub fn tile_colors() -> Vec<[u8; 3]> {
    PALETTE
        .iter()
        .map(|h| hex(h))
        .filter(|c| {
            let (hi, lo) = (luminance(*c).max(luminance(TILE_INK)), luminance(*c).min(luminance(TILE_INK)));
            (hi + 0.05) / (lo + 0.05) >= 4.5
        })
        .collect()
}

/// FNV-1a over UTF-16 code units, as 3.x's `hash` (`charCodeAt`).
fn fnv(text: &str) -> u32 {
    text.encode_utf16().fold(0x811c_9dc5u32, |h, unit| (h ^ u32::from(unit)).wrapping_mul(0x0100_0193))
}

/// A stable colour for one program, by name: an identity anchor that makes a
/// row findable again after scrolling, and encodes nothing.
pub fn tile_color(name: &str) -> [u8; 3] {
    let colors = tile_colors();
    colors[fnv(&js_trim(name).to_lowercase()) as usize % colors.len()]
}

fn first_word(text: &str) -> String {
    text.chars()
        .skip_while(|c| !c.is_ascii_alphanumeric())
        .take_while(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_lowercase()
}

fn first_character(text: &str) -> Option<char> {
    text.chars().find(char::is_ascii_alphanumeric).map(|c| c.to_ascii_uppercase())
}

/// The letter on the tile a program falls back to. A program with no icon is
/// overwhelmingly a system component named after its vendor, and twenty-six
/// identical "M"s say nothing, so a leading vendor word is skipped, but only
/// when the publisher confirms it ("Windows Software Development Kit" keeps
/// its W: its publisher is Microsoft).
pub fn tile_letter(name: &str, publisher: &str) -> char {
    let text = js_trim(name);
    let fallback = first_character(text).unwrap_or('?');
    let publisher_word = first_word(publisher);
    if publisher_word.is_empty() || js_trim(publisher).to_lowercase() == "unknown publisher" {
        return fallback;
    }
    let name_word = first_word(text);
    if name_word.is_empty() || name_word != publisher_word {
        return fallback;
    }
    let lower = text.to_lowercase();
    let rest = lower.find(&name_word).map_or("", |at| &lower[at + name_word.len()..]);
    first_character(rest).unwrap_or(fallback)
}

/// An install date (`YYYY-MM-DD`) in the person's own short date format
/// (`GetDateFormatEx` with `DATE_SHORTDATE`), or `None` for no date. 3.x
/// writes `new Date(date).toLocaleDateString()`, which reads the date as UTC
/// midnight and so shows the PREVIOUS day anywhere west of UTC; this writes
/// the date it was given.
#[cfg(windows)]
pub fn format_short_date(date: &str) -> Option<String> {
    use windows::Win32::Foundation::SYSTEMTIME;
    use windows::Win32::Globalization::{DATE_SHORTDATE, GetDateFormatEx};
    use windows::core::PCWSTR;
    let (y, m, d) = parse_install_date(date)?;
    let st = SYSTEMTIME { wYear: y as u16, wMonth: m as u16, wDay: d as u16, ..Default::default() };
    let mut buf = [0u16; 80];
    // SAFETY: `st` and `buf` outlive the call; null locale is the user's.
    let n = unsafe {
        GetDateFormatEx(PCWSTR::null(), DATE_SHORTDATE, Some(&st), PCWSTR::null(), Some(&mut buf), PCWSTR::null())
    };
    (n > 1).then(|| String::from_utf16_lossy(&buf[..n as usize - 1]))
}

#[cfg(not(windows))]
pub fn format_short_date(date: &str) -> Option<String> {
    parse_install_date(date).map(|(y, m, d)| format!("{m}/{d}/{y}"))
}

/// A moment (milliseconds since 1970) as the person's own short date and time:
/// two files left on the same day are told apart by the hour.
pub fn format_short_date_time(ms: u64) -> Option<String> {
    let (date, time) = short_date_and_time(ms)?;
    Some(format!("{date} {time}"))
}

/// The day of a moment, where this PC is, as the person writes it.
pub fn format_local_date(ms: u64) -> Option<String> {
    short_date_and_time(ms).map(|(date, _)| date)
}

#[cfg(windows)]
fn short_date_and_time(ms: u64) -> Option<(String, String)> {
    use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows::Win32::Globalization::{DATE_SHORTDATE, GetDateFormatEx, GetTimeFormatEx, TIME_NOSECONDS};
    use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
    use windows::core::PCWSTR;
    let ticks = ms.checked_add(11_644_473_600_000)?.checked_mul(10_000)?;
    let utc = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
    let (mut there, mut here) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    let (mut date, mut time) = ([0u16; 80], [0u16; 80]);
    // SAFETY: every struct and buffer outlives its call; null zone and locale are the user's.
    let (d, t) = unsafe {
        FileTimeToSystemTime(&utc, &mut there).ok()?;
        SystemTimeToTzSpecificLocalTime(None, &there, &mut here).ok()?;
        (
            GetDateFormatEx(PCWSTR::null(), DATE_SHORTDATE, Some(&here), PCWSTR::null(), Some(&mut date), None),
            GetTimeFormatEx(PCWSTR::null(), TIME_NOSECONDS, Some(&here), PCWSTR::null(), Some(&mut time)),
        )
    };
    let text = |buf: &[u16], n: i32| String::from_utf16_lossy(&buf[..n as usize - 1]);
    (d > 1 && t > 1).then(|| (text(&date, d), text(&time, t)))
}

#[cfg(not(windows))]
fn short_date_and_time(ms: u64) -> Option<(String, String)> {
    let minutes = ms / 60_000 % 1440;
    let date = format_short_date(&date_from_day_number((ms / 86_400_000) as i64))?;
    Some((date, format!("{:02}:{:02}", minutes / 60, minutes % 60)))
}

/// The `YYYY-MM-DD` of a day number: the inverse of [`day_number`].
pub fn date_from_day_number(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}
