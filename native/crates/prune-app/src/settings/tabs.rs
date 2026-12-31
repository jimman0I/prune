//! What is on each tab, in 3.x's order and words.
use super::blocks::IconChoice;
use super::blocks::TabLine;
use crate::appicon::{self, Design};
use crate::bar::{self, Bar};
use crate::screen::Screen;
use prune_core::accent::{self, Accent};
use prune_core::clean::junk_patterns::is_preselected;
use prune_core::clean::schedule::{LocalZone, next_run, schedule_of};
use prune_core::clean::scheduled_task::{TaskStatus, Unsupported};
use prune_core::i18n::FluentValue;
use prune_core::integration::explorer_menu::Reason;
use prune_core::interface;
use prune_core::programs::view::format_short_date_time;
use prune_core::relative_time::ago;
use prune_core::settings::{Settings, SizeUnits, ThemeChoice};
use serde_json::{Value, json};

use super::blocks::{Block, Check, Choice, Control, Entry, Look, Panel, Pick, Press, Row, Swatch, Tone};
use super::state::{Import, Msg, PickId, SettingsPage, Slot, Tab, Trouble, automation, is_on, is_true, list, patterns};
use crate::deep_clean::state::{Mode, VERSION, saved_mode};
use crate::density;
use crate::disk_map;
use prune_core::whats_new::entry_for;

/// The languages under their own names (3.x `i18n/languages.js`).
pub const LANGUAGE_NAMES: [(&str, &str); 40] = [
    ("en", "English"),
    ("af", "Afrikaans"),
    ("ar", "العربية"),
    ("ca", "Català"),
    ("cs", "Čeština"),
    ("cy", "Cymraeg"),
    ("da", "Dansk"),
    ("de", "Deutsch"),
    ("el", "Ελληνικά"),
    ("es", "Español"),
    ("et", "Eesti"),
    ("fi", "Suomi"),
    ("fr", "Français"),
    ("he", "עברית"),
    ("hu", "Magyar"),
    ("id", "Bahasa Indonesia"),
    ("is", "Íslenska"),
    ("it", "Italiano"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("lt", "Lietuvių"),
    ("ms", "Bahasa Melayu"),
    ("nb", "Norsk"),
    ("nl", "Nederlands"),
    ("pl", "Polski"),
    ("ps", "پښتو"),
    ("pt-BR", "Português (Brasil)"),
    ("pt", "Português"),
    ("ro", "Română"),
    ("ru", "Русский"),
    ("sk", "Slovenčina"),
    ("sq", "Shqip"),
    ("sr", "Српски"),
    ("sv", "Svenska"),
    ("th", "ไทย"),
    ("tr", "Türkçe"),
    ("uk", "Українська"),
    ("vi", "Tiếng Việt"),
    ("zh-CN", "简体中文"),
    ("zh-TW", "繁體中文"),
];

const WEEKDAYS: [&str; 7] = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"];

/// What Task Scheduler reports for a task that is well, running, or has not run.
const QUIET_RESULTS: [i64; 5] = [0, 1, 267_009, 267_011, 267_014];

#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    pub app: disk_map::Ctx<'a>,
    pub settings: &'a Settings,
    pub language: &'a str,
    pub now_ms: u64,
    /// What the taskbar icons sit on, for the pictures of them.
    pub taskbar_light: bool,
}

impl Ctx<'_> {
    pub fn t(&self, key: &str) -> String {
        self.app.t(key)
    }

    /// A sentence with one thing in it, whatever the sentence calls that thing.
    pub fn with(&self, key: &str, what: &str) -> String {
        const NAMES: [&str; 8] = ["a", "m", "p", "error", "message", "value", "version", "domain"];
        self.app.ta(key, &NAMES.map(|name| (name, FluentValue::from(what.to_owned()))))
    }

    fn counted(&self, key: &str, n: usize) -> String {
        self.app.ta(key, &[("count", prune_core::i18n::count(n))])
    }

    fn trouble(&self, t: &Trouble) -> String {
        if t.why.is_empty() { self.t(&t.key) } else { self.with(&t.key, &t.why) }
    }
}

pub fn panels(s: &SettingsPage, c: &Ctx) -> Vec<Panel> {
    match s.tab {
        Tab::General => general(s, c),
        Tab::Appearance => appearance(s, c),
        Tab::Uninstall => uninstall(c),
        Tab::Cleanup => cleanup(s, c),
        Tab::About => vec![about(c)],
    }
}

/* -------------------------------------------------------------- pieces */

/// A setting: its name, a line about it, and what changes it.
fn setting(c: &Ctx, prefix: &str, control: Control) -> Row {
    let about = vec![(c.t(&format!("{prefix}.description")), Tone::Quiet)];
    Row { title: c.t(&format!("{prefix}.title")), size: 13.5, tone: Tone::Plain, about, control: Some(control) }
}

fn switch(on: bool, press: Option<Msg>) -> Control {
    Control::Switch { on, word: String::new(), press }
}

fn flips(key: &'static str, on: bool) -> Control {
    switch(on, Some(Msg::Set(key, json!(!on))))
}

/// A setting that is off until it says `true`.
fn opt_in(c: &Ctx, prefix: &str, key: &'static str) -> Row {
    setting(c, prefix, flips(key, is_true(c.settings, key)))
}

/// A setting that is on until it says `false`.
fn opt_out(c: &Ctx, prefix: &str, key: &'static str) -> Row {
    setting(c, prefix, flips(key, is_on(c.settings, key)))
}

fn ghost(word: String, press: Option<Msg>) -> Press {
    Press { word, look: Look::Ghost, press }
}

fn field(slot: Slot, name: String, placeholder: &str, value: &str, button: Option<Press>) -> Block {
    Block::Field { slot, name, placeholder: placeholder.into(), value: value.into(), mono: true, button }
}

/// The field a list is added to, and its button.
fn adds(s: &SettingsPage, c: &Ctx, slot: Slot, name: &str, placeholder: &str) -> Block {
    let written = !s.typed(slot).trim().is_empty();
    let add = ghost(c.t("settings.exclusions.add"), written.then_some(Msg::Submit(slot)));
    field(slot, c.t(name), placeholder, s.typed(slot), Some(add))
}

/// Notes under a setting: the first one stands further off.
fn notes(panel: &mut Panel, first: f32, between: f32, size: f32, notes: Vec<(String, Tone)>) {
    for (i, (words, tone)) in notes.into_iter().enumerate() {
        panel.say(if i == 0 { first } else { between }, words, tone, size);
    }
}

fn date(ms: i64) -> String {
    u64::try_from(ms).ok().and_then(format_short_date_time).unwrap_or_else(|| "\u{2014}".into())
}

