//! The bar under the Deep Clean list (3.x `DeepClean.jsx`'s footer): what is
//! ticked and what it adds up to, then Preview and Clean, or the question Clean
//! asks before anything moves.
use iced::widget::{column, container, row, space};
use iced::{Alignment, Background, Color, Element, Length, Padding};
use prune_core::i18n::{FluentValue, count};
use prune_core::relative_time;

use super::ends::ends;
use super::log;
use super::parts::stop;
use super::simple;
use super::state::{DeepClean, Mode, Msg, saved_mode};
use super::tree::Ctx;
use super::words::cleaning;
use crate::applications::widgets::{ghost, label, mono_plain, plain, recommended_mark};
use crate::soft::{Face, Look, SoftButton};
use crate::theme::Palette;
use crate::uninstall::view::{danger, label as sentence, primary};

/// "Total space to free: 1.2 GB · 3 not measured", in its three parts. A total
/// nobody has measured says so: "0 B" would be a claim.
pub fn total(s: &DeepClean, c: &Ctx) -> (String, String, Option<String>) {
    let total = s.total();
    let lead = c.t("deepClean.footer.totalLabel");
    if total.measured == 0 {
        return (lead, c.t("deepClean.footer.notMeasuredYet"), None);
    }
    let missing = (total.unmeasured > 0)
        .then(|| c.catalog.t("deepClean.footer.unmeasuredSuffix", &[("count", count(total.unmeasured))]));
    (lead, c.size(total.bytes), missing)
}

/// What Clean does with the files, in plain words beside the button.
pub fn mode_words(mode: Mode, c: &Ctx) -> String {
    c.t(match mode {
        Mode::Quarantine => "deepClean.footer.modeQuarantine",
        Mode::Recycle => "deepClean.footer.modeRecycle",
        Mode::Delete => "deepClean.footer.modeDelete",
    })
}

/// The question, and what is said under it.
#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    pub prompt: String,
    pub notes: Vec<String>,
    /// The button that answers it.
    pub yes: String,
    pub mode: Mode,
}

pub fn question(s: &DeepClean, c: &Ctx) -> Question {
    let mode = s.mode(c.settings);
    let total = s.total();
    let (prompt, yes) = match mode {
        Mode::Quarantine => ("deepClean.confirm.prompt", "deepClean.confirm.confirmButton"),
        Mode::Recycle => ("deepClean.confirm.promptRecycle", "deepClean.confirm.recycleButton"),
        Mode::Delete => ("deepClean.confirm.promptDelete", "deepClean.confirm.deleteButton"),
    };
    let known = if total.measured > 0 { "true" } else { "false" };
    // How much, not just how many: "47 items" is a cache or most of a game.
    let args = [
        ("count", count(total.measured + total.unmeasured)),
        ("sizeKnown", FluentValue::from(known)),
        ("formatted", FluentValue::from(c.size(total.bytes))),
    ];
    let mut prompt = c.catalog.t(prompt, &args);
    if s.wipe_selected() {
        prompt = format!("{prompt} {}", c.t("deepClean.confirm.wipeNote"));
    }
    let mut notes = Vec::new();
    if s.selected_from_cache() {
        notes.push(c.t("deepCleanV3.cache.confirmNote"));
    }
    // Only where it cannot be undone: the names tell a cache from a game.
    if mode == Mode::Delete {
        let named = |f: &&prune_core::clean::top_files::TopFile| {
            let name = f.path.rsplit(['\\', '/']).next().unwrap_or(&f.path);
            format!("{name} ({})", c.size(f.size_bytes))
        };
        let names = s.biggest(3).iter().map(named).collect::<Vec<_>>().join(", ");
        if !names.is_empty() {
            notes.push(c.catalog.t("deepCleanV3.files.biggest", &[("a", FluentValue::from(names))]));
        }
    }
    Question { prompt, notes, yes: c.t(yes), mode }
}

/// When the sizes on screen were measured, beside the button that measures again.
pub fn measured_when(s: &DeepClean, c: &Ctx, now_ms: u64) -> Option<String> {
    let at = s.scanned_at.filter(|_| s.has_scanned && !s.scanning)?;
    let when = FluentValue::from(relative_time::ago(c.catalog.code(), at, now_ms));
    Some(c.catalog.t("deepCleanV3.cache.lastMeasured", &[("a", when)]))
}

