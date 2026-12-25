//! The Deep Clean screen put together (3.x `DeepClean.jsx`): the title and its
//! two tools, the banners, the tree beside the log, and the bar under them.
use iced::widget::{column, container, responsive, row, space, text};
use iced::{Element, Length, Padding, font};
use prune_core::i18n::count;
use prune_core::interface;

use super::ends::{ends, under};
use super::state::{DeepClean, Env, Mode, Msg, saved_mode};
use super::tree::{self, Ctx};
use super::{banners, footer, log, parts, simple};
use crate::applications::view::{PAGE_PAD_X, PAGE_PAD_Y};
use crate::applications::widgets::ghost;
use crate::rail::COLLAPSED_WIDTH;
use crate::reading::reading;
use crate::screen::geist;
use crate::uninstall::view::label;

/// 3.x's `lg`, of the whole window: from here the log stands beside the tree.
const WIDE: f32 = 1024.0;
const GAP: f32 = 20.0;
const LOG_WIDTH: f32 = 360.0;
/// The tree beside the log of a running clean: a receipt.
const RECEIPT_WIDTH: f32 = 260.0;
const LOG_HEIGHT: f32 = 176.0;
/// The tree is never squeezed under this: the page scrolls instead.
const TREE_MIN: f32 = 240.0;

/// How wide the tree is where `width` is shared with the log. `narrow` runs
/// from 0 (choosing) to 1 (cleaning).
pub fn tree_width(width: f32, narrow: f32) -> f32 {
    let wide = (width - LOG_WIDTH - GAP).max(RECEIPT_WIDTH);
    wide + (RECEIPT_WIDTH - wide) * narrow
}

pub fn view<'a>(s: &'a DeepClean, c: Ctx<'a>, now_ms: u64, narrow: f32) -> Element<'a, Msg> {
    if simple::shows(s, c.settings) {
        return simple::view(s, c, now_ms);
    }
    let body = responsive(move |size| {
        let (pad, bottom) = (PAGE_PAD_X, 24.0);
        let width = size.width - 2.0 * pad;
        let beside = size.width + COLLAPSED_WIDTH >= WIDE;
        let least = if beside { TREE_MIN } else { TREE_MIN + GAP + LOG_HEIGHT };
        let split: Element<'a, Msg> = if beside {
            row![container(listing(s, c)).width(tree_width(width, narrow)), log::view(s, c)].spacing(GAP).into()
        } else {
            column![listing(s, c), container(log::view(s, c)).height(LOG_HEIGHT)].spacing(GAP).into()
        };
        let page = under(top(s, &c), split, size.height - PAGE_PAD_Y - bottom, least);
        let page =
            container(page).padding(Padding { top: PAGE_PAD_Y, right: pad, bottom, left: pad }).width(Length::Fill);
        parts::scroll(page, c.palette).height(Length::Fill).into()
    });
    column![container(body).height(Length::Fill), footer::view(s, c, now_ms)].into()
}

/// Everything above the tree.
fn top<'a>(s: &'a DeepClean, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let title = text(simple::title(c))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    // Tools, not rules: they act on what the person picks, so they stand by the
    // title and not in a list that "Select everything" could reach.
    let tool = |key: &str, msg: Msg| ghost(c.t(key), 12.5, true, (!s.cleaning).then_some(msg), p);
    let mut tools =
        row![tool("junkFiles.open", Msg::OpenJunk), tool("deepCleanV3.shred.open", Msg::OpenShred)].spacing(8);
    tools = tools.push(tool("freeUp.recentlyRemoved", Msg::OpenQuarantine));
    if s.everything && interface::mode(c.settings) == interface::Mode::Simple {
        tools = tools.push(tool("freeUp.recommendedOnly", Msg::ReviewEverything(false)));
    }
    let about = reading(label(subtitle(c), 13.0, p.text_secondary), 780.0);
    let mut out = column![ends(title, tools, 16.0, 8.0), space().height(8), about, space().height(24)];
    if let Some(banners) = banners::view(s, *c) {
        out = out.push(banners).push(space().height(20));
    }
    out.into()
}

pub fn subtitle(c: &Ctx) -> String {
    c.t(if saved_mode(c.settings) == Mode::Delete { "deepClean.subtitleDelete" } else { "deepClean.subtitle" })
}

/// How many rules are not shown because their program is not here. Without it,
/// "Prune has no cleaner for this" and "Prune is hiding it" look the same.
pub fn hidden_note(s: &DeepClean, c: &Ctx) -> Option<String> {
    let hidden = s.hidden(&Env { settings: c.settings, catalog: *c.catalog, now_ms: 0 });
    (hidden > 0).then(|| c.catalog.t("deepClean.hiddenNote", &[("count", count(hidden))]))
}

fn listing<'a>(s: &'a DeepClean, c: Ctx<'a>) -> Element<'a, Msg> {
    let mut out = column![].spacing(10);
    if let Some(note) = hidden_note(s, &c) {
        out = out.push(label(note, 12.0, c.palette.text_muted));
    }
    // The rules come out of Prune's own files in a few milliseconds; until then
    // their place is left empty rather than flashed at.
    if s.groups.is_some() {
        out = out.push(tree::view(s, c));
    }
    out.width(Length::Fill).height(Length::Fill).into()
}