/* ------------------------------------------------------------- general */

/// The accent: the five, one of your own, and for that one its box and
/// sliders.
fn accent_picker(s: &SettingsPage, c: &Ctx, look: &mut Panel) {
    let now = Accent::of(c.settings);
    // The page's own colour says which theme is on.
    let dark = c.app.palette.bg_base.r < 0.5;
    let own = match now {
        Accent::Custom(rgb) => Some(rgb),
        _ => None,
    };
    let mut all: Vec<Swatch> = Accent::PRESETS
        .into_iter()
        .map(|a| Swatch {
            word: c.t(&format!("settings.accent.{}", a.stored())),
            colour: Some(a.tones(dark).accent),
            on: a == now,
            msg: Msg::Set(accent::KEY, json!(a.stored())),
        })
        .collect();
    let start = own.unwrap_or_else(|| now.tones(dark).accent);
    all.push(Swatch {
        word: c.t("settings.accent.custom"),
        colour: own,
        on: own.is_some(),
        msg: Msg::Set(accent::KEY, json!(Accent::Custom(start).stored())),
    });
    let words = Row { size: 14.0, control: None, ..setting(c, "settings.accent", Control::Buttons(Vec::new())) };
    look.row(words);
    look.put(10.0, Block::Swatches { name: c.t("settings.accent.title"), all });
    let Some(saved) = own else { return };
    let shown = s.sliding.unwrap_or(saved);
    let hex = Accent::Custom(shown).stored();
    let typed = s.typed.get(&Slot::Accent).cloned().unwrap_or(hex);
    let hint = c.t("settings.accent.field");
    look.put(12.0, field(Slot::Accent, hint.clone(), &hint, &typed, None));
    let names = ["red", "green", "blue_channel"].map(|k| c.t(&format!("settings.accent.{k}")));
    look.put(10.0, Block::Channels { names, rgb: shown });
    if let Some(t) = s.troubles.get(&Slot::Accent) {
        look.say(8.0, c.trouble(t), Tone::Danger, 12.5);
    }
    if Accent::Custom(shown).looks_like_a_warning() {
        look.say(8.0, c.t("settings.accent.warns"), Tone::Warning, 12.5);
    }
}

fn appearance(s: &SettingsPage, c: &Ctx) -> Vec<Panel> {
    let set = c.settings;
    let mut look = Panel::default();
    let themes = [(ThemeChoice::System, "System"), (ThemeChoice::Light, "Light"), (ThemeChoice::Dark, "Dark")];
    let theme = prune_core::settings::effective_theme(set);
    let themes = themes
        .map(|(theme_of, word)| {
            Choice::new(c.t(&format!("themeToggle.option{word}")), theme_of == theme, Msg::Theme(theme_of))
        })
        .into();
    look.row(Row { size: 14.0, ..setting(c, "settings.appearance", Control::Chips(themes)) });
    accent_picker(s, c, &mut look);
    icon_picker(c, &mut look);
    let tight = set.rest.get(density::KEY).and_then(Value::as_str) == Some(density::COMPACT);
    let heights = [("comfortable", !tight), (density::COMPACT, tight)]
        .map(|(word, on)| Choice::new(c.t(&format!("settings.rows.{word}")), on, Msg::Set(density::KEY, json!(word))));
    look.row(Row { size: 14.0, ..setting(c, "settings.rows", Control::Chips(heights.into())) });
    vec![look, side_bar(s, c)]
}

/// The four app icons, drawn as Prune would draw them now.
fn icon_picker(c: &Ctx, look: &mut Panel) {
    let picked = Design::of(c.settings);
    let accent = appicon::accent_of(c.settings);
    let light = c.taskbar_light;
    let all = Design::ALL.map(|design| IconChoice {
        word: c.t(&format!("settings.appIcon.{}", design.word())),
        look: appicon::Look { design, accent, light },
        on: design == picked,
        msg: Msg::Set(appicon::KEY, json!(design.word())),
    });
    look.row(Row {
        title: c.t("settings.appIcon.title"),
        size: 14.0,
        tone: Tone::Plain,
        about: vec![(c.t("settings.appIcon.description"), Tone::Quiet)],
        control: None,
    });
    look.put(10.0, Block::Icons { name: c.t("settings.appIcon.title"), all: all.into() });
}

/// The side bar: how it looks, its side, and its tabs.
fn side_bar(s: &SettingsPage, c: &Ctx) -> Panel {
    let bar = Bar::of(c.settings);
    let mode = interface::mode(c.settings);
    let mut p = Panel::default();
    let looks = [("icons", false), ("names", true)].map(|(word, names)| {
        let msg = Msg::Set(bar::NAMES_KEY, json!(names));
        Choice::new(c.t(&format!("settings.sidebarLook.{word}")), bar.names == names, msg)
    });
    p.row(Row { size: 14.0, ..setting(c, "settings.sidebarLook", Control::Chips(looks.into())) });
    let sides = [("left", false), ("right", true)].map(|(word, right)| {
        let msg = Msg::Set(bar::SIDE_KEY, json!(word));
        Choice::new(c.t(&format!("settings.sidebarSide.{word}")), bar.right == right, msg)
    });
    p.row(Row { size: 14.0, ..setting(c, "settings.sidebarSide", Control::Chips(sides.into())) });
    let about = vec![(c.t("settings.sidebarTabs.description"), Tone::Quiet)];
    let title = c.t("settings.sidebarTabs.title");
    p.row(Row { title, size: 14.0, tone: Tone::Plain, about, control: None });

    let line = |screen: Screen, on: bool| {
        let flip = match crate::features::setting(screen) {
            Some(key) => Msg::Set(key, json!(!on)),
            None => Msg::Set(bar::HIDDEN_KEY, bar.hiding(screen, on)),
        };
        let name = c.t(screen.nav_key_in(mode));
        TabLine { screen, name, on, flip, moves: None, held: s.held == Some(screen) }
    };
    let (shown, out): (Vec<Screen>, Vec<Screen>) = bar.arranged().into_iter().partition(|s| bar.shows(*s));
    let moving = |at: usize, screen: Screen| {
        let mut line = line(screen, true);
        let step = |word: &str, by: i8, possible: bool| {
            let said = format!("{}: {}", c.t(word), line.name);
            (said, possible.then(|| Msg::Set(bar::ORDER_KEY, bar.moved(screen, by))))
        };
        let up = step("settings.sidebarTabs.up", -1, at > 0);
        let down = step("settings.sidebarTabs.down", 1, at + 1 < shown.len());
        line.moves = Some([up, down]);
        line
    };
    let inside = shown.iter().enumerate().map(|(at, screen)| moving(at, *screen)).collect();
    p.put(10.0, Block::Tabs(inside));
    if !out.is_empty() {
        p.put(16.0, Block::Heading(c.t("settings.sidebarTabs.hidden")));
        p.put(8.0, Block::Tabs(out.into_iter().map(|screen| line(screen, false)).collect()));
    }
    p
}

