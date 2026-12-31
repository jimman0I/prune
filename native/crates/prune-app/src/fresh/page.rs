//! The screen: two lists of tick boxes, then what was ticked, then the go.
use crate::density;
use iced::widget::{Column, column, container, row, space, text, text_input};
use iced::{Alignment, Background, Border, Element, Length, Padding, font};
use prune_core::fresh_setup::{Group, TWEAKS, Tweak, recommended_app};

use super::{Fresh, Msg, Step, words};
use crate::admin_restart;
use crate::applications::view::page_padding;
use crate::applications::widgets::{BadgeKind, badge, checkbox, ghost, recommended_button, recommended_mark};
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts;
use crate::disk_map::Ctx;
use crate::reading::reading;
use crate::screen::geist;
use crate::theme::Palette;
use crate::uninstall::view::{label, primary};

pub const PAGE_ID: &str = "fresh-page";

pub fn view<'a>(s: &'a Fresh, c: Ctx<'a>) -> Element<'a, Msg> {
    let page = container(body(s, c)).padding(page_padding()).width(Length::Fill);
    parts::scroll(page, c.palette).id(PAGE_ID).height(Length::Fill).into()
}

fn body<'a>(s: &'a Fresh, c: Ctx<'a>) -> Column<'a, Msg> {
    let p = c.palette;
    let title = text(c.t("nav.freshSetup"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let about = reading(label(c.t("freshSetup.subtitle"), 13.0, p.text_secondary), 780.0);
    let later = reading(label(c.t("freshSetup.later"), 12.0, p.text_muted), 780.0);
    // Simple has nothing to tick.
    let about = (!c.folded).then_some(about);
    let mut out = column![title, space().height(8)].push(about);
    out = out.push(space().height(4)).push(later).push(space().height(18));

    if s.step != Step::Choose {
        return out.push(review(s, c));
    }
    for why in &s.failed {
        out = out.push(label(why.as_str(), 13.0, p.danger_ink)).push(space().height(6));
    }

    // Simple, before More options: one card and one button.
    if c.folded {
        return out.push(simple(s, &c));
    }
    out = out.push(tools(s, &c)).push(space().height(18));
    for group in Group::ALL {
        let tweaks: Vec<_> = words::in_group(s, group, &c).collect();
        if tweaks.is_empty() {
            continue;
        }
        out = out.push(heading(words::group(group, &c), p));
        if group == Group::Deep {
            out = out.push(space().height(4));
            out = out.push(reading(label(c.t("freshSetup.deepNote"), 12.0, p.text_secondary), 780.0));
            if !words::filtering(s) {
                let show = ghost(words::deep(s, &c), 12.0, false, Some(Msg::Deep), p);
                out = out.push(space().height(8)).push(show);
            }
        }
        if words::open(s, group) {
            for tweak in tweaks {
                out = out.push(space().height(8)).push(setting(s, &c, tweak));
            }
        }
        out = out.push(space().height(22));
    }
    if !words::filtering(s) || s.extras.iter().flatten().any(|e| s.matches(&[&e.name])) {
        out = out.push(apps(s, &c));
    }
    out = out.push(space().height(14)).push(label(c.t("freshSetup.installer"), 12.0, p.text_muted));
    if words::undo_waits(s, &c) {
        out = out.push(space().height(14)).push(admin_restart::view(&s.restart, c.catalog, p, Msg::Restart));
    }
    out.push(space().height(18)).push(go(s, &c))
}

/// The button to the list of what was ticked.
fn go<'a>(s: &'a Fresh, c: &Ctx<'a>) -> Element<'a, Msg> {
    let count = s.ticked.len() + s.apps.len();
    let word = c.ta("freshSetup.review", &[("count", (count as i64).into())]);
    primary(word, (count > 0).then_some(Msg::Review), c.palette)
}

/// What Recommended will do, the button, and what can be undone.
fn simple<'a>(s: &'a Fresh, c: &Ctx<'a>) -> Column<'a, Msg> {
    let p = c.palette;
    let done = s.extras.is_some() && !words::offers(s);
    let said = c.t(if done { "freshSetup.simpleDone" } else { "freshSetup.simple" });
    let mut card = column![label(said, 14.0, p.text_primary)].spacing(14);
    if words::offers(s) {
        card = card.push(recommended_button(c.t("guide.recommended"), Some(Msg::Quick), p));
    }
    let mut out = column![panel(card, p)];
    for tweak in TWEAKS.iter().filter(|t| s.journal.applied(t.id)) {
        out = out.push(space().height(8)).push(setting(s, c, tweak));
    }
    if words::undo_waits(s, c) {
        out = out.push(space().height(14)).push(admin_restart::view(&s.restart, c.catalog, p, Msg::Restart));
    }
    out
}

/// The filter, and what to tick at one press.
fn tools<'a>(s: &'a Fresh, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let field = text_input(&c.t("freshSetup.filter"), &s.filter)
        .on_input(Msg::Filter)
        .padding(Padding { top: 9.0, right: 14.0, bottom: 9.0, left: 14.0 })
        .size(13)
        .font(geist(font::Weight::Normal))
        .style(move |_, status| {
            let focused = matches!(status, text_input::Status::Focused { .. });
            text_input::Style {
                background: Background::Color(p.bg_panel),
                border: Border {
                    color: if focused { p.accent_primary } else { p.border_subtle },
                    width: 1.0,
                    radius: 12.0.into(),
                },
                icon: p.text_muted,
                placeholder: p.text_muted,
                value: p.text_primary,
                selection: p.accent_primary_soft,
            }
        });
    let none = s.ticked.is_empty() && s.apps.is_empty();
    let advice = words::offers(s).then(|| recommended_button(c.t("guide.recommended"), Some(Msg::Recommended), p));
    let buttons = row![]
        .push(advice)
        .push(ghost(c.t("applications.clearSelection"), 12.5, false, (!none).then_some(Msg::Clear), p))
        .push(go(s, c))
        .spacing(8)
        .align_y(Alignment::Center);
    ends(container(field).max_width(360), buttons, 16.0, 8.0)
}

fn setting<'a>(s: &'a Fresh, c: &Ctx<'a>, tweak: &'static Tweak) -> Element<'a, Msg> {
    let p = c.palette;
    let (note, undo) = words::standing(s, tweak.id, c);
    let free = !s.done.iter().any(|d| d == tweak.id);
    let ticked = s.ticked.iter().any(|t| t == tweak.id);
    let name = label(words::name(tweak.id, c), 13.5, p.text_primary).font(geist(font::Weight::Medium));
    let mark = tweak.recommended.then(|| recommended_mark(c.t("guide.recommended"), p));
    // A word beside the colour, for who does not tell colours apart.
    let careful = (tweak.group == Group::Deep).then(|| badge(&c.t("freshSetup.careful"), BadgeKind::Danger, p));
    let top = row![name].push(mark).push(careful).spacing(8).align_y(Alignment::Center);
    let mut about = column![top, label(words::what(tweak.id, c), 12.0, p.text_secondary)].spacing(4);
    if let Some(note) = note {
        about = about.push(label(note, 12.0, p.text_muted));
    }
    let tick = checkbox(ticked, free, Msg::Tick(tweak.id), p);
    let line = row![tick, about.width(Length::Fill)].spacing(12).align_y(Alignment::Center);
    let button: Element<'a, Msg> = match undo {
        Some((word, msg)) => ghost(word, 12.5, false, Some(msg), p),
        None => space().into(),
    };
    panel(ends(line, button, 16.0, 8.0), p).into()
}

