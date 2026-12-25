//! Free up space, as Simple mode shows the Deep Clean screen: what can be
//! cleaned without losing anything, one button, and a line for each rule that
//! says why. The tree is one press away, and Clean asks the same question.
use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Background, Border, Element, Length, Padding, font};
use prune_core::i18n::{FluentValue, count};
use prune_core::interface::{self, Mode};
use prune_core::settings::Settings;

use super::biggest::Biggest;
use super::ends::ends;
use super::footer::{self, mode_words};
use super::parts::stop;
use super::state::{DeepClean, Msg, Row, saved_mode};
use super::tree::Ctx;
use super::words::{category_name, rule_description, rule_name};
use super::{banners, parts};
use crate::applications::view::{PAGE_PAD_X, PAGE_PAD_Y};
use crate::applications::widgets::{checkbox, ghost, label, mono_plain};
use crate::reading::reading;
use crate::screen::{Screen, geist};
use crate::uninstall::view::{label as sentence, primary};

/// A sentence is no wider than is comfortable to read. The card and the list
/// take the whole window, maximized or not.
const TEXT_WIDTH: f32 = 780.0;

/// Whether the screen is the short list rather than the tree.
pub fn shows(s: &DeepClean, settings: &Settings) -> bool {
    interface::mode(settings) == Mode::Simple && !s.everything
}

/// What the screen is called, which Simple says in its own words.
pub fn title(c: &Ctx) -> String {
    let mode = interface::mode(c.settings);
    let key = if mode == Mode::Simple { Screen::DeepClean.nav_key_in(mode) } else { "deepClean.title" };
    c.t(key)
}

/// The one thing there is to know right now.
pub fn headline(s: &DeepClean, c: &Ctx) -> String {
    if s.cleaning {
        let args = [("a", count(s.clean.done)), ("b", count(s.clean.total))];
        return c.catalog.t("dashboardQolV3.clean.progress", &args);
    }
    if s.scanning {
        return c.t("deepClean.before.scanning");
    }
    if !s.has_scanned {
        return c.t("dashboardQolV3.clean.measureFirst");
    }
    if s.safe_rows().next().is_none() {
        return c.t("dashboardQolV3.clean.nothing");
    }
    let size = FluentValue::from(c.size(s.recommended_plan().bytes));
    c.catalog.t("dashboardQolV3.clean.found", &[("a", size)])
}

/// A button under the headline; `None` is one that cannot be pressed now.
pub struct Action {
    pub word: String,
    pub says: Option<Msg>,
    /// The screen's one main action.
    pub main: bool,
}

pub fn actions(s: &DeepClean, c: &Ctx) -> Vec<Action> {
    let action = |key: &str, says: Option<Msg>, main: bool| Action { word: c.t(key), says, main };
    // While Clean asks or runs, the bar at the foot has the buttons.
    if s.confirming {
        return Vec::new();
    }
    if s.scanning {
        return vec![action("deepClean.stop", Some(Msg::StopScan), false)];
    }
    let ready = s.groups.is_some() && !s.busy();
    if !s.has_scanned {
        return vec![action("junkFiles.scan", ready.then_some(Msg::Preview), true)];
    }
    let again = action("deepClean.rescan", ready.then_some(Msg::Preview), false);
    if s.safe_rows().next().is_none() {
        return vec![again];
    }
    let go = (ready && !s.recommended_plan().ids.is_empty()).then_some(Msg::AskRecommended);
    vec![action("dashboardQolV3.clean.title", go, true), again]
}

/// One rule of the list.
pub struct Line<'a> {
    pub row: &'a Row,
    pub name: String,
    pub reason: String,
    pub size: String,
    pub ticked: bool,
    pub toggle: Option<Msg>,
}

/// While a clean runs, only what it is cleaning.
pub fn lines<'a>(s: &'a DeepClean, c: &Ctx) -> Vec<Line<'a>> {
    let taken = |row: &&Row| match &s.receipt {
        Some(receipt) if s.cleaning => receipt.contains(&row.rule.id),
        _ => true,
    };
    s.safe_rows()
        .filter(taken)
        .map(|row| Line {
            row,
            // Three rules are called "Cache", so the program goes in front.
            name: format!(
                "{} \u{b7} {}",
                category_name(c.catalog, &row.rule.category),
                rule_name(c.catalog, &row.rule)
            ),
            reason: rule_description(c.catalog, &row.rule),
            size: c.size(row.size().unwrap_or(0)),
            ticked: !s.left_out.contains(&row.rule.id),
            toggle: (!s.cleaning).then(|| Msg::LeaveOut(row.rule.id.clone())),
        })
        .collect()
}