fn general(s: &SettingsPage, c: &Ctx) -> Vec<Panel> {
    let set = c.settings;
    let mut look = Panel::default();
    let modes = [(interface::Mode::Simple, "simple"), (interface::Mode::Full, "full")];
    let modes = modes.map(|(mode, word)| {
        let picked = interface::mode(set) == mode;
        Choice::new(c.t(&format!("modeChoice.{word}")), picked, Msg::Set("interfaceMode", json!(word)))
    });
    let modes = Control::Chips(modes.into());
    look.row(Row { size: 14.0, ..setting(c, "settings.interfaceMode", modes) });

    let mut p = Panel::default();
    let languages = LANGUAGE_NAMES.map(|(code, name)| Choice::new(name, code == set.language, Msg::Language(code)));
    p.row(setting(c, "settings.language", pick(c, PickId::Language, "settings.language.title", languages.into())));
    let units = [(SizeUnits::Windows, "windows"), (SizeUnits::Binary, "binary"), (SizeUnits::Decimal, "decimal")];
    let units = units.map(|(unit, key)| {
        Choice::new(c.t(&format!("sizeUnitsV1.options.{key}")), unit == set.size_units, Msg::Units(unit))
    });
    p.row(setting(c, "sizeUnitsV1.setting", pick(c, PickId::Units, "sizeUnitsV1.setting.title", units.into())));
    let tray = set.minimize_to_tray;
    p.row(setting(c, "settings.minimizeToTray", switch(tray, Some(Msg::Tray(!tray)))));
    sign_in(s, c, &mut p);
    menu(s, c, &mut p);
    let low = set.rest.get("lowDiskWarning").and_then(Value::as_u64).filter(|n| [0, 5, 10, 15].contains(n));
    let low = low.unwrap_or(10);
    let percents = [0u64, 5, 10, 15].map(|n| {
        let word = if n == 0 { c.t("settings.automation.off") } else { format!("{n}%") };
        Choice::new(word, n == low, Msg::Set("lowDiskWarning", json!(n)))
    });
    let title = "dashboardQolV3.lowDisk.setting.title";
    p.row(setting(c, "dashboardQolV3.lowDisk.setting", pick(c, PickId::LowDisk, title, percents.into())));
    p.row(opt_in(c, "settings.lowPowerMode", "lowPowerMode"));
    admin(s, c, &mut p);
    updates(s, c, &mut p);
    p.row(opt_in(c, "settings.showFreeSpace", "showFreeSpaceOnMap"));
    saved_scans(s, c, &mut p);
    vec![look, p]
}

fn pick(c: &Ctx, id: PickId, name: &str, choices: Vec<Choice>) -> Control {
    Control::Pick(Pick { id, name: c.t(name), choices, mono: false })
}

fn sign_in(s: &SettingsPage, c: &Ctx, p: &mut Panel) {
    let held = &s.sign_in;
    let now = held.value.as_ref();
    let supported = now.is_some_and(|v| v.supported);
    let enabled = supported && now.is_some_and(|v| v.enabled);
    let minimized = supported && now.is_some_and(|v| v.minimized);
    let turn = Msg::SetSignIn { enabled: !enabled, minimized: !enabled };
    p.row(setting(c, "backgroundV3.startup", switch(enabled, (supported && !held.busy).then_some(turn))));
    let quietly = Msg::SetSignIn { enabled: true, minimized: !minimized };
    p.put(16.0, Block::Rule).put(
        16.0,
        Block::Row(Row {
            title: c.t("backgroundV3.startup.minimizedTitle"),
            size: 13.5,
            tone: if enabled { Tone::Plain } else { Tone::Muted },
            about: vec![(c.t("backgroundV3.startup.minimizedNote"), Tone::Quiet)],
            control: Some(switch(minimized, (enabled && !held.busy).then_some(quietly))),
        }),
    );
    let mut said = failures(c, "backgroundV3.startup", &held.load_error, &held.save_error);
    if let Some(v) = now {
        if !supported {
            said.push((c.t("backgroundV3.startup.unsupported"), Tone::Muted));
        }
        if supported && v.disabled_by_windows {
            said.push((c.t("backgroundV3.startup.disabledByWindows"), Tone::Quiet));
        }
        if supported && v.foreign && !enabled {
            said.push((c.t("backgroundV3.startup.foreign"), Tone::Quiet));
        }
        if enabled && v.run_as_admin {
            said.push((c.t("backgroundV3.startup.adminConflict"), Tone::Warning));
        }
    }
    notes(p, 16.0, 8.0, 12.5, said);
}

fn failures(c: &Ctx, prefix: &str, load: &Option<String>, save: &Option<String>) -> Vec<(String, Tone)> {
    let one = |key: &str, why: &Option<String>| {
        why.as_ref().map(|why| (c.with(&format!("{prefix}.{key}"), why), Tone::Danger))
    };
    [one("loadFailed", load), one("saveFailed", save)].into_iter().flatten().collect()
}

fn menu(s: &SettingsPage, c: &Ctx, p: &mut Panel) {
    let held = &s.menu;
    let now = held.value.as_ref();
    let supported = now.is_some_and(|v| v.unsupported.is_none());
    let enabled = supported && now.is_some_and(|v| v.enabled);
    // The words Windows will show, also before the menu has been read.
    let words = prune_core::integration::captions::captions_for(c.language);
    let args = [("a", FluentValue::from(words.shred)), ("b", FluentValue::from(words.find))];
    let control = switch(enabled, (supported && !held.busy).then_some(Msg::SetMenu(!enabled)));
    p.row(Row {
        title: c.t("explorerV3.menu.title"),
        size: 13.5,
        tone: Tone::Plain,
        about: vec![
            (c.app.ta("explorerV3.menu.description", &args), Tone::Quiet),
            (c.t("explorerV3.menu.showMore"), Tone::Muted),
        ],
        control: Some(control),
    });
    let mut said = failures(c, "explorerV3.menu", &held.load_error, &held.save_error);
    match now.and_then(|v| v.unsupported) {
        Some(Reason::UnsafePath) => said.push((c.t("explorerV3.menu.unsafePath"), Tone::Muted)),
        Some(Reason::NotInstalled) => said.push((c.t("explorerV3.menu.unsupported"), Tone::Muted)),
        None => {}
    }
    if supported && now.is_some_and(|v| v.incomplete) {
        said.push((c.t("explorerV3.menu.incomplete"), Tone::Quiet));
    }
    if supported && now.is_some_and(|v| v.foreign) {
        said.push((c.t("explorerV3.menu.foreign"), Tone::Quiet));
    }
    notes(p, 16.0, 8.0, 12.5, said);
}

