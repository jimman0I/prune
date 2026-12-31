//! What the Dashboard says, decided once: the page draws these and a screen
//! reader reads them.
use prune_core::health::{Disk, Smart, Verdict};
use prune_core::i18n::{FluentValue, count, grouped, grouped_count};
use prune_core::programs::model::Program;
use prune_core::relative_time::{ago, medium_date};

use super::state::{Dashboard, Msg, Note, Phase, Space, Volume, breakdown, on_drive};
use crate::deep_clean::DeepClean;
use crate::deep_clean::state::Mode;
use crate::deep_clean::words::result_sentences;
use crate::disk_map::Ctx;
use crate::screen::Screen;

/// What the page reads besides its own state.
#[derive(Clone)]
pub struct Data<'a> {
    pub programs: &'a [Program],
    /// Every program has the size it will have.
    pub measured: bool,
    pub clean: &'a DeepClean,
    /// Where cleaned files go, by the setting.
    pub mode: Mode,
    pub now_ms: u64,
    /// Startup programs that can wait, in Simple mode; 0 in Full.
    pub waiting: usize,
    /// The cards, as Edit layout has them.
    pub cards: Vec<crate::layout::Placed>,
}

/// How a line is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A figure the item is about.
    Figure,
    /// The same, in words.
    Verdict,
    /// Something is being counted.
    Counting,
    Said,
    Plain,
    Good,
    Bad,
    Small,
    SmallPlain,
    SmallWarning,
    SmallBad,
}

pub type Line = (Kind, String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Ghost,
    Primary,
    Danger,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Button {
    pub word: String,
    pub look: Look,
    pub press: Option<Msg>,
}

fn ghost(word: String, press: Msg) -> Button {
    Button { word, look: Look::Ghost, press: Some(press) }
}

fn text(v: impl Into<String>) -> FluentValue<'static> {
    FluentValue::from(v.into())
}

/* ------------------------------------------------------------------- space */

pub fn space_known(d: &Dashboard) -> Option<Space> {
    let windows = || d.look.space.as_ref()?.as_ref().ok().copied();
    d.volume().map(|v| v.space).or_else(windows).filter(|s| s.total > 0)
}

/// Said where the list of largest programs is empty.
pub fn nothing_listed(listed: &[&Program], c: &Ctx) -> String {
    let key = if listed.is_empty() { "dashboard.largest.noneHere" } else { "dashboard.largest.none" };
    c.t(key)
}

/// What a drive's button says: its letter, and its name where it has one.
pub fn drive_name(volume: &Volume) -> String {
    let letter = volume.space.letter;
    if volume.label.is_empty() { format!("{letter}:") } else { format!("{letter}: {}", volume.label) }
}

/// The programs the page is about: with more than one drive, the chosen one's.
pub fn programs<'a>(d: &Dashboard, data: &Data<'a>) -> Vec<&'a Program> {
    let system = d.look.drives.iter().find(|v| v.system).map(|v| v.space.letter);
    match (d.volume(), system) {
        (Some(chosen), Some(system)) if d.look.drives.len() > 1 => on_drive(data.programs, chosen.space.letter, system),
        _ => data.programs.iter().collect(),
    }
}