pub fn view<'a>(s: &'a DeepClean, c: Ctx<'a>, now_ms: u64) -> Element<'a, Msg> {
    let p = c.palette;
    let heading = text(title(&c))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let about = reading(sentence(c.t("dashboardQolV3.clean.intro"), 13.0, p.text_secondary), TEXT_WIDTH);
    // Beside the title, where the tree keeps its tools: under forty lines of
    // list nobody would find them.
    let link = |key: &str, msg: Msg| ghost(c.t(key), 12.5, true, (!s.cleaning).then_some(msg), p);
    let links = row![
        link("freeUp.reviewEverything", Msg::ReviewEverything(true)),
        link("freeUp.recentlyRemoved", Msg::OpenQuarantine),
    ]
    .spacing(8);
    let top = ends(heading, links, 16.0, 8.0);
    let mut page = column![top, space().height(8), about, space().height(24)];
    if let Some(banners) = banners::view(s, c) {
        page = page.push(banners).push(space().height(20));
    }
    page = page.push(summary(s, &c)).push(space().height(12));
    // Above the list: under forty lines nobody would find it.
    page = page.push(biggest(s, &c)).push(space().height(12));
    let mut list = column![].spacing(2);
    for line in lines(s, &c) {
        list = list.push(entry(line, &c));
    }
    page = page.push(list);
    let page = container(page)
        .padding(Padding { top: PAGE_PAD_Y, right: PAGE_PAD_X, bottom: 24.0, left: PAGE_PAD_X })
        .width(Length::Fill);
    let body = container(parts::scroll(page, p).height(Length::Fill)).height(Length::Fill);
    if s.confirming { column![body, footer::view(s, c, now_ms)].into() } else { body.into() }
}

/// What is said over the biggest folders while the drive is read, or after it
/// could not be.
pub fn biggest_words(s: &DeepClean, c: &Ctx) -> Option<String> {
    match &s.biggest {
        Biggest::Unasked | Biggest::Found(_) => None,
        Biggest::Looking { percent, .. } => {
            let so_far = percent.map(|p| format!(" {p}%")).unwrap_or_default();
            Some(format!("{}{so_far}", c.t("diskMap.scanningDrive")))
        }
        Biggest::Failed(why) => {
            Some(c.catalog.t("deepClean.scanErrorPrefix", &[("error", FluentValue::from(why.as_str()))]))
        }
    }
}

/// Its buttons: ask, stop, or ask again and put the list away.
pub fn biggest_actions(s: &DeepClean, c: &Ctx) -> Vec<(String, Msg)> {
    let action = |key: &str, says: Msg| (c.t(key), says);
    match &s.biggest {
        Biggest::Unasked => vec![action("freeUp.biggestFolders", Msg::FindBiggest)],
        Biggest::Looking { .. } => vec![action("deepClean.stop", Msg::StopBiggest)],
        Biggest::Found(_) | Biggest::Failed(_) => {
            vec![action("deepClean.rescan", Msg::FindBiggest), action("dashboardQolV3.clean.done", Msg::StopBiggest)]
        }
    }
}

fn biggest<'a>(s: &'a DeepClean, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let mut out = column![].spacing(8);
    if let Biggest::Found(found) = &s.biggest {
        out = out.push(sentence(c.t("freeUp.biggestFolders"), 15.0, p.text_primary));
        for folder in found {
            let path = sentence(folder.path.clone(), 13.0, p.text_primary).width(Length::Fill);
            let size = mono_plain(c.size(folder.size), 12.0).color(p.text_secondary);
            let open = Msg::OpenFolder(folder.path.clone());
            let open = ghost(c.t("applications.openFolder"), 12.0, true, Some(open), p);
            out = out.push(row![path, size, open].spacing(12).align_y(Alignment::Center));
        }
    }
    if let Some(words) = biggest_words(s, c) {
        out = out.push(label(words, 12.5, p.text_secondary));
    }
    let mut buttons = row![].spacing(8);
    for (word, says) in biggest_actions(s, c) {
        buttons = buttons.push(ghost(word, 12.5, true, Some(says), p));
    }
    out.push(buttons).into()
}

/// The total and what to do about it.
fn summary<'a>(s: &'a DeepClean, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let mut out = column![sentence(headline(s, c), 18.0, p.text_primary)].spacing(12);
    let mut buttons = row![].spacing(10).align_y(Alignment::Center);
    for a in actions(s, c) {
        buttons = buttons.push(match a.says {
            says @ Some(Msg::StopScan) => stop(a.word, says, p),
            says if a.main && says.is_some() => primary(a.word, says, p),
            says => ghost(a.word, 12.5, true, says, p),
        });
    }
    // None while Clean asks: the bar at the foot has them then.
    if !actions(s, c).is_empty() {
        out = out.push(buttons);
    }
    out = out.push(label(mode_words(saved_mode(c.settings), c), 12.0, p.text_muted));
    container(out)
        .padding(20)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.bg_panel)),
            border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        })
        .into()
}

fn entry<'a>(line: Line<'_>, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let enabled = line.toggle.is_some();
    let toggle = line.toggle.unwrap_or_else(|| Msg::LeaveOut(line.row.rule.id.clone()));
    let words = column![
        sentence(line.name, 13.0, p.text_primary),
        reading(sentence(line.reason, 11.5, p.text_muted), TEXT_WIDTH),
    ]
    .spacing(2)
    .width(Length::Fill);
    let size = mono_plain(line.size, 12.0).color(p.text_secondary);
    row![checkbox(line.ticked, enabled, toggle, p), words, size]
        .spacing(12)
        .padding([6.0, 4.0])
        .align_y(Alignment::Center)
        .into()
}