fn admin(s: &SettingsPage, c: &Ctx, p: &mut Panel) {
    let held = &s.admin;
    let now = held.value.as_ref();
    let supported = now.is_some_and(|v| v.supported);
    let enabled = supported && now.is_some_and(|v| v.enabled);
    let elevated = now.is_some_and(|v| v.elevated_now);
    let turn = (supported && !held.busy).then_some(Msg::SetAdmin(!enabled));
    p.row(setting(c, "runAsAdminV3", switch(enabled, turn)));
    p.put(16.0, Block::Rule);
    p.put(16.0, Block::Heading(c.t("runAsAdminV3.costsHeading")));
    let costs = ["costUac", "costDragDrop", "costStartup", "costRights"].map(|k| c.t(&format!("runAsAdminV3.{k}")));
    p.put(8.0, Block::Bullets(costs.into()));
    let mut said = failures(c, "runAsAdminV3", &held.load_error, &held.save_error);
    if now.is_some() && !supported {
        said.push((c.t("runAsAdminV3.unsupported"), Tone::Muted));
    }
    if elevated {
        said.push((c.t("runAsAdminV3.running"), Tone::Plain));
    }
    if supported && enabled != elevated {
        said.push((c.t("runAsAdminV3.nextStart"), Tone::Quiet));
    }
    if enabled && now.is_some_and(|v| v.starts_with_windows) {
        said.push((c.t("runAsAdminV3.startupConflict"), Tone::Warning));
    }
    notes(p, 16.0, 8.0, 12.5, said);
    if enabled && !elevated {
        p.put(12.0, Block::Restart);
    }
}

fn updates(s: &SettingsPage, c: &Ctx, p: &mut Panel) {
    let checks = is_true(c.settings, "updateCheck");
    p.row(opt_in(c, "settings.updateCheck", "updateCheck"));
    let alone = is_true(c.settings, "autoInstallUpdates");
    let turn = checks.then(|| Msg::Set("autoInstallUpdates", json!(!alone)));
    p.put(16.0, Block::Rule).put(
        16.0,
        Block::Row(Row {
            tone: if checks { Tone::Plain } else { Tone::Muted },
            ..setting(c, "settings.autoInstallUpdates", switch(alone, turn))
        }),
    );
    if !checks {
        return;
    }
    match &s.update {
        _ if s.checking => {
            p.put(16.0, Block::Rule).say(16.0, c.t("settings.updateStatus.checking"), Tone::Muted, 12.5);
        }
        None => {}
        Some(Err(why)) => {
            let words = c.with("settings.updateStatus.loadError", why);
            p.put(16.0, Block::Rule).say(16.0, words, Tone::Warning, 12.5);
        }
        Some(Ok(found)) if found.newer => {
            let word = c.t("settings.updateStatus.openDownloadPage");
            let open = Press { word, look: Look::Primary, press: Some(Msg::OpenDownload) };
            p.put(16.0, Block::Rule).put(
                16.0,
                Block::Row(Row {
                    title: String::new(),
                    size: 13.5,
                    tone: Tone::Plain,
                    about: vec![(c.with("settings.updateStatus.newerAvailable", &found.version()), Tone::Plain)],
                    control: Some(Control::Buttons(vec![open])),
                }),
            );
        }
        Some(Ok(_)) => {
            let words = c.with("settings.updateStatus.upToDate", VERSION);
            p.put(16.0, Block::Rule).say(16.0, words, Tone::Muted, 12.5);
        }
    }
    if let Some(why) = &s.open_error {
        p.say(8.0, c.with("settings.updateStatus.openPageError", why), Tone::Danger, 12.5);
    }
}

fn saved_scans(s: &SettingsPage, c: &Ctx, p: &mut Panel) {
    let on = is_on(c.settings, "rememberDiskMapScans");
    p.row(setting(c, "diskMapQolV3.setting", switch(on, Some(Msg::Remember(!on)))));
    let (count, bytes) = s.scans;
    if count > 0 {
        let size = FluentValue::from(c.app.size(bytes));
        let words = c.app.ta("diskMapQolV3.setting.usage", &[("a", prune_core::i18n::count(count)), ("b", size)]);
        p.put(12.0, Block::Text { words, tone: Tone::Muted, size: 12.5, mono: true, live: false });
    }
    if !on && count > 0 && !s.scans_kept {
        let free = !s.deleting_scans;
        p.say(12.0, c.t("diskMapQolV3.setting.deleteQuestion"), Tone::Plain, 12.5);
        let delete = Press {
            word: c.t("diskMapQolV3.setting.deleteNow"),
            look: Look::Danger,
            press: free.then_some(Msg::DeleteScans),
        };
        let keep = ghost(c.t("diskMapQolV3.setting.keep"), free.then_some(Msg::KeepScans));
        p.put(8.0, Block::Buttons(vec![delete, keep]));
    }
    if let Some(why) = &s.scans_error {
        p.say(8.0, c.with("diskMapQolV3.setting.deleteFailed", why), Tone::Danger, 12.5);
    } else if s.scans_deleted && count == 0 {
        p.say(8.0, c.t("diskMapQolV3.setting.deleted"), Tone::Quiet, 12.5);
    }
}

/* ----------------------------------------------------------- uninstall */

