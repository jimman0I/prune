//! What a leftover removal did (3.x 3.3.0 `RemovalResult.jsx`), and the
//! done step around it: failures listed by name below the figures, never
//! folded into them.
use super::batch::{Batch, Phase};
use iced::widget::{column, container, row, text};
use iced::{Alignment, Background, Border, Element, Length};
use prune_core::i18n::{Catalog, FluentValue, count, grouped, grouped_count};
use prune_core::programs::view::format_bytes;
use prune_core::removal::leftovers::RemovalOutcome;
use prune_core::removal::model::Destination;
use prune_core::uninstall::model::RestorePointResult;
use prune_core::uninstall::restore_point::{ONE_A_DAY, PROTECTION_OFF};

use super::dialog::{Msg, Protect, Step, Uninstall};
use super::flow::{item_total, removal_counts_of, split_size};
use super::view::label;
use super::view::warning;
use super::view::{Ctx, primary};
use crate::applications::widgets::ghost;
use crate::applications::widgets::{icon, mono_label, plain};
use crate::theme::Palette;

const CHECK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"##;

pub fn destination_word(d: Destination) -> &'static str {
    match d {
        Destination::Quarantine => "quarantine",
        Destination::Recycle => "recycle",
        Destination::Permanent => "permanent",
    }
}

/// "1,483 items" in the current language.
pub fn item_phrase(ctx: &Ctx, items: u64) -> String {
    ctx.catalog.t("uninstallModal.summary.item", &[("n", grouped_count(items))])
}

fn tile<'a>(value: u64, word: String, note: Option<String>, ctx: &Ctx) -> Element<'a, Msg> {
    let p = ctx.palette;
    let mut c = column![label(word, 11.5, p.text_muted), plain(grouped(value), 20.0).color(p.text_primary)].spacing(4);
    if let Some(n) = note {
        c = c.push(label(n, 11.0, p.text_muted));
    }
    container(c)
        .padding([12.0, 14.0])
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.surface_subtle)),
            border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        })
        .into()
}

/// The word after the size. Only a permanent delete freed anything: what went
/// to Quarantine or the Recycle Bin still takes the space until it is emptied.
pub fn freed_word(destination: Destination, catalog: &Catalog) -> Option<String> {
    (destination == Destination::Permanent).then(|| catalog.t("uninstallModal.result.freed", &[]))
}

/// The figures: the headline, the size freed as a 44 px figure with its
/// unit, three tiles, and the line on how to get it back.
pub fn view<'a>(removal: &RemovalOutcome, ctx: &Ctx) -> Element<'a, Msg> {
    let p = ctx.palette;
    let counts = removal_counts_of(removal);
    let dest = destination_word(removal.destination);
    let items = item_total(&counts);
    let (figure, unit) = split_size(&format_bytes(Some(counts.bytes), ctx.units));
    let headline = ctx
        .catalog
        .t(&format!("uninstallModal.result.headline.{dest}"), &[("items", FluentValue::from(item_phrase(ctx, items)))]);
    let word = freed_word(removal.destination, ctx.catalog).map(|w| label(w, 14.0, p.text_muted));
    let freed = row![plain(figure, 44.0).color(p.text_primary), plain(unit, 18.0).color(p.text_secondary)]
        .push(word)
        .spacing(8)
        .align_y(Alignment::End);
    let values = (counts.registry_value_count > 0)
        .then(|| ctx.catalog.t("uninstallModal.result.values", &[("n", count(counts.registry_value_count as usize))]));
    let tiles = row![
        tile(counts.file_count, ctx.catalog.t("uninstallModal.result.files", &[]), None, ctx),
        tile(counts.registry_key_count, ctx.catalog.t("uninstallModal.result.registryKeys", &[]), values, ctx),
        tile(counts.task_count, ctx.catalog.t("uninstallModal.result.tasks", &[]), None, ctx),
    ]
    .spacing(10);
    column![
        row![icon(CHECK, 16.0, p.success), plain(headline, 14.0).color(p.text_primary)]
            .spacing(8)
            .align_y(Alignment::Center),
        freed,
        tiles,
        label(ctx.catalog.t(&format!("uninstallModal.result.where.{dest}"), &[]), 12.0, p.text_secondary),
    ]
    .spacing(14)
    .into()
}

/// How a line about a removal is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    Plain,
    Muted,
    Warning,
    /// A path or a name, and why it stayed.
    Path,
}

