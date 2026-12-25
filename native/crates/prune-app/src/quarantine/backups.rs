//! The backups (3.x `BackupManager.jsx`): registry exports and scheduled-task
//! definitions, saved before something with no Recycle Bin was changed.
use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Length, font};
use prune_core::removal::backups::Backup;

use super::page::{El, PAD, nothing, notice, panel, path, said, trouble};
use super::state::{FILES_COLLAPSED, Msg, Quarantine, Work};
use super::words;
use crate::applications::widgets::{chip_box, mono_label, plain};
use crate::dashboard::page::{small, small_primary};
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts;
use crate::disk_map::Ctx;
use crate::measure;
use crate::reading::reading;
use crate::screen::geist;
use crate::uninstall::view::{danger, label};

pub(super) fn view<'a>(q: &'a Quarantine, c: &Ctx<'a>, width: f32) -> El<'a> {
    let p = c.palette;
    if let Some(why) = q.backups.error() {
        return said(words::backups_error(why, c), p.danger_ink, p);
    }
    if q.backups.loading() {
        return said(c.t("quarantine.loading"), p.text_secondary, p);
    }
    let intro = reading(label(c.t("uninstallerV3.backups.intro"), 13.0, p.text_secondary), 640.0);
    let mut out = column![intro, space().height(20)];
    if let Some(o) = &q.outcome {
        let tone = if o.result.restored > 0 { p.success } else { p.warning };
        let mut lines = column![label(words::outcome(o, c), 12.5, tone)];
        if let Some(words) = words::not_restored(o, c) {
            lines = lines.push(space().height(8)).push(label(words, 12.5, p.warning));
            for f in &o.result.failed {
                let words = mono_label(words::failure(f), 11.0, p.text_secondary);
                lines = lines.push(space().height(4)).push(words.wrapping(text::Wrapping::WordOrGlyph));
            }
        }
        out = out.push(notice(lines, tone));
    }
    if let Some(why) = &q.backup_error {
        out = out.push(trouble(why, p));
    }
    if q.backups.rows().is_empty() {
        let words = (c.t("uninstallerV3.backups.emptyHeading"), c.t("uninstallerV3.backups.emptyBody"));
        return out.push(nothing(words.0, words.1, p)).into();
    }
    let cards = q.backups.rows().iter().map(|b| card(q, b, c, width - 2.0 * PAD));
    out.push(column(cards).spacing(16)).into()
}

fn card<'a>(q: &'a Quarantine, b: &'a Backup, c: &Ctx<'a>, room: f32) -> El<'a> {
    let p = c.palette;
    let kind = words::backup_kind(b, c);
    let left = room - measure::width(&kind, 11.0, true) - 24.0;
    let name = plain(measure::fit(&b.program_name, left, 14.0, false), 14.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Medium));
    let names = column![
        row![name, chip_box(kind, p.surface_hover, p.text_secondary, p.control_border)]
            .spacing(8)
            .align_y(Alignment::Center),
        plain(words::backup_line(b, c), 12.0).color(p.text_secondary),
    ]
    .spacing(4);
    let asked = q.backup_asking.as_ref().filter(|(id, _)| *id == b.id).map(|(_, what)| *what);
    let mut out = if asked.is_some() {
        column![names]
    } else {
        let busy = q.backup_busy.as_ref().filter(|(id, _)| *id == b.id).map(|(_, what)| *what);
        let ask = |what: Work| q.backup_busy.is_none().then(|| Msg::AskBackup(b.id.clone(), what));
        let buttons = row![
            small(words::restore_word(busy, c), ask(Work::Restoring), p),
            danger(delete_word(busy, c), 12.0, [7.0, 15.0], ask(Work::Deleting), p),
        ]
        .spacing(8);
        column![ends(names, buttons, 16.0, 10.0)]
    };
    let rule = || container(parts::hairline(p.border_subtle)).padding([12.0, 0.0]);
    if !words::is_registry(b) && !b.items.is_empty() {
        let items = b.items.iter().take(FILES_COLLAPSED).map(|item| path(item, room, p.text_muted));
        out = out.push(rule()).push(column(items).spacing(4));
    }
    if let Some(what) = asked {
        let ink = if what == Work::Deleting { p.danger_ink } else { p.text_secondary };
        let yes = match what {
            Work::Restoring => small_primary(c.t("uninstallerV3.backups.restoreNow"), Some(Msg::ConfirmBackup), p),
            Work::Deleting => {
                danger(c.t("uninstallerV3.backups.deleteNow"), 12.0, [7.0, 15.0], Some(Msg::ConfirmBackup), p)
            }
        };
        out = out
            .push(rule())
            .push(container(label(words::backup_question(b, what, c), 12.5, ink)).max_width(640))
            .push(space().height(12))
            .push(row![yes, small(c.t("quarantine.cancel"), Some(Msg::CancelBackup), p)].spacing(8));
    }
    panel(out.width(Length::Fill), p).padding(PAD).into()
}

pub(super) fn delete_word(busy: Option<Work>, c: &Ctx) -> String {
    if busy == Some(Work::Deleting) { c.t("quarantine.deleting") } else { c.t("uninstallerV3.monitor.deleteTrace") }
}
