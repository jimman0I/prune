//! The uninstall dialog's panel (3.x `UninstallModal.jsx`'s markup): the
//! title and Close in the header, and the step's own body.
use iced::widget::{Space, button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use prune_core::i18n::{Catalog, FluentValue};
use prune_core::leftovers::model::ScanMode;
use prune_core::settings::SizeUnits;
use prune_core::uninstall::wizard::{Handover, WizardEvent};

use super::dialog::{Msg, Step, Uninstall};
use crate::applications::widgets::label as one_line;
use crate::applications::widgets::{checkbox, ghost, icon, mono_label, plain, recommended_mark};
use crate::deep_clean::motion::{slide, spinner};
use crate::soft::{Face, Look, SoftButton};
use crate::theme::Palette;

/// A sentence: it wraps (at a word, or between characters where a language
/// has no spaces). The table's own labels stay on one line.
pub fn label<'a>(content: impl text::IntoFragment<'a>, size: f32, color: Color) -> text::Text<'a> {
    one_line(content, size, color).wrapping(text::Wrapping::WordOrGlyph)
}

#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    pub catalog: &'a Catalog,
    pub palette: &'static Palette,
    pub units: SizeUnits,
    /// How many screens the side bar lists, for the list of shortcuts.
    pub screens: usize,
    pub glass: container::Style,
}

const ALERT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="1.8"><circle cx="12" cy="12" r="10"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/></svg>"##;

/// The amber note with its circled "!".
pub fn warning<'a, M: 'a>(words: String, p: &'static Palette) -> Element<'a, M> {
    container(
        row![icon(ALERT, 15.0, p.warning), label(words, 12.5, p.warning).width(Length::Fill)]
            .spacing(10)
            .align_y(Alignment::Start),
    )
    .padding([12.0, 14.0])
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(Background::Color(p.warning_soft)),
        border: Border { color: Color { a: 0.25, ..p.warning }, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    })
    .into()
}

/// The accent button (`.btn-primary`).
pub fn primary<'a, M: Clone + 'a>(word: String, on_press: Option<M>, p: &'static Palette) -> Element<'a, M> {
    let face = |fill: Color| Face { fill, border: Color::TRANSPARENT, ink: p.accent_ink };
    // A button with nothing to do shows its resting face: dimmed.
    let rest = if on_press.is_some() { p.accent_primary } else { Color { a: 0.4, ..p.accent_primary } };
    let look = Look {
        rest: face(rest),
        hover: face(p.accent_primary_deep),
        press: face(p.accent_primary_deep),
        selected: None,
        border_width: 0.0,
        radius: 12.0,
    };
    SoftButton::new(plain(word, 13.0), look).padding([9.0, 18.0]).on_press_maybe(on_press).into()
}

/// The button for what cannot be undone (`.btn-danger`).
pub fn danger<'a, M: Clone + 'a>(
    word: String,
    size: f32,
    padding: impl Into<Padding>,
    on_press: Option<M>,
    p: &'static Palette,
) -> Element<'a, M> {
    let face = |fill: Color| Face { fill, border: p.danger_edge, ink: p.danger_ink };
    let dim = |c: Color| Color { a: c.a * 0.5, ..c };
    let rest = if on_press.is_some() {
        face(p.danger_soft)
    } else {
        Face { fill: dim(p.danger_soft), border: dim(p.danger_edge), ink: dim(p.danger_ink) }
    };
    let look = Look {
        rest,
        hover: face(p.danger_soft_hover),
        press: face(p.danger_soft_hover),
        selected: None,
        border_width: 1.0,
        radius: 8.0,
    };
    let word = plain(word, size).font(crate::screen::geist(iced::font::Weight::Medium));
    SoftButton::new(word, look).padding(padding).on_press_maybe(on_press).into()
}

/// The catalog key of a depth's name; its sentence is the same with `Hint` after it.
pub(super) fn scan_mode_key(m: ScanMode) -> String {
    format!("uninstallerV3.scanMode.{}", super::dialog::scan_mode_word(m))
}