fn uninstall(c: &Ctx) -> Vec<Panel> {
    let headed = |key: &str| {
        let mut p = Panel::default();
        p.put(0.0, Block::Heading(c.t(key)));
        p
    };
    let mut before = headed("settings.uninstallTab.beforeHeading");
    before
        .row(opt_out(c, "settings.uninstallTab.restorePointUninstall", "restorePointEveryUninstall"))
        .row(opt_in(c, "settings.restorePointCleanup", "createRestorePoint"))
        .row(opt_in(c, "settings.uninstallTab.registryBackup", "registryBackupBeforeUninstall"));
    let mut during = headed("wizardV5.setting.heading");
    during.row(opt_in(c, "wizardV5.setting", "answerUninstallWizards"));
    let mut after = headed("settings.uninstallTab.afterHeading");
    after
        .row(opt_out(c, "settings.uninstallTab.scanLeftovers", "scanLeftoversAfterUninstall"))
        .row(opt_in(c, "settings.uninstallTab.preselect", "preselectLeftovers"))
        .row(opt_in(c, "settings.uninstallTab.deleteLockedFiles", "deleteLockedFilesOnRestart"))
        .row(opt_out(c, "settings.uninstallTab.keepHistory", "keepUninstallHistory"));
    let mut to = headed("settings.uninstallTab.destinationHeading");
    let saved = c.settings.rest.get("leftoverDestination").and_then(Value::as_str);
    let chosen = saved.filter(|d| matches!(*d, "recycle" | "permanent")).unwrap_or("quarantine");
    let choices = ["quarantine", "recycle", "permanent"].map(|d| {
        let key = format!("settings.uninstallTab.leftoverOptions.{d}");
        Choice {
            about: c.t(&format!("{key}.description")),
            mark: (d == "quarantine").then(|| c.t("guide.recommended")),
            ..Choice::new(c.t(&format!("{key}.label")), d == chosen, Msg::Set("leftoverDestination", json!(d)))
        }
    });
    let name = c.t("settings.uninstallTab.destinationHeading");
    to.put(12.0, Block::Radios { name, choices: choices.into() });
    if chosen == "permanent" {
        to.say(16.0, c.t("settings.uninstallTab.permanentWarning"), Tone::Danger, 12.5);
    }
    to.text(12.0, c.t("settings.uninstallTab.registryNote"), Tone::Muted, 12.0);
    vec![before, during, after, to]
}

/* ------------------------------------------------------------- cleanup */

fn cleanup(s: &SettingsPage, c: &Ctx) -> Vec<Panel> {
    vec![
        schedule(s, c),
        deep_clean(s, c),
        locations(s, c),
        imported(s, c),
        junk_patterns(s, c),
        quarantine(s, c),
        exclusions(s, c),
        cookies(s, c),
        sandbox(s, c),
        warnings(c),
    ]
}

fn schedule(s: &SettingsPage, c: &Ctx) -> Panel {
    let a = automation(c.settings);
    let on = a.get("enabled") == Some(&json!(true));
    let word = c.t(if on { "settings.automation.scheduled" } else { "settings.automation.off" });
    let control = Control::Switch { on, word, press: Some(Msg::Schedule("enabled", json!(!on))) };
    let mut p = Panel::default();
    p.row(Row { size: 14.0, ..setting(c, "settings.automation", control) });
    if !on {
        return p;
    }
    let text = |key: &str, or: &'static str| a.get(key).and_then(Value::as_str).unwrap_or(or).to_owned();
    let figure = |key: &str, or: u64| a.get(key).and_then(Value::as_u64).unwrap_or(or);
    let mono = |id: PickId, name: &str, choices: Vec<Choice>| {
        let name = c.t(&format!("settings.automation.{name}"));
        (name.clone(), vec![Pick { id, name, choices, mono: true }])
    };
    let often = text("frequency", "weekly");
    let one_of = |key: &'static str, all: [(&str, &str); 2], now: &str| {
        all.map(|(value, word)| {
            Choice::new(c.t(&format!("settings.automation.{word}")), value == now, Msg::Schedule(key, json!(value)))
        })
        .to_vec()
    };
    let every = one_of("frequency", [("daily", "everyDay"), ("weekly", "everyWeek")], &often);
    let mut fields = vec![mono(PickId::Frequency, "howOften", every)];
    if often == "weekly" {
        let days = WEEKDAYS.iter().enumerate().map(|(i, day)| {
            let word = c.t(&format!("settings.automation.weekdays.{day}"));
            Choice::new(word, i as u64 == figure("weekday", 0), Msg::Schedule("weekday", json!(i)))
        });
        fields.push(mono(PickId::Weekday, "day", days.collect()));
    }
    let clock = |key: &'static str, last: u64, now: u64| -> Vec<Choice> {
        (0..=last).map(|n| Choice::new(format!("{n:02}"), n == now, Msg::Schedule(key, json!(n)))).collect()
    };
    let (at, mut hour) = mono(PickId::Hour, "at", clock("hour", 23, figure("hour", 2)));
    hour.extend(mono(PickId::Minute, "at", clock("minute", 59, figure("minute", 0))).1);
    fields.push((at, hour));
    let task = text("task", "scan");
    let mut does = one_of("task", [("scan", "measureOnly"), ("clean", "clean")], &task);
    // Set from the Scheduled clean screen: shown here as what it is.
    if task == "safe" {
        does.push(Choice::new(c.t("settings.automation.safe"), true, Msg::Schedule("task", json!("safe"))));
    }
    fields.push(mono(PickId::Task, "whatItDoes", does));
    p.put(16.0, Block::Picks(fields));
    if task == "clean" {
        p.put(16.0, Block::Warn(c.t("settings.automation.cleanWarning")));
    }
    let next = schedule_of(Some(&Value::Object(a.clone()))).map(|when| next_run(&when, c.now_ms as i64, &LocalZone));
    let next = next.map_or_else(|| "\u{2014}".into(), date);
    p.text(16.0, format!("{} {next}", c.t("settings.automation.nextRun")), Tone::Quiet, 12.0);
    if let Some(last) = s.ran.result.as_ref().filter(|_| !s.ran.by_windows) {
        let at = last["at"].as_i64().map_or_else(|| "\u{2014}".into(), date);
        let failed = last["ok"] == false;
        let how = last[if failed { "error" } else { "summary" }].as_str().unwrap_or_default();
        let words = format!("{} {at} \u{2014} {how}", c.t("settings.automation.lastRun"));
        p.text(4.0, words, if failed { Tone::Danger } else { Tone::Quiet }, 12.0);
    }
    when_closed(s, c, &mut p, task == "clean");
    p
}