fn apps<'a>(s: &'a Fresh, c: &Ctx<'a>) -> Column<'a, Msg> {
    let p = c.palette;
    let mut out = column![heading(c.t("freshSetup.apps"), p)];
    match &s.extras {
        None => out = out.push(space().height(8)).push(label(c.t("freshSetup.looking"), 13.0, p.text_secondary)),
        Some(extras) if extras.is_empty() => {
            out = out.push(space().height(8)).push(label(c.t("freshSetup.noApps"), 13.0, p.text_secondary));
        }
        Some(extras) => {
            for extra in extras.iter().filter(|e| s.matches(&[&e.name])) {
                let ticked = s.apps.contains(&extra.full_name);
                let tick = checkbox(ticked, true, Msg::TickApp(extra.full_name.clone()), p);
                let mark = recommended_app(&extra.full_name).then(|| recommended_mark(c.t("guide.recommended"), p));
                let line = row![tick, label(extra.name.as_str(), 13.5, p.text_primary)].push(mark).spacing(12);
                out = out.push(space().height(8)).push(panel(line.align_y(Alignment::Center), p));
            }
        }
    }
    out
}

fn review<'a>(s: &'a Fresh, c: Ctx<'a>) -> Column<'a, Msg> {
    let p = c.palette;
    let mut list = column![heading(c.t("freshSetup.check"), p)].spacing(6);
    for line in words::listed(s, &c) {
        list = list.push(label(line, 13.5, p.text_primary));
    }
    let (said, buttons) = words::review(s, &c);
    let mut out = column![panel(list, p), space().height(14)].spacing(6);
    for line in said {
        out = out.push(reading(label(line, 13.0, p.text_secondary), 780.0));
    }
    let buttons = buttons.into_iter().enumerate().map(|(i, (word, msg))| match msg {
        // Going back is never the thing to press.
        Some(msg) if i == 0 && !matches!(msg, Msg::Back) => primary(word, Some(msg), p),
        msg => ghost(word, 12.5, false, msg, p),
    });
    out = out.push(space().height(6)).push(row(buttons).spacing(10).align_y(Alignment::Center).wrap());
    if !c.elevated && s.step == Step::Review {
        out = out.push(space().height(6)).push(admin_restart::view(&s.restart, c.catalog, p, Msg::Restart));
    }
    out
}

fn heading<'a>(words: String, p: &'static Palette) -> Element<'a, Msg> {
    label(words, 16.0, p.text_primary).into()
}

fn panel<'a>(content: impl Into<Element<'a, Msg>>, p: &'static Palette) -> container::Container<'a, Msg> {
    container(content).padding([density::pad(12.0), 16.0]).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.glass_bg)),
        border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    })
}