/// The three-way choice of how deep to look (3.x `ScanModePicker`).
fn scan_mode_picker<'a>(mode: ScanMode, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let t = |k: String| ctx.catalog.t(&k, &[]);
    let pills = [ScanMode::Safe, ScanMode::Moderate, ScanMode::Advanced].map(|m| {
        let on = m == mode;
        let word = plain(t(scan_mode_key(m)), 12.5).color(if on { p.text_primary } else { p.text_muted });
        let usual = (m == ScanMode::Moderate).then(|| recommended_mark(t("guide.recommended".into()), p));
        button(row![word].push(usual).spacing(6).align_y(Alignment::Center))
            .padding([6.0, 12.0])
            .on_press(Msg::ChooseScanMode(m))
            .style(move |_, status| button::Style {
                background: (on || matches!(status, button::Status::Hovered))
                    .then_some(Background::Color(p.surface_hover)),
                border: Border { radius: 8.0.into(), ..Border::default() },
                ..button::Style::default()
            })
            .into()
    });
    column![
        label(t("uninstallerV3.scanMode.label".into()), 11.0, p.text_muted),
        row(pills).spacing(4),
        label(t(format!("{}Hint", scan_mode_key(mode))), 12.0, p.text_muted),
    ]
    .spacing(6)
    .into()
}

/// What the wizard automation is doing, or why it handed back (3.x `WizardNote`).
pub(crate) fn wizard_words(event: &Option<WizardEvent>, ctx: &Ctx) -> Option<(String, Color)> {
    let p = ctx.palette;
    match event.as_ref()? {
        WizardEvent::Handover { reason, .. } => {
            let word = match reason {
                Handover::Personal => "personal",
                Handover::Typing => "typing",
                Handover::UnknownButton => "unknownButton",
                Handover::UnknownChoice => "unknownChoice",
                Handover::Loop => "loop",
                Handover::Elevated => "elevated",
                Handover::TooMany => "tooMany",
            };
            Some((ctx.catalog.t(&format!("wizardV5.handover.{word}"), &[]), p.warning))
        }
        WizardEvent::Answered { act, label: l, .. } if !l.is_empty() => {
            let verb = match act.as_str() {
                "toggle" => "unticked",
                "select" => "chose",
                _ => "pressed",
            };
            let words =
                ctx.catalog.t(&format!("wizardV5.answered.{verb}"), &[("label", FluentValue::from(l.as_str()))]);
            Some((words, p.text_secondary))
        }
        WizardEvent::Answered { .. } => None,
    }
}

pub(crate) fn wizard_note<'a, M: 'a>(event: &Option<WizardEvent>, ctx: Ctx<'a>) -> Option<Element<'a, M>> {
    let size = if matches!(event, Some(WizardEvent::Handover { .. })) { 12.5 } else { 12.0 };
    wizard_words(event, &ctx).map(|(words, ink)| label(words, size, ink).into())
}

/// The command that runs, or that there is none.
pub(super) fn command_words(d: &Uninstall, ctx: &Ctx) -> String {
    if d.broken {
        return ctx.catalog.t("uninstallModal.noWorkingUninstaller", &[]);
    }
    let command = d.program.uninstall_string.clone().filter(|_| d.has_command());
    command.unwrap_or_else(|| ctx.catalog.t("uninstallModal.noUninstallCommand", &[]))
}

/// Who signed the program, once that is known.
pub(super) fn signature_words(d: &Uninstall, ctx: &Ctx) -> Option<(String, Color)> {
    use prune_core::programs::model::SigStatus;
    let (p, sig) = (ctx.palette, d.program.signature.as_ref()?);
    Some(match sig.status {
        SigStatus::Valid => {
            let by = sig.signer.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| d.program.publisher.clone());
            (ctx.catalog.t("sigV6.dialog.signedBy", &[("name", FluentValue::from(by))]), p.text_secondary)
        }
        SigStatus::Broken => (ctx.catalog.t("sigV6.dialog.broken", &[]), p.danger),
        SigStatus::Unsigned => (ctx.catalog.t("sigV6.dialog.unsigned", &[]), p.text_secondary),
    })
}