/// Why Clean is off, before anything was measured.
pub fn preview_first(s: &DeepClean, c: &Ctx) -> Option<String> {
    (!s.has_scanned && !s.scanning && s.groups.is_some()).then(|| c.t("deepClean.footer.previewFirst"))
}

pub fn view<'a>(s: &'a DeepClean, c: Ctx<'a>, now_ms: u64) -> Element<'a, Msg> {
    let p = c.palette;
    let actions = if s.confirming { asking(s, &c) } else { resting(s, &c, now_ms) };
    let bar = container(ends(picked(s, &c), actions, 16.0, 8.0)).width(Length::Fill).padding([16.0, 48.0]);
    let line = container(space()).width(Length::Fill).height(1).style(move |_| container::Style {
        background: Some(Background::Color(p.glass_border)),
        ..container::Style::default()
    });
    let mut all = column![line];
    // Where Clean was pressed, how far it is.
    if s.cleaning {
        all = all.push(container(how_far(s, &c)).padding(Padding { top: 14.0, right: 48.0, bottom: 0.0, left: 48.0 }));
    }
    container(all.push(bar))
        .style(move |_| container::Style {
            background: Some(Background::Color(p.glass_bg)),
            ..container::Style::default()
        })
        .into()
}

fn how_far<'a>(s: &'a DeepClean, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let (far, on) = cleaning(s, c.catalog);
    let mut said = row![sentence(far, 13.0, p.text_primary)].spacing(12).align_y(Alignment::Center);
    if let Some(on) = on {
        said = said.push(label(on, 12.0, p.text_muted));
    }
    let mut out = column![said, log::bar(s.cleaned_permille(), 1000, 6.0, *p)].spacing(8);
    // What a long step is doing: a search of the profile, or a wipe.
    if let Some(words) = log::progress(s, c) {
        out = out.push(mono_plain(words, 11.5).color(p.text_muted));
    }
    out.into()
}

/// The left end: the total, and one click for everything or nothing.
fn picked<'a>(s: &'a DeepClean, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let (lead, amount, missing) = total(s, c);
    let amount = mono_plain(amount, 13.0).color(p.text_primary);
    let mut sum = row![label(lead, 13.0, p.text_secondary), amount].spacing(5).align_y(Alignment::Center);
    if let Some(missing) = missing {
        sum = sum.push(label(missing.trim_start().to_owned(), 13.0, p.text_muted));
    }
    // The short list has its own ticks, so only the sum belongs to it.
    if s.groups.is_none() || simple::shows(s, c.settings) {
        return sum.into();
    }
    let idle = !s.cleaning;
    let dot = |colour: Color| label("\u{b7}", 11.5, colour);
    let some = idle && !s.selected.is_empty();
    let picks = row![
        dot(p.text_muted),
        link(c.t("guide.recommended"), idle.then_some(Msg::SelectRecommended), p),
        dot(p.border_subtle),
        link(c.t("deepClean.footer.selectEverything"), idle.then_some(Msg::SelectEverything), p),
        dot(p.border_subtle),
        link(c.t("deepClean.footer.clear"), some.then_some(Msg::ClearSelection), p),
        mono_plain(c.catalog.t("deepClean.footer.selectedCount", &[("count", count(s.selected.len()))]), 11.5)
            .color(p.text_muted),
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    row![sum, picks].spacing(12).align_y(Alignment::Center).wrap().vertical_spacing(4).into()
}

/// A word that is a button: 24 px tall to press.
fn link<'a>(word: String, on_press: Option<Msg>, p: &'static Palette) -> Element<'a, Msg> {
    let face = |ink: Color| Face { fill: Color::TRANSPARENT, border: Color::TRANSPARENT, ink };
    let rest =
        if on_press.is_some() { p.text_secondary } else { Color { a: p.text_secondary.a * 0.4, ..p.text_secondary } };
    let look = Look {
        rest: face(rest),
        hover: face(p.accent_primary),
        press: face(p.accent_primary),
        selected: None,
        border_width: 0.0,
        radius: 4.0,
    };
    let word = container(plain(word, 11.5)).center_y(24);
    SoftButton::new(word, look).padding([0.0, 4.0]).on_press_maybe(on_press).into()
}

