//! The question in front of the free-space wipe (3.x `WipeFreeSpaceDialog.jsx`).
//!
//! It loses nothing; what it costs is hours of writing and, on an SSD, wear. So
//! those are on screen with real numbers, from a one-second write test. It is
//! asked every time, and nothing runs from here: yes only adds the wipe to the
//! next Clean, which asks again.
use iced::widget::{Column, column};
use iced::{Element, font};
use prune_core::clean::actions::wipe::WipeEstimate;
use prune_core::clean::guards::{normalize_passes, normalize_wipe_drive};
use prune_core::clean::local_drives::FixedDrive;
use prune_core::i18n::{FluentValue, count};
use prune_core::programs::view::format_bytes;
use prune_core::settings::Settings;

use super::parts;
use crate::applications::widgets::ghost;
use crate::screen::mono;
use crate::uninstall::view::{Ctx, danger, label};

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    /// The fixed disks, and the one the person's profile is on.
    Drives(u64, Vec<FixedDrive>, String),
    /// A write test's answer, tagged with the dialog and the question.
    Measured(u64, u64, Result<WipeEstimate, String>),
    Drive(String),
    Passes(u32),
    Confirm,
    Cancel,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    LoadDrives {
        generation: u64,
    },
    Measure {
        generation: u64,
        ask: u64,
        drive: Option<String>,
        passes: u32,
    },
    /// Keep the choice, then tick the rule. No drive is the profile's own.
    Add {
        drive: Option<String>,
        passes: u32,
    },
    Cancel,
}

#[derive(Debug, Clone)]
pub struct Wipe {
    pub generation: u64,
    pub drives: Vec<FixedDrive>,
    pub profile: Option<String>,
    saved: Option<String>,
    chosen: Option<String>,
    pub passes: u32,
    pub estimate: Option<WipeEstimate>,
    pub error: Option<String>,
    /// Counts the write tests: only the last one asked for is believed.
    ask: u64,
}

impl Wipe {
    pub fn new(settings: &Settings, generation: u64) -> (Wipe, Vec<Effect>) {
        let wipe = Wipe {
            generation,
            drives: Vec::new(),
            profile: None,
            saved: normalize_wipe_drive(settings.rest.get("wipeDrive")),
            chosen: None,
            passes: normalize_passes(settings.rest.get("wipePasses")),
            estimate: None,
            error: None,
            ask: 0,
        };
        (wipe, vec![Effect::LoadDrives { generation }])
    }

    pub fn selected(&self) -> Option<&str> {
        self.chosen.as_deref().or(self.saved.as_deref()).or(self.profile.as_deref())
    }

    fn measure(&mut self) -> Vec<Effect> {
        self.ask += 1;
        self.estimate = None;
        self.error = None;
        let drive = self.selected().map(str::to_owned);
        vec![Effect::Measure { generation: self.generation, ask: self.ask, drive, passes: self.passes }]
    }

    /// Adding it would be wiping blind: the write test failed, or a drive was
    /// just picked and is not measured yet.
    pub fn blocked(&self) -> bool {
        self.error.is_some() || (self.chosen.is_some() && self.estimate.is_none())
    }

    pub fn total_bytes(&self) -> u64 {
        self.estimate.as_ref().map_or(0, |e| e.bytes_to_write * u64::from(self.passes))
    }

    /// The time for the passes chosen now, from one pass's worth: the drive has
    /// not become faster or slower.
    pub fn hours_minutes(&self) -> Option<(usize, usize)> {
        let e = self.estimate.as_ref().filter(|_| self.total_bytes() > 0)?;
        let seconds = (e.seconds as f64 / f64::from(e.passes.max(1)) * f64::from(self.passes)).ceil();
        let minutes = ((seconds / 60.0).round() as usize).max(1);
        Some((minutes / 60, minutes % 60))
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Drives(g, drives, profile) if g == self.generation => {
                self.drives = drives;
                self.profile = Some(profile).filter(|p| !p.is_empty());
                self.measure()
            }
            Msg::Measured(g, ask, answer) if g == self.generation && ask == self.ask => {
                match answer {
                    Ok(e) => self.estimate = Some(e),
                    Err(why) => self.error = Some(why),
                }
                vec![]
            }
            Msg::Drive(drive) => {
                let same = self.selected() == Some(drive.as_str());
                self.chosen = Some(drive);
                if same { vec![] } else { self.measure() }
            }
            Msg::Passes(n) => {
                self.passes = n;
                vec![]
            }
            Msg::Confirm if !self.blocked() => {
                let drive = self.selected().filter(|d| Some(*d) != self.profile.as_deref()).map(str::to_owned);
                vec![Effect::Add { drive, passes: self.passes }]
            }
            Msg::Cancel => vec![Effect::Cancel],
            _ => vec![],
        }
    }
}