impl Uninstall {
    pub(super) fn has_command(&self) -> bool {
        self.program.uninstall_string.as_deref().is_some_and(|u| !u.trim().is_empty())
    }

    /// What the scan found, as the review shows it.
    pub(super) fn review(&self) -> Option<super::review::Review<'_, Msg>> {
        Some(super::review::Review {
            scan: self.scan.as_ref()?,
            selected: &self.selected,
            open_groups: &self.open_groups,
            destination: self.destination(),
            on: super::review::On {
                toggle: Msg::Toggle,
                bulk: Msg::BulkSelect,
                group: Msg::ToggleGroup,
                confirm: Msg::Confirm,
                skip: Msg::Close,
            },
        })
    }
}

/// The dialog's title: an ordinary uninstall, a broken one, or one of what is
/// not in the list.
pub fn title(d: &Uninstall, catalog: &Catalog) -> String {
    let key = match (d.standalone, d.broken) {
        (true, _) => {
            return catalog.t("uninstallerV3.forced.modalTitle", &[("n", FluentValue::from(d.program.name.clone()))]);
        }
        (_, true) => "uninstallModal.titleForce",
        _ => "uninstallModal.titleNormal",
    };
    catalog.t(key, &name_arg(d))
}

/// A step that is working (3.x `ProgressPhase`): the turning ring, its title,
/// the command or note under it, and a bar that slides without claiming how
/// far along it is, because nobody measures that.
fn progress<'a>(title: String, command: String, p: &'static Palette) -> Element<'a, Msg> {
    let bar = container(slide(4.0, p.surface_hover, p.accent_primary)).max_width(384);
    let body = column![
        working(p),
        Space::new().height(20),
        plain(title, 15.0).color(p.text_primary).align_x(Alignment::Center),
        Space::new().height(4),
        mono_label(command, 12.5, p.text_secondary).wrapping(text::Wrapping::WordOrGlyph).align_x(Alignment::Center),
        Space::new().height(24),
        bar,
    ]
    .align_x(Alignment::Center)
    .width(Length::Fill);
    container(body).padding([28.0, 0.0]).into()
}

/// The ring in its tile.
pub(crate) fn working<'a, M: 'a>(p: &'static Palette) -> Element<'a, M> {
    let soft = |a: f32| Color { a, ..p.accent_primary };
    container(spinner(24.0, p.accent_primary))
        .center_x(56)
        .center_y(56)
        .style(move |_| container::Style {
            background: Some(Background::Color(soft(0.1))),
            border: Border { color: soft(0.25), width: 1.0, radius: 16.0.into() },
            ..container::Style::default()
        })
        .into()
}

fn error_line<'a>(key: &str, error: &Option<String>, ctx: Ctx<'a>) -> Option<Element<'a, Msg>> {
    let e = error.as_ref()?;
    Some(label(ctx.catalog.t(key, &[("error", FluentValue::from(e.as_str()))]), 12.0, ctx.palette.danger).into())
}

fn name_arg(d: &Uninstall) -> [(&'static str, FluentValue<'static>); 1] {
    [("name", FluentValue::from(d.program.name.clone()))]
}

/// The forced search: the name to look for, the hint, the depth, the button.
fn search_block<'a>(d: &'a Uninstall, ctx: Ctx<'a>, hint: bool) -> Element<'a, Msg> {
    let p = ctx.palette;
    let t = |k: &str| ctx.catalog.t(k, &[]);
    let input = text_input("", &d.search_term).on_input(Msg::SearchTerm).padding([10.0, 14.0]).size(13.0).style(
        move |_, status| {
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
        },
    );
    let mut c = column![label(t("uninstallModal.searchForLabel"), 11.0, p.text_muted), input].spacing(6);
    if hint {
        c = c.push(label(ctx.catalog.t("uninstallModal.searchHint", &name_arg(d)), 12.0, p.text_muted));
    }
    c = c.push(scan_mode_picker(d.scan_mode(), ctx));
    if let Some(e) = error_line("uninstallModal.scanFailed", &d.error, ctx) {
        c = c.push(e);
    }
    let go = (!d.search_term.trim().is_empty()).then_some(Msg::ForcedScan);
    c.push(primary(t("uninstallModal.searchButton"), go, p)).spacing(12).into()
}