/// The right end while nothing is asked.
fn resting<'a>(s: &'a DeepClean, c: &Ctx<'a>, now_ms: u64) -> Element<'a, Msg> {
    let p = c.palette;
    let mut out = row![].spacing(10).align_y(Alignment::Center);
    // Stop takes Preview's place: while a scan runs it is all that button can do.
    out = out.push(if s.scanning {
        stop(c.t("deepClean.stop"), Some(Msg::StopScan), p)
    } else {
        let ready = (s.groups.is_some() && !s.busy()).then_some(Msg::Preview);
        // Until something has been measured, Preview is the one thing worth doing.
        if s.has_scanned {
            ghost(c.t("deepClean.rescan"), 12.5, true, ready, p)
        } else {
            primary(c.t("deepClean.before.preview"), ready, p)
        }
    });
    if let Some(words) = measured_when(s, c, now_ms) {
        out = out.push(label(words, 11.5, p.text_muted));
    }
    if s.groups.is_some() {
        let mode = saved_mode(c.settings);
        let ink = if mode == Mode::Delete { p.warning } else { p.text_muted };
        out = out.push(label(mode_words(mode, c), 12.0, ink));
    }
    if let Some(words) = preview_first(s, c) {
        out = out.push(label(words, 11.5, p.text_muted));
    }
    let clean = c.t("deepClean.clean");
    out = out.push(if s.can_clean() { primary(clean, Some(Msg::Ask), p) } else { ghost(clean, 12.5, true, None, p) });
    out.wrap().vertical_spacing(8).into()
}

/// The right end while Clean asks, and while it runs.
fn asking<'a>(s: &'a DeepClean, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let q = question(s, c);
    let mut words = column![].spacing(2);
    // Once it runs there is nothing left to ask: the bar above says how far it is.
    if !s.cleaning {
        words = words.push(sentence(q.prompt, 12.5, p.text_primary));
    }
    for note in q.notes {
        words = words.push(sentence(note, 11.5, p.text_secondary));
    }
    let mut out = row![].spacing(10).align_y(Alignment::Center);
    if !s.cleaning {
        out = out.push(choice(s, c));
    }
    out = out.push(container(words).padding(Padding { right: 4.0, ..Padding::ZERO }));
    if s.cleaning {
        // What is already cleaned stays cleaned, so there is nothing to cancel.
        out = out.push(if s.stopping {
            stop(c.t("batchUninstallModal.stopping"), None, p)
        } else {
            stop(c.t("deepClean.stop"), Some(Msg::StopClean), p)
        });
    } else {
        out = out.push(ghost(c.t("deepClean.confirm.cancel"), 12.5, true, Some(Msg::CancelAsk), p));
    }
    let (word, go) = if s.cleaning { (c.t("deepClean.confirm.cleaning"), None) } else { (q.yes, Some(Msg::Clean)) };
    // The accent is for what can be undone.
    out = out.push(match q.mode {
        Mode::Delete => danger(word, 12.5, [9.0, 21.0], go, p),
        Mode::Quarantine | Mode::Recycle => primary(word, go, p),
    });
    out.wrap().vertical_spacing(8).into()
}

/// "For this clean": keep the files or delete them now, whatever Settings says.
fn choice<'a>(s: &'a DeepClean, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let delete = s.mode(c.settings) == Mode::Delete;
    let pill = |words: Element<'a, Msg>, on: bool, chosen: Face, says: Msg| -> Element<'a, Msg> {
        let face = |border: Color, ink: Color| Face { fill: Color::TRANSPARENT, border, ink };
        let look = Look {
            rest: face(p.border_subtle, p.text_muted),
            hover: face(p.border_hover, p.text_secondary),
            press: face(p.border_hover, p.text_secondary),
            selected: Some(chosen),
            border_width: 1.0,
            radius: 6.0,
        };
        let words = container(words).center_y(19);
        SoftButton::new(words, look).padding([5.0, 11.0]).selected(on).on_press(says).into()
    };
    let keep = if saved_mode(c.settings) == Mode::Recycle { "recycle" } else { "quarantine" };
    let safe = Face { fill: p.accent_primary_soft, border: p.accent_primary, ink: p.accent_primary };
    let gone = Face { fill: p.danger_soft, border: p.danger, ink: p.danger_ink };
    let kept = row![
        mono_plain(c.t(&format!("deepCleanRunRemovalV1.{keep}")), 11.0),
        recommended_mark(c.t("guide.recommended"), p),
    ];
    let kept = kept.spacing(6).align_y(Alignment::Center);
    let now = mono_plain(c.t("deepCleanRunRemovalV1.deleteNow"), 11.0);
    row![pill(kept.into(), !delete, safe, Msg::DeleteNow(false)), pill(now.into(), delete, gone, Msg::DeleteNow(true)),]
        .spacing(6)
        .into()
}