pub fn summary(d: &Dashboard, c: &Ctx) -> String {
    match (&d.look.space, space_known(d)) {
        (_, Some(s)) => c.ta(
            "dashboard.space.summary",
            &[("used", text(c.size(s.used()))), ("total", text(c.size(s.total))), ("free", text(c.size(s.free)))],
        ),
        (Some(Err(why)), _) => why.clone(),
        _ => c.t("dashboard.space.loading"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Programs,
    Other,
    Free,
}

pub struct Legend {
    pub parts: Vec<(Part, String, String)>,
    /// Said after them, muted.
    pub notes: Vec<String>,
}

pub fn legend(space: Space, programs: &[&Program], data: &Data, c: &Ctx) -> Legend {
    let name = |key: &str| c.t(&format!("dashboard.space.{key}"));
    let free = (Part::Free, name("legendFree"), c.size(space.free));
    if !data.measured {
        let used = (Part::Other, name("legendUsed"), c.size(space.used()));
        let measuring = (Part::Programs, format!("{}:", name("legendPrograms")), c.t("dashboard.measuring"));
        return Legend { parts: vec![used, measuring, free], notes: Vec::new() };
    }
    let b = breakdown(space, programs.iter().copied());
    let mut notes = Vec::new();
    if b.unsized_count > 0 {
        notes.push(c.ta("dashboard.space.unsized", &[("count", count(b.unsized_count))]));
    }
    if b.exceeds_used {
        notes.push(name("exceedsUsed"));
    }
    let parts = vec![
        (Part::Programs, name("legendPrograms"), c.size(b.programs)),
        (Part::Other, name("legendOther"), c.size(b.other)),
        free,
    ];
    Legend { parts, notes }
}

/* --------------------------------------------------------------- the badge */

pub fn schedule(d: &Dashboard, c: &Ctx) -> Option<String> {
    let due = d.look.due.filter(|due| due.due || due.missed > 0)?;
    Some(if due.missed > 0 {
        c.ta("dashboard.scheduleBadge.missed", &[("count", count(due.missed as usize))])
    } else {
        c.t("dashboard.scheduleBadge.due")
    })
}

pub fn low_lines(d: &Dashboard, c: &Ctx) -> Vec<String> {
    let line = |low: &prune_core::low_disk::LowDrive| {
        let args =
            [("a", text(&*low.drive)), ("b", text(c.size(low.free_bytes))), ("c", text(low.percent_free.to_string()))];
        c.ta("dashboardQolV3.lowDisk.banner", &args)
    };
    d.look.low.iter().map(line).collect()
}

/* ------------------------------------------------------- clean recommended */

pub struct Card {
    pub body: Vec<Line>,
    pub buttons: Vec<Button>,
}

fn mode_line(mode: Mode, c: &Ctx) -> Line {
    match mode {
        Mode::Quarantine => (Kind::Small, c.t("deepClean.footer.modeQuarantine")),
        Mode::Recycle => (Kind::Small, c.t("deepClean.footer.modeRecycle")),
        Mode::Delete => (Kind::SmallWarning, c.t("deepClean.footer.modeDelete")),
    }
}

fn measuring(clean: &DeepClean, c: &Ctx) -> String {
    if clean.scan.total == 0 {
        return c.t("dashboard.quiet.junkMeasuring");
    }
    let args = [("scanned", count(clean.scan.done)), ("total", count(clean.scan.total))];
    c.ta("dashboard.quiet.junkProgress", &args)
}

fn basis(rules: usize, c: &Ctx) -> String {
    c.ta("dashboard.quiet.junkBasis", &[("count", count(rules))])
}

pub fn card(d: &Dashboard, data: &Data, c: &Ctx) -> Card {
    let t = |key: &str| c.t(&format!("dashboardQolV3.clean.{key}"));
    let clean = data.clean;
    let stop = |on: bool| Button { press: on.then_some(Msg::Stop), ..ghost(c.t("deepClean.stop"), Msg::Stop) };
    match d.phase(clean) {
        Phase::Measuring => Card { body: vec![(Kind::Counting, measuring(clean, c))], buttons: vec![stop(true)] },
        Phase::Cleaning => {
            let args = [("a", count(clean.clean.done)), ("b", count(clean.clean.total))];
            let words = c.ta("dashboardQolV3.clean.progress", &args);
            let far = crate::deep_clean::words::cleaning(clean, c.catalog).0;
            Card { body: vec![(Kind::Counting, words), (Kind::SmallPlain, far)], buttons: vec![stop(!clean.stopping)] }
        }
        Phase::Confirm => {
            let plan = d.confirm.clone().unwrap_or_default();
            let (ask, go, look) = match data.mode {
                Mode::Quarantine => ("confirmQuarantine", "deepClean.confirm.confirmButton", Look::Primary),
                Mode::Recycle => ("confirmRecycle", "deepClean.confirm.recycleButton", Look::Primary),
                Mode::Delete => ("confirmDelete", "deepClean.confirm.deleteButton", Look::Danger),
            };
            let asked = c.a(&format!("dashboardQolV3.clean.{ask}"), c.size(plan.bytes));
            let mut body = vec![(Kind::Said, asked)];
            if plan.from_cache {
                body.push((Kind::SmallPlain, c.t("deepCleanV3.cache.confirmNote")));
            }
            body.push(mode_line(data.mode, c));
            let buttons = vec![
                ghost(c.t("deepClean.confirm.cancel"), Msg::Cancel),
                Button { word: c.t(go), look, press: Some(Msg::Confirm) },
            ];
            Card { body, buttons }
        }
        Phase::Result => {
            let mut buttons = vec![ghost(t("done"), Msg::Done)];
            let body = match &clean.quick_result {
                Some(Ok(result)) => {
                    if result.moved_bytes > 0 && !result.moved_to_recycle_bin() {
                        let word = c.t("deepClean.openQuarantine");
                        buttons.insert(0, ghost(word, Msg::Go(Screen::Quarantine)));
                    }
                    let ended = |s: String| if s.ends_with(['.', '!', '?']) { s } else { format!("{s}.") };
                    let all = result_sentences(c.catalog, result, c.units);
                    all.into_iter().map(|s| (Kind::Good, ended(s))).collect()
                }
                Some(Err(why)) => {
                    vec![(Kind::Bad, c.ta("deepClean.cleanErrorPrefix", &[("error", text(&**why))]))]
                }
                None => Vec::new(),
            };
            Card { body, buttons }
        }
        Phase::Idle => idle(clean, data, c),
    }
}

fn idle(clean: &DeepClean, data: &Data, c: &Ctx) -> Card {
    let t = |key: &str| c.t(&format!("dashboardQolV3.clean.{key}"));
    let rescan = ghost(c.t("deepClean.rescan"), Msg::Rescan);
    let plan = clean.plan();
    let mut card = if !clean.has_scanned {
        let begin = Button { press: clean.groups.is_some().then_some(Msg::Begin), ..ghost(t("measure"), Msg::Begin) };
        Card { body: vec![(Kind::Plain, t("measureFirst")), (Kind::Small, t("intro"))], buttons: vec![begin] }
    } else if plan.ids.is_empty() {
        Card { body: vec![(Kind::Plain, t("nothing"))], buttons: vec![rescan] }
    } else {
        let mut across = basis(plan.ids.len(), c);
        if let Some(at) = clean.scanned_at {
            let when = [("a", text(ago(c.catalog.code(), at, data.now_ms)))];
            across = format!("{across} · {}", c.ta("deepCleanV3.cache.lastMeasured", &when));
        }
        let found = c.a("dashboardQolV3.clean.found", c.size(plan.bytes));
        let body = vec![(Kind::Figure, found), (Kind::Plain, across), mode_line(data.mode, c)];
        Card { body, buttons: vec![rescan, ghost(t("review"), Msg::Begin)] }
    };
    let error = clean.scan_error.as_ref().map(|why| ("deepClean.scanErrorPrefix", why));
    if let Some((key, why)) = error {
        card.body.push((Kind::SmallBad, c.ta(key, &[("error", text(&**why))])));
    } else if let Some(why) = &clean.load_error {
        card.body.push((Kind::SmallBad, why.clone()));
    }
    card
}

/// What Prune has given back so far.
pub fn freed(d: &Dashboard, c: &Ctx) -> Option<String> {
    let stats = d.look.freed;
    if stats.freed_bytes == 0 {
        return None;
    }
    let size = c.size(stats.freed_bytes);
    let said = match stats.since {
        Some(at) => {
            c.ta("dashboardQolV3.stats.freed", &[("a", text(size)), ("b", text(medium_date(c.catalog.code(), at)))])
        }
        None => c.a("dashboardQolV3.stats.freedNoDate", size),
    };
    Some(format!("{said} {}", c.t("dashboardQolV3.stats.note")))
}

pub fn last_clean(d: &Dashboard, now_ms: u64, c: &Ctx) -> Option<String> {
    let run = d.look.last_run.as_ref()?;
    let args = [
        ("a", text(ago(c.catalog.code(), run.at, now_ms))),
        ("b", text(c.size(run.moved_bytes))),
        ("c", text(c.size(run.freed_bytes))),
    ];
    Some(c.ta(if run.ok { "backgroundV3.last.clean" } else { "backgroundV3.last.errors" }, &args))
}

/* --------------------------------------------------------- the quiet items */

pub struct Quiet {
    pub title: String,
    pub lines: Vec<Line>,
    pub button: Option<Button>,
}

fn status_word(disk: &Disk, c: &Ctx) -> String {
    disk.verdict.map_or_else(|| c.t("dashboard.driveHealth.statusUnknown"), |v| v.word().to_owned())
}

/// The word that stands where a drive has no score.
pub fn verdict_word(disk: &Disk, c: &Ctx) -> String {
    match disk.verdict {
        Some(v) if v != Verdict::Unknown => v.word().to_owned(),
        _ => c.t("dashboard.driveHealth.unknownStatus"),
    }
}

/// A hard disk's line: how warm it is, how long it has run, what Windows makes
/// of it. The sentence comes last, since it ends itself.
fn hard_disk(disk: &Disk, hours: Option<u64>, c: &Ctx) -> String {
    let warm = disk.temperature_c.map(|degrees| format!("{degrees} °C"));
    let ran = hours.map(|h| c.ta("dashboard.driveHealth.poweredOn", &[("hours", grouped_count(h))]));
    let said = c.ta("dashboard.driveHealth.reportsStatus", &[("status", text(status_word(disk, c)))]);
    [warm, ran, Some(said)].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

/// Whether there is nothing more to ask a hard disk for.
fn told(disk: &Disk) -> bool {
    disk.temperature_c.is_some() || disk.power_on_hours.is_some()
}

/// What is left of its life and how warm it is, or what Windows makes of it.
pub fn life(disk: &Disk, c: &Ctx) -> String {
    if disk.spins() {
        return hard_disk(disk, None, c);
    }
    let Some(left) = disk.life_left else {
        return c.ta("dashboard.driveHealth.reportsStatus", &[("status", text(status_word(disk, c)))]);
    };
    let mut out = c.ta("dashboard.driveHealth.lifeRemaining", &[("percent", text(left.to_string()))]);
    if let Some(degrees) = disk.temperature_c {
        out = format!("{out} · {degrees} °C");
    }
    out
}

fn drive(d: &Dashboard, c: &Ctx) -> Quiet {
    let title = c.t("dashboard.driveHealth.title");
    let only = |words: String| Quiet {
        title: c.t("dashboard.driveHealth.title"),
        lines: vec![(Kind::Plain, words)],
        button: None,
    };
    match (&d.disks, d.disk()) {
        (None, _) => only(c.t("dashboard.driveHealth.loading")),
        (Some(Err(why)), _) => only(c.ta("dashboard.driveHealth.error", &[("message", text(&**why))])),
        (Some(Ok(_)), None) => {
            let why = text("Disk health is unavailable on this machine.");
            only(c.ta("dashboard.driveHealth.error", &[("message", why)]))
        }
        (Some(Ok(_)), Some(disk)) => {
            let value = match disk.score() {
                Some(score) => c.ta("dashboard.quiet.scoreOf", &[("score", text(score.to_string()))]),
                None => verdict_word(disk, c),
            };
            let lines = vec![(Kind::Verdict, value), (Kind::Plain, life(disk, c))];
            Quiet { title, lines, button: Some(ghost(c.t("dashboard.quiet.driveDetails"), Msg::DriveDetails)) }
        }
    }
}

fn junk(data: &Data, c: &Ctx) -> Quiet {
    let clean = data.clean;
    let title = c.t("dashboard.quiet.junkTitle");
    let measure = |on: bool| Button {
        press: on.then_some(Msg::Measure),
        ..ghost(c.t("dashboard.quiet.junkMeasure"), Msg::Measure)
    };
    if clean.scanning {
        return Quiet { title, lines: vec![(Kind::Counting, measuring(clean, c))], button: Some(measure(false)) };
    }
    if clean.has_scanned && clean.scan_error.is_none() {
        let (bytes, rules) = clean.junk();
        let lines = vec![(Kind::Figure, c.size(bytes)), (Kind::Plain, basis(rules, c))];
        let open = ghost(c.t("dashboard.quiet.openDeepClean"), Msg::Go(Screen::DeepClean));
        return Quiet { title, lines, button: Some(open) };
    }
    let mut lines = vec![(Kind::Counting, c.t("dashboard.quiet.junkNotMeasured"))];
    if let Some(why) = &clean.scan_error {
        lines.push((Kind::Plain, c.ta("dashboard.quiet.junkError", &[("message", text(&**why))])));
    }
    Quiet { title, lines, button: Some(measure(clean.groups.is_some() && !clean.busy())) }
}

fn left_behind(data: &Data, c: &Ctx) -> Quiet {
    let title = c.t("dashboard.quiet.leftTitle");
    if !data.measured {
        return Quiet { title, lines: vec![(Kind::Small, c.t("dashboard.measuring"))], button: None };
    }
    let broken = data.programs.iter().filter(|p| p.is_orphaned()).count();
    if broken == 0 {
        return Quiet { title, lines: vec![(Kind::Plain, c.t("dashboard.quiet.leftNone"))], button: None };
    }
    let value = c.ta("dashboard.quiet.leftCount", &[("count", count(broken))]);
    let review = ghost(c.t("dashboard.quiet.leftReview"), Msg::Go(Screen::Applications));
    Quiet { title, lines: vec![(Kind::Verdict, value)], button: Some(review) }
}

pub fn quiet(d: &Dashboard, data: &Data, c: &Ctx) -> [Quiet; 3] {
    [drive(d, c), junk(data, c), left_behind(data, c)]
}

/* ------------------------------------------------------ the drive's details */

/// One more line than the card says: how long it has run, or what Windows
/// would need to say more.
pub fn more_life(disk: &Disk, c: &Ctx) -> String {
    if disk.spins() {
        let said = hard_disk(disk, disk.power_on_hours, c);
        return if told(disk) { said } else { format!("{said} {}", c.t("dashboard.driveHealth.needsAdminDisk")) };
    }
    let said = life(disk, c);
    if disk.life_left.is_none() {
        return format!("{said} {}", c.t("dashboard.driveHealth.needsAdmin"));
    }
    match disk.power_on_hours {
        Some(h) => format!("{said} · {}", c.ta("dashboard.driveHealth.poweredOn", &[("hours", grouped_count(h))])),
        None => said,
    }
}

pub fn made_of(disk: &Disk) -> String {
    [Some(&disk.model), disk.media.as_ref(), disk.bus.as_ref()]
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(" · ")
}

pub fn note(note: &Note, c: &Ctx) -> String {
    match note {
        Note::NotApproved => c.t("dashboard.driveHealth.notApproved"),
        Note::NoWear => c.t("dashboard.driveHealth.noWearData"),
        Note::NoTemperature => c.t("dashboard.driveHealth.noTemperature"),
        Note::Failed(why) => why.clone(),
    }
}

/// "Read drive wear", or a hard disk's temperature: only where the drive has
/// not said.
pub fn wear_button(d: &Dashboard, disk: &Disk, c: &Ctx) -> Option<Button> {
    let known = if disk.spins() { told(disk) } else { disk.life_left.is_some() };
    if known {
        return None;
    }
    let ask = if disk.spins() { "readTemperature" } else { "readWear" };
    let key = if d.reading_wear { "waitingApproval" } else { ask };
    let word = c.t(&format!("dashboard.driveHealth.{key}"));
    Some(Button { word, look: Look::Ghost, press: (!d.reading_wear).then_some(Msg::ReadWear) })
}

/// What the drive counts, each with how it reads: nothing, good, a warning, bad.
pub fn smart(s: &Smart, c: &Ctx) -> Vec<(String, String, Kind)> {
    // Decimal, as drives are sold and rated.
    let tb = |bytes: u128| format!("{:.1} TB", bytes as f64 / 1e12);
    let row = |key: &str, value: String, kind: Kind| (c.t(&format!("dashboard.smart.{key}")), value, kind);
    let of = |n: u64, some: Kind, none: Kind| if n > 0 { some } else { none };
    vec![
        row("powerOnHours", grouped(s.power_on_hours), Kind::Said),
        row("powerCycles", grouped(s.power_cycles), Kind::Said),
        row("dataWritten", tb(s.bytes_written.into()), Kind::Said),
        row("dataRead", tb(s.bytes_read.into()), Kind::Said),
        row("spareBlocks", format!("{}%", s.available_spare_percent), Kind::Said),
        row("unsafeShutdowns", grouped(s.unsafe_shutdowns), of(s.unsafe_shutdowns, Kind::SmallWarning, Kind::Said)),
        row("mediaErrors", grouped(s.media_errors), of(s.media_errors, Kind::Bad, Kind::Good)),
        row("errorLogEntries", grouped(s.error_log_entries), Kind::Said),
    ]
}

pub fn uncorrected(disk: &Disk, c: &Ctx) -> Option<String> {
    let (read, write) = (disk.read_errors.unwrap_or(0), disk.write_errors.unwrap_or(0));
    let args = [("read", grouped_count(read)), ("write", grouped_count(write))];
    (read > 0 || write > 0).then(|| c.ta("dashboard.driveHealth.uncorrectedErrors", &args))
}

/// How much an uninstall took off, and "freed" if it is gone for good.
pub fn entry_size(entry: &super::state::Entry, c: &Ctx) -> String {
    let size = prune_core::programs::view::format_bytes(entry.bytes, c.units);
    if entry.freed { format!("{size} {}", c.t("dashboard.recentActivity.freed")) } else { size }
}

/// The title and the button of the card for startup programs that can wait.
pub fn waiting(n: usize, c: &Ctx) -> (String, String) {
    (c.ta("startup.recommended.card", &[("n", count(n))]), c.t("startup.recommended.review"))
}
