//! What stands above the Deep Clean list (3.x `DeepClean.jsx`): a scan or a
//! clean that failed, what a clean came to, and the rules only an administrator
//! can look into.
use iced::widget::{column, container};
use iced::{Background, Border, Color, Element, Length};
use prune_core::i18n::{FluentValue, count};

use super::ends::ends;
use super::state::{CleanResult, DeepClean, Msg};
use super::tree::Ctx;
use super::words;
use crate::applications::widgets::ghost;
use crate::uninstall::view::label;

/// What a clean came to, as the banner says it.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub words: String,
    /// Windows wanted an administrator before it would delete the locked files at
    /// the next restart: said, or it would look like an ordinary skip.
    pub schedule_refused: Option<String>,
    /// The space is back only once Quarantine is emptied, so the way there is offered.
    pub to_quarantine: bool,
}

pub fn outcome(result: &CleanResult, c: &Ctx) -> Outcome {
    let sentences = words::result_sentences(c.catalog, result, c.units);
    // A lone "Freed 5 KB" has no full stop; two sentences need theirs.
    let mut words = match sentences.as_slice() {
        [one] if !result.stopped => one.clone(),
        _ => words::result_text(c.catalog, result, c.units),
    };
    if result.stopped {
        words = format!("{} {words}", c.t("deepClean.cleanupStopped"));
    }
    let locked = words::locked_files(result).len();
    if locked > 0 {
        words += &c.catalog.t("deepClean.resultLockedSuffix", &[("count", count(locked))]);
    }
    let refused = result.results.iter().flat_map(|r| &r.skipped).any(|s| s.reason.contains("needs administrator"));
    Outcome {
        words,
        schedule_refused: refused.then(|| c.t("deepCleanV3.locked.needsAdmin")),
        to_quarantine: result.moved_bytes > 0 && !result.moved_to_recycle_bin(),
    }
}

/// The result as far as its figures have counted. An amount that is not zero
/// never shows as none: "Freed" and "Moved" are chosen by which is above zero.
pub fn partway(result: &CleanResult, part: f32) -> CleanResult {
    let scaled = |bytes: u64| match bytes {
        0 => 0,
        _ => ((bytes as f64 * f64::from(part.clamp(0.0, 1.0))) as u64).clamp(1, bytes),
    };
    let mut shown = result.clone();
    shown.freed_bytes = scaled(result.freed_bytes);
    shown.moved_bytes = scaled(result.moved_bytes);
    shown
}

/// The rules Windows refused, and whether asking for an administrator can help:
/// once Prune is one, it is Windows itself that says no.
#[derive(Debug, Clone, PartialEq)]
pub struct Refused {
    pub words: String,
    pub can_ask: bool,
}

/// Only what a finished scan proved, so not while one runs.
pub fn refused(s: &DeepClean, c: &Ctx) -> Option<Refused> {
    let n = s.unreadable().len();
    if n == 0 || s.scanning || s.cleaning {
        return None;
    }
    let words = if c.elevated {
        c.catalog.t("deepCleanV3.protected.banner", &[("a", count(n))])
    } else {
        c.catalog.t("deepClean.needsAdminBanner", &[("count", count(n))])
    };
    Some(Refused { words, can_ask: !c.elevated })
}

/// What went wrong, each in a sentence of its own.
pub fn failures(s: &DeepClean, c: &Ctx) -> Vec<String> {
    let said = |key: &str, why: &Option<String>| {
        why.as_ref().map(|e| c.catalog.t(key, &[("error", FluentValue::from(e.as_str()))]))
    };
    [
        said("deepClean.scanErrorPrefix", &s.load_error),
        said("deepClean.scanErrorPrefix", &s.scan_error),
        said("deepClean.cleanErrorPrefix", &s.clean_error),
        said("deepClean.cleanErrorPrefix", &s.elevated_error),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn boxed<'a>(content: Element<'a, Msg>, fill: Color, edge: Color) -> Element<'a, Msg> {
    container(content)
        .padding([13.0, 15.0])
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(fill)),
            border: Border { color: edge, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        })
        .into()
}

/// `None` when there is nothing to say.
pub fn view<'a>(s: &'a DeepClean, c: Ctx<'a>) -> Option<Element<'a, Msg>> {
    let p = c.palette;
    let faint = |colour: Color, a: f32| Color { a, ..colour };
    let mut out: Vec<Element<'a, Msg>> = Vec::new();
    for words in failures(s, &c) {
        out.push(boxed(label(words, 12.5, p.danger).into(), p.danger_soft, faint(p.danger, 0.25)));
    }
    if let Some(result) = &s.result {
        // Only what is drawn counts up: a screen reader is told the total.
        let said = match s.counted {
            Some(part) => outcome(&partway(result, part), &c),
            None => outcome(result, &c),
        };
        let ink = if result.stopped { p.warning } else { p.success };
        let mut words = column![label(said.words, 12.5, ink)].spacing(4);
        if let Some(refused) = said.schedule_refused {
            words = words.push(label(refused, 12.5, p.warning));
        }
        let content = if said.to_quarantine {
            ends(words, ghost(c.t("deepClean.openQuarantine"), 12.5, true, Some(Msg::OpenQuarantine), p), 16.0, 8.0)
        } else {
            words.into()
        };
        out.push(boxed(content, faint(ink, 0.10), faint(ink, 0.25)));
    }
    if let Some(refused) = refused(s, &c) {
        let words = label(refused.words, 12.5, p.text_secondary);
        let content = if refused.can_ask {
            let key = if s.elevating { "deepClean.confirm.cleaning" } else { "deepClean.cleanAsAdmin" };
            ends(words, ghost(c.t(key), 12.5, true, (!s.busy()).then_some(Msg::CleanElevated), p), 16.0, 8.0)
        } else {
            words.into()
        };
        out.push(boxed(content, p.bg_panel, p.border_subtle));
    }
    (!out.is_empty()).then(|| column(out).spacing(12).into())
}
