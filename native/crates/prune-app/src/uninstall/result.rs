//! What a leftover removal did (3.x 3.3.0 `RemovalResult.jsx`), and the
//! done step around it: failures listed by name below the figures, never
//! folded into them.
use iced::widget::{column, container, row, text};
use iced::{Alignment, Background, Border, Element, Length};
use prune_core::i18n::{FluentValue, count};
use prune_core::programs::view::format_bytes;
use prune_core::removal::leftovers::RemovalOutcome;
use prune_core::removal::model::Destination;

use super::dialog::Msg;
use super::flow::{item_total, removal_counts_of, split_size};
use super::view::label;
use super::view::{Ctx, primary};
use crate::applications::widgets::{icon, mono_label, plain};

const CHECK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"##;

pub fn destination_word(d: Destination) -> &'static str {
    match d {
        Destination::Quarantine => "quarantine",
        Destination::Recycle => "recycle",
        Destination::Permanent => "permanent",
    }
}

/// "1,483 items" in the current language: the catalog picks the word form
/// from the number, and the figure gets its separators afterwards.
pub fn item_phrase(ctx: &Ctx, items: u64) -> String {
    let words = ctx.catalog.t("uninstallModal.summary.item", &[("n", count(items as usize))]);
    words.replacen(&items.to_string(), &grouped(items), 1)
}

/// Thousands separated by commas, as `toLocaleString()` prints in English.
pub fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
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
    let freed = row![
        plain(figure, 44.0).color(p.text_primary),
        plain(unit, 18.0).color(p.text_secondary),
        label(ctx.catalog.t("uninstallModal.result.freed", &[]), 14.0, p.text_muted),
    ]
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
    if let Some(tasks) = &removal.scheduled_tasks {
        if !tasks.removed.is_empty() {
            c = c.push(label(
                ctx.catalog.t("uninstallerV3.tasks.removed", &[("n", count(tasks.removed.len()))]),
                12.0,
                p.text_secondary,
            ));
        }
        if !tasks.failed.is_empty() {
            let mut list = column![label(
                ctx.catalog.t("uninstallerV3.tasks.failedHeading", &[("n", count(tasks.failed.len()))]),
                12.0,
                p.warning
            )]
            .spacing(4);
            for f in &tasks.failed {
                list = list.push(mono_label(format!("{}{} \u{2014} {}", f.path, f.name, f.reason), 11.0, p.text_muted));
            }
            c = c.push(list);
        }
    }
    if !removal.restore_point.created {
        let reason = removal.restore_point.reason.clone().unwrap_or_default();
        let mut words = ctx.catalog.t("uninstallModal.noRestorePoint", &[("reason", FluentValue::from(reason))]);
        if removal.destination == Destination::Quarantine {
            words = format!("{words} {}", ctx.catalog.t("uninstallModal.quarantineStillWorks", &[]));
        }
        c = c.push(label(words, 12.0, p.text_muted));
    }
    c.push(primary(ctx.catalog.t("uninstallModal.done", &[]), Some(Msg::Close), p)).into()
}