/// "Also run when Prune is closed" (3.x `BackgroundCleanSetting.jsx`).
fn when_closed(s: &SettingsPage, c: &Ctx, p: &mut Panel, cleans: bool) {
    let held = &s.task;
    let nothing = TaskStatus::default();
    let now = held.value.as_ref();
    let v = now.unwrap_or(&nothing);
    let supported = now.is_some() && v.unsupported.is_none();
    let exists = supported && v.exists;
    let can = now.is_some() && !held.busy && (exists || (supported && cleans));
    p.put(20.0, Block::Rule)
        .put(20.0, Block::Row(setting(c, "backgroundV3.task", switch(exists, can.then_some(Msg::SetTask(!exists))))));
    let mut said = failures(c, "backgroundV3.task", &held.load_error, &held.save_error);
    match v.unsupported {
        Some(Unsupported::CliMissing) => said.push((c.t("backgroundV3.task.cliMissing"), Tone::Muted)),
        Some(Unsupported::Unpackaged) => said.push((c.t("backgroundV3.task.unsupported"), Tone::Muted)),
        None if supported && !cleans && !exists => said.push((c.t("backgroundV3.task.needsClean"), Tone::Muted)),
        None => {}
    }
    if supported {
        said.push((c.t("backgroundV3.task.detail"), Tone::Quiet));
    }
    if exists && v.in_sync == Some(false) {
        said.push((c.t("backgroundV3.task.outOfSync"), Tone::Warning));
    }
    if let Some(at) = v.next_run.filter(|_| exists) {
        said.push((c.with("backgroundV3.task.nextRun", &date(at)), Tone::Quiet));
    }
    let code = v.last_task_result.filter(|code| exists && v.last_run.is_some() && !QUIET_RESULTS.contains(code));
    if let Some(code) = code {
        said.push((c.with("backgroundV3.task.taskFailed", &code.to_string()), Tone::Warning));
    }
    if let Some(run) = &s.ran.closed {
        let args = [
            ("a", FluentValue::from(ago(c.language, run.at, c.now_ms))),
            ("b", FluentValue::from(c.app.size(run.moved_bytes))),
            ("c", FluentValue::from(c.app.size(run.freed_bytes))),
        ];
        said.push((
            c.app.ta(if run.ok { "backgroundV3.last.clean" } else { "backgroundV3.last.errors" }, &args),
            Tone::Muted,
        ));
    }
    notes(p, 12.0, 6.0, 12.0, said);
}

/// A number's field: what was written, or what is set.
fn limit(s: &SettingsPage, c: &Ctx, slot: Slot, key: &str, prefix: &str, unit: String) -> Control {
    let saved = match c.settings.rest.get(key) {
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    };
    let placeholder = match slot {
        Slot::Retention => c.t("settings.quarantineRetention.neverPlaceholder"),
        Slot::MaxSize => c.t("settings.quarantineMaxSize.noLimitPlaceholder"),
        _ => String::new(),
    };
    Control::Number {
        slot,
        name: c.t(&format!("{prefix}.ariaLabel")),
        value: s.typed.get(&slot).cloned().unwrap_or(saved),
        placeholder,
        unit,
        width: if slot == Slot::SkipRecent { 72.0 } else { 88.0 },
    }
}

fn deep_clean(s: &SettingsPage, c: &Ctx) -> Panel {
    let deletes = saved_mode(c.settings) == Mode::Delete;
    let mut p = Panel::default();
    p.put(0.0, Block::Heading(c.t("nav.deepClean")));
    let title = c.t("settings.deepCleanRemoval.title");
    p.put(
        12.0,
        Block::Row(Row { title: title.clone(), size: 13.5, tone: Tone::Plain, about: Vec::new(), control: None }),
    );
    let choices = [("quarantine", !deletes), ("delete", deletes)].map(|(how, on)| {
        let key = format!("settings.deepCleanRemoval.{how}");
        Choice {
            about: c.t(&format!("{key}.description")),
            mark: (how == "quarantine").then(|| c.t("guide.recommended")),
            ..Choice::new(c.t(&format!("{key}.label")), on, Msg::Set("deepCleanRemoval", json!(how)))
        }
    });
    p.put(12.0, Block::Radios { name: title, choices: choices.into() });
    if deletes {
        p.say(12.0, c.t("settings.deepCleanRemoval.deleteWarning"), Tone::Danger, 12.5);
    }
    p.put(16.0, Block::Rule);
    let hours = c.t("settings.skipRecent.hoursUnit");
    let hours = limit(s, c, Slot::SkipRecent, "skipRecentHours", "settings.skipRecent", hours);
    p.put(16.0, Block::Row(setting(c, "settings.skipRecent", hours)));
    p.row(opt_in(c, "settings.hideUnavailable", "hideUnavailableRules"));
    p.row(opt_in(c, "deepCleanV3.overwrite", "overwriteBeforeDelete"));
    if is_true(c.settings, "overwriteBeforeDelete") {
        let three = c.settings.rest.get("overwritePasses").and_then(Value::as_u64) == Some(3);
        let passes = [(1, !three), (3, three)].map(|(n, on)| Choice {
            mark: (n == 1).then(|| c.t("guide.recommended")),
            ..Choice::new(c.t(&format!("deepCleanV3.overwrite.pass{n}")), on, Msg::Set("overwritePasses", json!(n)))
        });
        p.row(Row {
            title: c.t("deepCleanV3.overwrite.passes"),
            size: 13.5,
            tone: Tone::Plain,
            about: Vec::new(),
            control: Some(Control::Radios(passes.into())),
        });
    }
    p.row(opt_in(c, "settings.uninstallTab.deleteLockedFiles", "deleteLockedFilesOnRestart"));
    p
}

fn locations(s: &SettingsPage, c: &Ctx) -> Panel {
    let mut p = Panel::default();
    p.put(0.0, Block::Heading(c.t("deepCleanV3.custom.ruleName")));
    p.text(12.0, c.t("deepCleanV3.custom.description"), Tone::Quiet, 12.5);
    let example = r"D:\Games\Cache   or   %LOCALAPPDATA%\MyApp\*.log";
    p.put(16.0, adds(s, c, Slot::Location, "deepCleanV3.custom.ariaLabel", example));
    if let Some(t) = s.troubles.get(&Slot::Location) {
        p.say(6.0, c.trouble(t), Tone::Danger, 12.0);
    }
    let all = list(c.settings, "customLocations");
    if all.is_empty() {
        p.text(12.0, c.t("deepCleanV3.custom.empty"), Tone::Muted, 12.5);
        return p;
    }
    let entries = all.into_iter().map(|path| Entry {
        badge: String::new(),
        about: String::new(),
        mono: true,
        remove: (c.with("deepCleanV3.custom.remove", &path), Msg::Drop("customLocations", path.clone())),
        words: path,
    });
    p.put(12.0, Block::Frame(entries.collect()));
    p
}

fn imported(s: &SettingsPage, c: &Ctx) -> Panel {
    let mut p = Panel::default();
    p.put(0.0, Block::Heading(c.t("deepCleanV3.imported.title")));
    p.text(12.0, c.t("deepCleanV3.imported.description"), Tone::Quiet, 12.5);
    let ask = ghost(c.t("deepCleanV3.imported.button"), (!s.importing).then_some(Msg::PickCleaner));
    p.put(16.0, Block::Buttons(vec![ask]));
    match &s.import {
        None => {}
        Some(Err(t)) => {
            p.say(12.0, c.trouble(t), Tone::Danger, 12.5);
        }
        Some(Ok(done)) => report(done, c, &mut p),
    }
    if s.cleaners.is_empty() {
        p.text(12.0, c.t("deepCleanV3.imported.empty"), Tone::Muted, 12.5);
        return p;
    }
    let entries = s.cleaners.iter().map(|e| Entry {
        badge: String::new(),
        words: e.label.clone(),
        mono: false,
        about: c.app.ta("deepCleanV3.imported.meta", &[("a", prune_core::i18n::count(e.rule_count))]),
        remove: (c.with("deepCleanV3.imported.remove", &e.label), Msg::RemoveCleaner(e.id.clone())),
    });
    p.put(12.0, Block::Frame(entries.collect()));
    p
}