impl Ink {
    fn line<'a, M: 'a>(self, words: String, path_size: f32, p: &'static Palette) -> Element<'a, M> {
        match self {
            Ink::Plain => label(words, 12.0, p.text_secondary).into(),
            Ink::Muted => label(words, 12.0, p.text_muted).into(),
            Ink::Warning => label(words, 12.0, p.warning).into(),
            Ink::Path => mono_label(words, path_size, p.text_muted).wrapping(text::Wrapping::WordOrGlyph).into(),
        }
    }
}

/// The lines one under another, what a heading names close below it.
pub(super) fn lines<'a, M: 'a>(words: Vec<(String, Ink)>, path_size: f32, p: &'static Palette) -> Vec<Element<'a, M>> {
    let mut groups: Vec<Vec<Element<'a, M>>> = Vec::new();
    for (words, ink) in words {
        match groups.last_mut().filter(|_| ink == Ink::Path) {
            Some(group) => group.push(ink.line(words, path_size, p)),
            None => groups.push(vec![ink.line(words, path_size, p)]),
        }
    }
    groups.into_iter().map(|group| column(group).spacing(4).into()).collect()
}

/// What happened to the scheduled tasks (3.x `TaskRemovalNotice`).
pub(super) fn task_words(removal: &RemovalOutcome, ctx: &Ctx) -> Vec<(String, Ink)> {
    let Some(tasks) = &removal.scheduled_tasks else { return Vec::new() };
    let said = |key: &str, n: usize| ctx.catalog.t(key, &[("n", count(n))]);
    let mut out = Vec::new();
    if !tasks.removed.is_empty() {
        out.push((said("uninstallerV3.tasks.removed", tasks.removed.len()), Ink::Plain));
    }
    if !tasks.failed.is_empty() {
        out.push((said("uninstallerV3.tasks.failedHeading", tasks.failed.len()), Ink::Warning));
        out.extend(tasks.failed.iter().map(|f| (format!("{}{} \u{2014} {}", f.path, f.name, f.reason), Ink::Path)));
    }
    out
}

/// What stands above a dialog's steps about the restore point it asked for.
pub(super) struct Note {
    pub words: String,
    /// The button that turns System Protection on, and whether it can be pressed.
    pub turn_on: Option<bool>,
}

/// That the restore point asked for before the uninstaller was not made.
fn note(point: &RestorePointResult, protect: &Protect, ctx: &Ctx) -> Note {
    let t = |key: &str| ctx.catalog.t(key, &[]);
    let said = |key: &str, reason: &str| ctx.catalog.t(key, &[("reason", FluentValue::from(reason.to_owned()))]);
    let plain = |words: String| Note { words, turn_on: None };
    let reason = point.reason.clone().unwrap_or_default();
    if reason == ONE_A_DAY {
        return plain(t("uninstallModal.restorePointToday"));
    }
    if reason != PROTECTION_OFF {
        return plain(said("uninstallModal.noRestorePoint", &reason));
    }
    match protect {
        Protect::On => plain(t("uninstallModal.protectionOn")),
        Protect::Failed(why) => Note { words: said("uninstallModal.protectionFailed", why), turn_on: Some(true) },
        _ => Note { words: t("uninstallModal.protectionOff"), turn_on: Some(*protect != Protect::Turning) },
    }
}

/// The note above the dialog's steps. Not twice: the done step has its own
/// line when the removal got no restore point either, unless there is
/// something to press.
pub(super) fn missing_note(d: &Uninstall, ctx: &Ctx) -> Option<Note> {
    let below = d.step == Step::Done && d.removal.as_ref().is_some_and(|r| !r.restore_point.created);
    let note = note(d.restore_point_missing()?, &d.protect, ctx);
    (!below || note.turn_on.is_some()).then_some(note)
}

pub(super) fn batch_missing_note(b: &Batch, ctx: &Ctx) -> Option<Note> {
    let below = b.phase == Phase::Done && b.removal.as_ref().is_some_and(|r| !r.restore_point.created);
    let note = note(b.restore_point_missing()?, &b.protect, ctx);
    (!below || note.turn_on.is_some()).then_some(note)
}

/// The note, with its button under it.
pub(super) fn note_view<'a, M: Clone + 'a>(note: Note, turn_on: M, ctx: Ctx<'a>) -> Element<'a, M> {
    let p = ctx.palette;
    let mut out = column![warning(note.words, p)].spacing(8);
    if let Some(ready) = note.turn_on {
        let word = ctx.catalog.t("uninstallModal.protectionTurnOn", &[]);
        out = out.push(ghost(word, 12.5, true, ready.then_some(turn_on), p));
    }
    out.into()
}

/// That there is no restore point, and why.
pub(super) fn restore_words(removal: &RemovalOutcome, ctx: &Ctx) -> Option<String> {
    if removal.restore_point.created {
        return None;
    }
    let reason = removal.restore_point.reason.clone().unwrap_or_default();
    let words = ctx.catalog.t("uninstallModal.noRestorePoint", &[("reason", FluentValue::from(reason))]);
    if removal.destination != Destination::Quarantine {
        return Some(words);
    }
    Some(format!("{words} {}", ctx.catalog.t("uninstallModal.quarantineStillWorks", &[])))
}

/// The done step: the figures, then each failure by name, the tasks, a
/// missing restore point, and Done.
pub fn done<'a>(removal: &'a RemovalOutcome, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let mut c = column![view(removal, &ctx)].spacing(14);
    if !removal.failed_files.is_empty() {
        let mut list = column![label(
            ctx.catalog.t("uninstallModal.failedFilesHeading", &[("n", count(removal.failed_files.len()))]),
            12.0,
            p.danger
        )]
        .spacing(4);
        for f in &removal.failed_files {
            list = list.push(
                mono_label(format!("{} \u{2014} {}", f.path, f.reason), 11.0, p.text_muted)
                    .wrapping(text::Wrapping::WordOrGlyph),
            );
        }
        c = c.push(list);
    }
    if !removal.failed_registry_keys.is_empty() {
        let keys: Vec<&str> = removal.failed_registry_keys.iter().map(|k| k.path()).collect();
        c = c.push(
            column![
                label(
                    format!(
                        "{} {}",
                        ctx.catalog.t("uninstallModal.failedRegistryKeysHeading", &[("n", count(keys.len()))]),
                        ctx.catalog.t("uninstallModal.failedRegistryKeysNote", &[])
                    ),
                    12.0,
                    p.warning
                ),
                mono_label(keys.join(", "), 11.0, p.text_muted).wrapping(text::Wrapping::WordOrGlyph),
            ]
            .spacing(4),
        );
    }
    c = c.extend(lines(task_words(removal, &ctx), 11.0, p));
    if let Some(words) = restore_words(removal, &ctx) {
        c = c.push(label(words, 12.0, p.text_muted));
    }
    c.push(primary(ctx.catalog.t("uninstallModal.done", &[]), Some(Msg::Close), p)).into()
}
