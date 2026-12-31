//! The uninstalls Prune did (3.x `HistoryView.jsx`): the list, and beside it the
//! details of the one that is chosen.
use crate::density;
use iced::widget::{Row, button, column, container, row, space, text};
use iced::{Alignment, Background, Border, Length, font};
use serde_json::Value;

use super::page::{El, nothing as nothing_there, panel, path, said};
use super::state::{Msg, Quarantine, entry_id};
use super::words::{self, Detail};
use crate::applications::widgets::{chip_box, ghost, plain};
use crate::dashboard::page::small;
use crate::deep_clean::ends::{ends, under};
use crate::deep_clean::parts;
use crate::disk_map::Ctx;
use crate::measure;
use crate::screen::geist;
use crate::uninstall::view::{danger, label};

pub const LIST_ID: &str = "quarantine-history";
const ROW: f32 = 64.0;
const EDGE: f32 = 5.0;
/// Narrower than this the details stand above the list.
const TWO_COLUMNS: f32 = 560.0;

pub(super) fn nothing<'a>(q: &'a Quarantine, c: &Ctx<'a>) -> El<'a> {
    let p = c.palette;
    if let Some(why) = q.history.error() {
        return said(words::history_error(why, c), p.danger_ink, p);
    }
    if q.history.loading() {
        return said(c.t("quarantine.loading"), p.text_secondary, p);
    }
    nothing_there(c.t("uninstallerV3.history.emptyHeading"), c.t("uninstallerV3.history.emptyBody"), p)
}

/// How many there are, and the way to be rid of them.
pub(super) fn count<'a>(q: &'a Quarantine, c: &Ctx<'a>) -> El<'a> {
    let p = c.palette;
    let words = plain(words::history_count(q, c), 13.0).color(p.text_secondary);
    let mut line: Vec<El<'a>> = Vec::new();
    if q.asking_clear {
        let free = |msg: Msg| (!q.clearing).then_some(msg);
        line.push(plain(c.t("uninstallerV3.history.clearConfirm"), 12.5).color(p.danger_ink).into());
        line.push(small(c.t("quarantine.cancel"), free(Msg::CancelClear), p));
        line.push(danger(c.t("uninstallerV3.history.clearNow"), 12.0, [7.0, 15.0], free(Msg::Clear), p));
    } else {
        line.push(ghost(c.t("uninstallerV3.history.clear"), 12.5, true, Some(Msg::AskClear), p));
    }
    let buttons = Row::with_children(line).spacing(8).height(38).align_y(Alignment::Center);
    column![ends(words, buttons, 16.0, 6.0), space().height(16)].into()
}

pub(super) fn view<'a>(q: &'a Quarantine, c: &Ctx<'a>, top: El<'a>, width: f32, room: f32) -> El<'a> {
    let two = width >= TWO_COLUMNS;
    // 3.x's `1fr 1.1fr` with 16 px between them.
    let left = if two { (width - 16.0) / 2.1 } else { width };
    let right = if two { width - 16.0 - left } else { width };
    let list = container(list(q, c, left, room)).width(left);
    let about = container(about(q, c, right)).width(right);
    let rest: El<'a> = if two { row![list, about].spacing(16).into() } else { column![about, list].spacing(16).into() };
    under(top, rest, room, 320.0)
}

fn list<'a>(q: &'a Quarantine, c: &Ctx<'a>, width: f32, height: f32) -> El<'a> {
    let rows = q.history.rows();
    let first = (((q.scrolled - height) / density::row(ROW)).floor().max(0.0) as usize).min(rows.len());
    let last = (((q.scrolled + 2.0 * height) / density::row(ROW)).ceil().max(0.0) as usize).clamp(first, rows.len());
    let mut out = column![space().height(first as f32 * density::row(ROW))];
    for (i, entry) in rows.iter().enumerate().take(last).skip(first) {
        out = out.push(line(q, entry, i > 0, c, width - 2.0 * EDGE));
    }
    out = out.push(space().height((rows.len() - last) as f32 * density::row(ROW)));
    let scroll = parts::scroll(out, c.palette).id(LIST_ID).on_scroll(|v| Msg::Scrolled(v.absolute_offset().y));
    panel(scroll, c.palette).padding(EDGE).into()
}

fn line<'a>(q: &'a Quarantine, entry: &'a Value, ruled: bool, c: &Ctx<'a>, width: f32) -> El<'a> {
    let p = c.palette;
    let id = entry_id(entry);
    let on = q.selected.as_deref() == Some(id);
    let room = width - 24.0;
    let how = words::entry_outcome(entry, c);
    let left = room - how.as_ref().map_or(0.0, |w| measure::width(w, 11.0, true) + 24.0);
    let name = plain(measure::fit(words::entry_name(entry), left * 0.97, 13.0, false), 13.0)
        .font(geist(font::Weight::Medium))
        .color(p.text_primary)
        .width(Length::Fill);
    let chip = how.map(|word| chip_box(word, p.surface_hover, p.text_secondary, p.control_border));
    let words = column![
        row![name].push(chip).spacing(12).align_y(Alignment::Center),
        plain(measure::fit(&words::entry_line(entry), room, 11.5, false), 11.5).color(p.text_muted),
    ]
    .spacing(3);
    let press = button(container(words).center_y(Length::Fill))
        .padding([0.0, 12.0])
        .width(Length::Fill)
        .height(density::row(ROW) - 1.0)
        .on_press(Msg::Select(id.to_owned()))
        .style(move |_, status| {
            let fill = match status {
                _ if on => Some(p.surface_hover),
                button::Status::Hovered | button::Status::Pressed => Some(p.surface_subtle),
                _ => None,
            };
            button::Style {
                background: fill.map(Background::Color),
                border: Border { radius: 8.0.into(), ..Border::default() },
                ..button::Style::default()
            }
        });
    let rule: El<'a> = if ruled { parts::hairline(p.border_subtle) } else { space().height(1).into() };
    column![rule, press].into()
}

fn about<'a>(q: &'a Quarantine, c: &Ctx<'a>, width: f32) -> El<'a> {
    let p = c.palette;
    let Some(entry) = q.selected_entry() else {
        let words = label(c.t("uninstallerV3.history.selectPrompt"), 13.0, p.text_muted);
        return panel(words, p).padding(21).height(120).into();
    };
    let rows = words::details(entry, c);
    let room = width - 42.0;
    let widest = rows.iter().map(|r| measure::width(&r.name, 12.5, false)).fold(0.0, f32::max);
    let names = (widest + 2.0).min(room * 0.45);
    let lines = rows.into_iter().map(|r| detail(r, names, room - names - 16.0, c));
    let scroll = parts::scroll(container(column(lines).spacing(8)).padding([20.0, 20.0]), p);
    panel(scroll, p).padding(1).into()
}

fn detail<'a>(d: Detail, names: f32, room: f32, c: &Ctx<'a>) -> El<'a> {
    let p = c.palette;
    let value: El<'a> = if d.mono {
        path(&d.value, room, p.text_primary)
    } else {
        label(d.value, 12.5, p.text_primary).wrapping(text::Wrapping::WordOrGlyph).width(room).into()
    };
    row![label(d.name, 12.5, p.text_muted).width(names), value].spacing(16).into()
}