fn report(done: &Import, c: &Ctx, p: &mut Panel) {
    let n = |n: u64| prune_core::i18n::count(usize::try_from(n).unwrap_or(usize::MAX));
    let (options, actions) = (done.report.options, done.report.actions);
    let label = FluentValue::from(done.label.clone());
    let words = if done.kept {
        let args = [
            ("a", label),
            ("b", n(options.imported)),
            ("c", n(options.skipped)),
            ("d", n(actions.imported)),
            ("e", n(actions.skipped)),
        ];
        c.app.ta("deepCleanV3.imported.reportDone", &args)
    } else {
        let args = [("a", label), ("b", n(options.skipped)), ("c", n(actions.skipped))];
        c.app.ta("deepCleanV3.imported.reportNothing", &args)
    };
    p.say(12.0, words, Tone::Plain, 12.5);
    for skip in &done.report.skipped {
        if !["command", "search", "filter", "os", "variable", "path"].contains(&skip.kind.as_str()) {
            continue;
        }
        let args = [("a", FluentValue::from(skip.detail.clone())), ("b", n(skip.count))];
        let words = c.app.ta(&format!("deepCleanV3.imported.skip.{}", skip.kind), &args);
        p.put(4.0, Block::Text { words, tone: Tone::Quiet, size: 11.5, mono: true, live: false });
    }
}

/// What a built-in pattern finds; one the person added has no words of its own.
fn described(pattern: &str) -> Option<&'static str> {
    Some(match pattern.to_lowercase().as_str() {
        "*.tmp" => "tmp",
        "*.temp" => "temp",
        "~*.*" => "tilde",
        "*.~*" => "tildeExt",
        "*.chk" => "chk",
        "*.old" => "old",
        "*.gid" => "gid",
        "*.dmp" => "dmp",
        "thumbs.db" => "thumbs",
        "*.bak" => "bak",
        "*.log" => "log",
        _ => return None,
    })
}

fn junk_patterns(s: &SettingsPage, c: &Ctx) -> Panel {
    let mut p = Panel::default();
    p.put(0.0, Block::Heading(c.t("junkFiles.settings.title")));
    p.text(12.0, c.t("junkFiles.settings.description"), Tone::Quiet, 12.5);
    p.put(16.0, adds(s, c, Slot::Pattern, "junkFiles.settings.ariaLabel", "*.tmp   ~*.*   thumbs.db"));
    hint(s, c, &mut p, Slot::Pattern, "junkFiles.settings.formatHint");
    let all = patterns(c.settings);
    if all.is_empty() {
        p.text(12.0, c.t("junkFiles.settings.empty"), Tone::Muted, 12.5);
    } else {
        let rows = all.into_iter().map(|one| Check {
            name: c.with("junkFiles.settings.lookFor", &one.pattern),
            about: described(&one.pattern).map(|k| c.t(&format!("junkFiles.describe.{k}"))).unwrap_or_default(),
            badge: if is_preselected(&one.pattern) { c.t("junkFiles.settings.preselected") } else { String::new() },
            end: String::new(),
            on: one.enabled,
            press: Msg::TogglePattern(one.pattern.clone()),
            remove: Some((c.with("junkFiles.settings.remove", &one.pattern), Msg::RemovePattern(one.pattern.clone()))),
            words: one.pattern,
        });
        p.put(12.0, Block::CheckFrame(rows.collect()));
    }
    let reset = c.t("junkFiles.settings.reset");
    if s.confirm_reset {
        p.say(12.0, c.t("junkFiles.settings.resetConfirm"), Tone::Plain, 12.5);
        let sure = Press { word: reset, look: Look::Danger, press: Some(Msg::ResetPatterns) };
        p.put(8.0, Block::Buttons(vec![ghost(c.t("deepClean.confirm.cancel"), Some(Msg::KeepPatterns)), sure]));
    } else {
        p.put(12.0, Block::Buttons(vec![ghost(reset, Some(Msg::AskReset))]));
    }
    p
}

/// What to write in a field, or why what was written will not do.
fn hint(s: &SettingsPage, c: &Ctx, p: &mut Panel, slot: Slot, key: &str) {
    match s.troubles.get(&slot) {
        Some(t) => p.say(6.0, c.trouble(t), Tone::Danger, 11.5),
        None => p.say(6.0, c.t(key), Tone::Muted, 11.5),
    };
}

fn quarantine(s: &SettingsPage, c: &Ctx) -> Panel {
    let deletes = saved_mode(c.settings) == Mode::Delete;
    let mut p = Panel::default();
    p.put(0.0, Block::Heading(c.t("nav.quarantine")));
    let on = is_true(c.settings, "autoQuarantine");
    let turn = (!deletes).then(|| Msg::Set("autoQuarantine", json!(!on)));
    let mut auto = setting(c, "settings.autoQuarantine", switch(on, turn));
    if deletes {
        auto.about.push((c.t("settings.deepCleanRemoval.autoQuarantineNote"), Tone::Muted));
    }
    p.row(auto);
    let days = c.t("settings.quarantineRetention.daysUnit");
    let key = "settings.quarantineRetention";
    p.row(setting(c, key, limit(s, c, Slot::Retention, "quarantineRetentionDays", key, days)));
    // The cap counts 1024 bytes to a kilobyte, whatever the sizes are shown in.
    let gigabytes = c.t(if c.settings.size_units == SizeUnits::Windows {
        "settings.quarantineMaxSize.gbUnit"
    } else {
        "sizeUnitsV1.gibUnit"
    });
    let key = "settings.quarantineMaxSize";
    p.row(setting(c, key, limit(s, c, Slot::MaxSize, "quarantineMaxSizeGb", key, gigabytes)));
    p
}

/// A panel with a title and a line about it.
fn titled(c: &Ctx, prefix: &str) -> Panel {
    let mut p = Panel::default();
    let about = vec![(c.t(&format!("{prefix}.description")), Tone::Quiet)];
    let title = c.t(&format!("{prefix}.title"));
    p.put(0.0, Block::Row(Row { title, size: 14.0, tone: Tone::Plain, about, control: None }));
    p
}