/// The tick beside Start, for one uninstall or a batch of them.
pub(super) fn restore_tick<'a, M: Clone + 'a>(on: bool, set: fn(bool) -> M, ctx: Ctx<'a>) -> Element<'a, M> {
    let p = ctx.palette;
    row![
        checkbox(on, true, set(!on), p),
        label(ctx.catalog.t("uninstallModal.restorePointFirst", &[]), 12.5, p.text_secondary),
        recommended_mark(ctx.catalog.t("guide.recommended", &[]), p),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .into()
}

fn confirm<'a>(d: &'a Uninstall, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let t = |k: &str| ctx.catalog.t(k, &[]);
    let mut c = column![].spacing(14);
    if d.running {
        c = c.push(warning(ctx.catalog.t("uninstallModal.runningWarning", &name_arg(d)), p));
    }
    if d.broken {
        if d.standalone {
            c = c.push(label(t("uninstallerV3.forced.scanIntro"), 13.0, p.text_secondary));
            if let Some(folder) = &d.program.install_location {
                c = c.push(mono_label(
                    ctx.catalog.t("uninstallerV3.forced.folderLine", &[("f", FluentValue::from(folder.as_str()))]),
                    11.5,
                    p.text_muted,
                ));
            }
        } else {
            let reason = d.program.health.as_ref().and_then(|h| h.reason.clone()).unwrap_or_default();
            c = c.push(warning(
                ctx.catalog.t("uninstallModal.orphanedWarning", &[("reason", FluentValue::from(reason))]),
                p,
            ));
            c = c.push(label(t("uninstallModal.brokenIntro"), 13.0, p.text_secondary));
        }
        return c.push(search_block(d, ctx, !d.standalone)).into();
    }
    c = c.push(label(ctx.catalog.t("uninstallModal.normalIntro", &name_arg(d)), 13.0, p.text_secondary));
    c = c.push(mono_label(command_words(d, &ctx), 11.5, p.text_muted).wrapping(text::Wrapping::WordOrGlyph));
    if let Some((words, colour)) = signature_words(d, &ctx) {
        c = c.push(label(words, 12.0, colour));
    }
    if let Some(e) = error_line("uninstallModal.uninstallFailed", &d.error, ctx) {
        c = c.push(e);
    }
    if d.auto_remove_offered() {
        c = c.push(
            row![
                checkbox(d.auto_remove, true, Msg::AutoRemove(!d.auto_remove), p),
                label(t("uninstallModal.autoRemoveLeftovers"), 12.5, p.text_secondary)
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        );
    }
    c = c.push(restore_tick(d.opts.restore_point_before_uninstall, Msg::RestorePoint, ctx));
    c.push(primary(t("uninstallModal.startButton"), d.has_command().then_some(Msg::Start), p)).into()
}

fn body<'a>(d: &'a Uninstall, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let t = |k: &str| ctx.catalog.t(k, &[]);
    match d.step {
        Step::Confirm => confirm(d, ctx),
        Step::Uninstalling => {
            let title = d.progress_title.map(t).unwrap_or_else(|| t("uninstallModal.progress.runningNative"));
            let mut c = column![progress(title, command_words(d, &ctx), p)].spacing(12);
            if let Some(note) = wizard_note(&d.wizard, ctx) {
                c = c.push(note);
            }
            if d.stalled {
                c = c.push(label(t("uninstallModal.stillWaiting"), 12.0, p.text_muted));
            }
            c.into()
        }
        Step::ReadyToScan => {
            let mut c = column![
                label(ctx.catalog.t("uninstallModal.readyToScan.body", &name_arg(d)), 13.0, p.text_secondary),
                scan_mode_picker(d.scan_mode(), ctx)
            ]
            .spacing(14);
            if let Some(e) = error_line("uninstallModal.scanFailed", &d.error, ctx) {
                c = c.push(e);
            }
            c.push(
                row![
                    primary(t("uninstallModal.readyToScan.scanButton"), Some(Msg::Scan), p),
                    ghost(t("uninstallModal.close"), 13.0, true, Some(Msg::Close), p)
                ]
                .spacing(10),
            )
            .into()
        }
        Step::StillInstalled => column![
            warning(ctx.catalog.t("uninstallModal.stillInstalledWarning", &name_arg(d)), p),
            label(t("uninstallModal.brokenIntro"), 13.0, p.text_secondary),
            search_block(d, ctx, true),
        ]
        .spacing(14)
        .into(),
        Step::Scanning => {
            let title = if d.broken {
                t("uninstallModal.progress.searchingLeftovers")
            } else {
                t("uninstallModal.progress.scanningLeftovers")
            };
            progress(title, t("uninstallModal.progress.checkingCommand"), p)
        }
        Step::Removing => {
            let w = match d.destination() {
                prune_core::removal::model::Destination::Quarantine => "quarantine",
                prune_core::removal::model::Destination::Recycle => "recycle",
                prune_core::removal::model::Destination::Permanent => "permanent",
            };
            progress(
                t(&format!("uninstallModal.removing.{w}.title")),
                t(&format!("uninstallModal.removing.{w}.command")),
                p,
            )
        }
        Step::NoScan => column![
            label(ctx.catalog.t("uninstallModal.noScan", &name_arg(d)), 13.0, p.text_secondary),
            primary(t("uninstallModal.done"), Some(Msg::Close), p),
        ]
        .spacing(14)
        .into(),
        Step::Review => match d.review() {
            Some(review) => {
                let mut c = column![].spacing(10).height(Length::Fill);
                if let Some(e) = error_line("uninstallModal.removalFailed", &d.error, ctx) {
                    c = c.push(e);
                }
                c.push(super::review::view(review, ctx)).into()
            }
            None => Space::new().into(),
        },
        Step::Done => match &d.removal {
            Some(removal) => super::result::done(removal, ctx),
            None => Space::new().into(),
        },
    }
}

/// The panel: at most 680 px wide, its body scrolling under the header.
pub fn view<'a>(d: &'a Uninstall, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let title = title(d, ctx.catalog);
    let close = ghost(ctx.catalog.t("uninstallModal.close", &[]), 12.0, true, (!d.busy()).then_some(Msg::Close), p);
    let header = container(
        row![plain(title, 15.0).color(p.text_primary).wrapping(text::Wrapping::None).width(Length::Fill), close]
            .spacing(16)
            .align_y(Alignment::Center),
    )
    .padding([20.0, 24.0]);
    let rule = container(Space::new()).width(Length::Fill).height(1).style(move |_| container::Style {
        background: Some(Background::Color(p.border_subtle)),
        ..container::Style::default()
    });
    let content: Element<'a, Msg> = if d.step == Step::Review {
        container(body(d, ctx)).padding(Padding::from([20.0, 24.0])).into()
    } else {
        scrollable(container(body(d, ctx)).width(Length::Fill).padding(Padding::from([20.0, 24.0]))).into()
    };
    let glass = ctx.glass;
    let mut parts = column![header, rule];
    if let Some(note) = super::result::missing_note(d, &ctx) {
        let note = super::result::note_view(note, Msg::TurnOnProtection, ctx);
        parts = parts.push(container(note).padding(Padding { top: 16.0, ..Padding::from([0.0, 24.0]) }));
    }
    container(parts.push(content))
        .max_width(680)
        .width(Length::Fill)
        .max_height(720)
        .style(move |_| container::Style { border: Border { radius: 16.0.into(), ..glass.border }, ..glass })
        .into()
}