/// What the write test says, line by line.
pub fn facts(w: &Wipe, c: &Ctx) -> Vec<String> {
    let size = |bytes: u64| FluentValue::from(format_bytes(Some(bytes), c.units));
    let Some(e) = &w.estimate else {
        return vec![match &w.error {
            Some(why) => c.catalog.t("deepClean.wipe.estimateFailed", &[("error", FluentValue::from(why.as_str()))]),
            None => c.catalog.t("deepClean.wipe.measuring", &[]),
        }];
    };
    let mut out = vec![
        c.catalog.t("deepClean.wipe.driveLine", &[("drive", FluentValue::from(e.drive.as_str()))]),
        c.catalog.t("deepClean.wipe.writeLine", &[("size", size(w.total_bytes()))]),
    ];
    if let Some((hours, minutes)) = w.hours_minutes() {
        let took = c.catalog.t("deepClean.wipe.duration", &[("hours", count(hours)), ("minutes", count(minutes))]);
        let speed = format!("{}/s", format_bytes(Some(e.bytes_per_second), c.units));
        let args = [("duration", FluentValue::from(took)), ("speed", FluentValue::from(speed))];
        out.push(c.catalog.t("deepClean.wipe.timeLine", &args));
    }
    out.push(c.catalog.t("deepClean.wipe.reserveLine", &[("size", size(e.reserve_bytes))]));
    out
}

pub(super) fn drive_words(d: &FixedDrive, c: &Ctx) -> String {
    let size = |bytes: u64| FluentValue::from(format_bytes(Some(bytes), c.units));
    let name = if d.label.is_empty() { d.drive.clone() } else { format!("{} ({})", d.drive, d.label) };
    let args = [("a", FluentValue::from(name)), ("b", size(d.free_bytes)), ("c", size(d.total_bytes))];
    c.catalog.t("deepCleanV3.wipe.driveOption", &args)
}

pub fn view<'a>(w: &'a Wipe, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let mut body = column![
        parts::title(t("deepClean.wipe.title"), p),
        label(t("deepCleanV3.wipe.body"), 13.0, p.text_secondary),
        // The line most likely to change the decision, so it stands apart.
        label(t("deepClean.wipe.ssdWarning"), 13.0, p.warning),
    ]
    .spacing(12);
    if w.drives.len() > 1 {
        let drives = w.drives.iter().map(|d| {
            let words = label(drive_words(d, &c), 12.5, p.text_primary).font(mono(font::Weight::Normal));
            parts::radio(w.selected() == Some(d.drive.as_str()), words, Some(Msg::Drive(d.drive.clone())), p)
        });
        body = body.push(Column::with_children(drives).spacing(2));
    }
    body = body.push(Column::with_children(parts::passes(w.passes, t, |n| Some(Msg::Passes(n)), p)).spacing(2));
    let lines = facts(w, &c);
    let last = lines.len() - 1;
    let lines = lines.into_iter().enumerate().map(|(i, words)| {
        let ink = match (&w.estimate, &w.error) {
            (Some(_), _) if i == last => p.text_secondary,
            (Some(_), _) => p.text_primary,
            (None, Some(_)) => p.danger,
            (None, None) => p.text_muted,
        };
        let line = label(words, 12.5, ink);
        if w.estimate.is_some() && i == 0 { line.font(mono(font::Weight::Normal)).into() } else { line.into() }
    });
    body = body.push(Column::with_children(lines).spacing(4));
    body = body.push(label(t("deepClean.wipe.stopNote"), 12.5, p.text_muted));
    let add = (!w.blocked()).then_some(Msg::Confirm);
    body = body.push(parts::ends(vec![
        ghost(t("deepClean.wipe.cancel"), 12.5, true, Some(Msg::Cancel), p),
        danger(t("deepClean.wipe.confirm"), 12.5, [9.0, 17.0], add, p),
    ]));
    parts::sheet(parts::scroll(iced::widget::container(body).padding(24), p), 460.0, 720.0, c.glass)
}