fn exclusions(s: &SettingsPage, c: &Ctx) -> Panel {
    use prune_core::clean::exclusions::{EXTENSIONS, FOLDERS, REGISTRY};
    let mut p = titled(c, "settings.exclusions");
    let example = r"D:\Games   or   *.iso   or   HKCU\Software\Vendor";
    p.put(16.0, adds(s, c, Slot::Exclusion, "settings.exclusions.ariaLabel", example));
    hint(s, c, &mut p, Slot::Exclusion, "settings.exclusions.formatHint");
    let mut entries = Vec::new();
    for (key, badge) in [(FOLDERS, "folderBadge"), (EXTENSIONS, "typeBadge"), (REGISTRY, "registryBadge")] {
        entries.extend(list(c.settings, key).into_iter().map(|value| Entry {
            badge: c.t(&format!("settings.exclusions.{badge}")),
            about: String::new(),
            mono: true,
            remove: (c.with("settings.exclusions.removeAriaLabel", &value), Msg::Drop(key, value.clone())),
            words: value,
        }));
    }
    if entries.is_empty() {
        p.text(16.0, c.t("settings.exclusions.none"), Tone::Muted, 12.5);
    } else {
        p.put(16.0, Block::Boxes(entries));
    }
    p
}

fn cookies(s: &SettingsPage, c: &Ctx) -> Panel {
    let mut p = titled(c, "settings.cookiesToPreserve");
    let key = |k: &str| format!("settings.cookiesToPreserve.{k}");
    let word = c.t(&key(if s.scanning { "scanning" } else { "scanButton" }));
    p.put(16.0, Block::Buttons(vec![ghost(word, (!s.scanning).then_some(Msg::ScanCookies))]));
    if let Some(why) = &s.cookie_error {
        p.say(12.0, c.with(&key("scanErrorPrefix"), why), Tone::Danger, 12.0);
    }
    let found = s.cookies.as_deref();
    let errors = found.map_or(0, |f| f.errors.len());
    if errors > 0 {
        p.say(12.0, c.counted(&key("fileErrorsNote"), errors), Tone::Warning, 11.5);
    }
    let kept = list(c.settings, "cookieKeepList");
    let check = |domain: &str, end: String, badge: String| Check {
        name: c.with(&key("checkboxAriaLabel"), domain),
        words: domain.to_owned(),
        about: String::new(),
        badge,
        end,
        on: kept.iter().any(|d| d == domain),
        press: Msg::KeepCookie(domain.to_owned()),
        remove: None,
    };
    let seen = found.map(|f| f.domains.as_slice()).unwrap_or_default();
    let mut rows: Vec<Check> = seen
        .iter()
        .map(|d| check(&d.domain, c.counted(&key("countSuffix"), d.count as usize), String::new()))
        .collect();
    let gone = kept.iter().filter(|d| !seen.iter().any(|s| s.domain == **d));
    rows.extend(gone.map(|d| check(d, String::new(), c.t(&key("staleBadge")))));
    if !rows.is_empty() {
        let filter = c.t(&key("filterPlaceholder"));
        p.put(12.0, field(Slot::Cookie, filter.clone(), &filter, s.typed(Slot::Cookie), None));
    }
    let needle = s.typed(Slot::Cookie).trim().to_lowercase();
    rows.retain(|r| r.words.to_lowercase().contains(&needle));
    if rows.is_empty() {
        if found.is_some() {
            p.say(12.0, c.t(&key("none")), Tone::Muted, 12.5);
        }
    } else {
        p.put(12.0, Block::CheckBoxes(rows));
    }
    p
}

fn sandbox(s: &SettingsPage, c: &Ctx) -> Panel {
    let mut p = titled(c, "settings.sandboxTest");
    let word = c.t(if s.testing { "settings.sandboxTest.running" } else { "settings.sandboxTest.run" });
    let run = Press { word, look: Look::Primary, press: (!s.testing).then_some(Msg::RunTest) };
    p.put(16.0, Block::Buttons(vec![run]));
    let Some(test) = &s.test else { return p };
    p.put(20.0, Block::Rule);
    let (key, tone) = if test.passed { ("allPassed", Tone::Good) } else { ("failed", Tone::Danger) };
    p.say(16.0, c.t(&format!("settings.sandboxTest.{key}")), tone, 13.0);
    for step in &test.steps {
        p.put(8.0, Block::Step { name: step.name.to_owned(), detail: step.detail.clone(), passed: step.passed });
    }
    if let Some(why) = &test.error {
        p.put(8.0, Block::Text { words: why.clone(), tone: Tone::Danger, size: 12.0, mono: true, live: true });
    }
    p
}

fn warnings(c: &Ctx) -> Panel {
    let key = "acknowledgedCleanWarnings";
    let count = c.settings.rest.get(key).and_then(Value::as_array).map_or(0, Vec::len);
    let words = if count == 0 {
        c.t("settings.warningConfirmations.allAsk")
    } else {
        c.counted("settings.warningConfirmations.someSet", count)
    };
    let reset = ghost(c.t("settings.warningConfirmations.reset"), (count > 0).then(|| Msg::Set(key, json!([]))));
    let mut p = Panel::default();
    p.row(Row {
        title: c.t("settings.warningConfirmations.title"),
        size: 13.5,
        tone: Tone::Plain,
        about: vec![(words, Tone::Quiet)],
        control: Some(Control::Buttons(vec![reset])),
    });
    p
}

/* --------------------------------------------------------------- about */

fn about(c: &Ctx) -> Panel {
    let mut p = Panel::default();
    p.put(0.0, Block::Name("Prune".into()));
    p.put(4.0, Block::Text { words: format!("v{VERSION}"), tone: Tone::Muted, size: 12.5, mono: true, live: false });
    p.text(16.0, c.t("settings.about.description"), Tone::Quiet, 13.0);
    let mut row = |[title, about, button]: [&str; 3], press: Msg| {
        p.put(20.0, Block::Rule);
        let control = Some(Control::Buttons(vec![ghost(c.t(button), Some(press))]));
        let about = vec![(c.t(about), Tone::Muted)];
        p.put(16.0, Block::Row(Row { title: c.t(title), size: 13.0, tone: Tone::Plain, about, control }));
    };
    if entry_for(VERSION).is_some() {
        let keys = ["whatsNewV3.ui.about.title", "whatsNewV3.ui.about.description", "whatsNewV3.ui.about.button"];
        row(keys, Msg::WhatsNew);
    }
    let keys = ["settings.about.reportTitle", "settings.about.reportDescription", "settings.about.reportButton"];
    row(keys, Msg::ReportBug);
    p
}
