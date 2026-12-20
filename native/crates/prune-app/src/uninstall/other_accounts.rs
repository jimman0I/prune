//! Reading the programs the other accounts on this PC installed for
//! themselves (3.x `OtherAccountsDialog.jsx`).
//!
//! One question, asked before anything happens: this needs administrator
//! permission and changes nothing. Afterwards, what each account gave up, and
//! the list gains its "Other accounts" rows. Nothing is mounted (their registry
//! files are copied and read), so nothing here can affect the other person's
//! next sign-in.
use iced::widget::{Space, column, container, row, scrollable};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use prune_core::i18n::{FluentValue, count};
use prune_core::programs::accounts::Profile;
use prune_core::programs::model::Program;
use prune_core::programs::other_accounts::{Refused, Scan};

use super::view::{Ctx, label, primary};
use crate::applications::widgets::{ghost, plain};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Asking,
    Scanning,
    Done,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Scan,
    Scanned(u64, Result<Scan, Refused>),
    Close,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Scan {
        generation: u64,
        profiles: Vec<Profile>,
    },
    /// What was found, for the list.
    Publish(Vec<Program>),
    Close,
}

#[derive(Debug, Clone)]
pub struct OtherAccounts {
    pub phase: Phase,
    pub scan: Option<Scan>,
    /// "Nothing was read: administrator permission wasn't given."
    pub cancelled: bool,
    pub error: Option<String>,
    pub profiles: Vec<Profile>,
    pub generation: u64,
}

impl OtherAccounts {
    pub fn new(profiles: Vec<Profile>, generation: u64) -> Self {
        OtherAccounts { phase: Phase::Asking, scan: None, cancelled: false, error: None, profiles, generation }
    }

    pub fn busy(&self) -> bool {
        self.phase == Phase::Scanning
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Scan if self.phase == Phase::Asking => {
                self.phase = Phase::Scanning;
                self.cancelled = false;
                self.error = None;
                vec![Effect::Scan { generation: self.generation, profiles: self.profiles.clone() }]
            }
            Msg::Scanned(g, result) if g == self.generation && self.phase == Phase::Scanning => match result {
                Ok(scan) => {
                    let programs = scan.programs.clone();
                    self.scan = Some(scan);
                    self.phase = Phase::Done;
                    vec![Effect::Publish(programs)]
                }
                Err(Refused::Cancelled) => {
                    self.cancelled = true;
                    self.phase = Phase::Asking;
                    vec![]
                }
                Err(Refused::Failed(e)) => {
                    self.error = Some(e);
                    self.phase = Phase::Asking;
                    vec![]
                }
            },
            Msg::Close if !self.busy() => vec![Effect::Close],
            _ => vec![],
        }
    }
}

pub fn view<'a>(d: &'a OtherAccounts, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let t = |k: &str| ctx.catalog.t(k, &[]);
    let mut c = column![].spacing(14);
    match (&d.phase, &d.scan) {
        (Phase::Done, Some(scan)) => {
            let mut list = column![].spacing(6);
            for account in &scan.accounts {
                let status = match &account.error {
                    Some(_) => label(t("otherV7.unreadable"), 11.5, p.warning),
                    None => {
                        label(ctx.catalog.t("otherV7.found", &[("n", count(account.count))]), 11.5, p.text_secondary)
                    }
                };
                list = list.push(
                    container(
                        row![plain(account.name.clone(), 12.5).color(p.text_primary).width(Length::Fill), status]
                            .spacing(16)
                            .align_y(Alignment::Center),
                    )
                    .padding([8.0, 14.0])
                    .width(Length::Fill)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(p.surface_hover)),
                        border: Border { radius: 8.0.into(), ..Border::default() },
                        ..container::Style::default()
                    }),
                );
            }
            c = c.push(list);
            c = c.push(label(
                if scan.programs.is_empty() { t("otherV7.nothingFound") } else { t("otherV7.whereToFind") },
                12.5,
                p.text_secondary,
            ));
        }
        _ => {
            c = c.push(label(t("otherV7.intro"), 13.0, p.text_secondary));
            let names = d.profiles.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", ");
            c = c.push(label(
                ctx.catalog.t("otherV7.accounts", &[("names", FluentValue::from(names))]),
                12.0,
                p.text_muted,
            ));
        }
    }
    if d.cancelled {
        c = c.push(label(t("otherV7.cancelled"), 12.0, p.text_secondary));
    }
    if let Some(e) = &d.error {
        c = c.push(label(e.clone(), 12.0, p.danger));
    }
    let done = d.phase == Phase::Done;
    let mut actions = row![Space::new().width(Length::Fill)].spacing(8).align_y(Alignment::Center);
    actions = actions.push(ghost(
        if done { t("otherV7.close") } else { t("otherV7.cancel") },
        12.5,
        false,
        (!d.busy()).then_some(Msg::Close),
        p,
    ));
    if !done {
        actions = actions.push(primary(
            if d.busy() { t("otherV7.scanning") } else { t("otherV7.scan") },
            (!d.busy()).then_some(Msg::Scan),
            p,
        ));
    }
    let glass = ctx.glass;
    container(scrollable(
        container(column![
            plain(t("otherV7.title"), 19.0).color(p.text_primary),
            Space::new().height(10),
            c,
            Space::new().height(20),
            actions,
        ])
        .padding(Padding::from(24.0))
        .width(Length::Fill),
    ))
    .max_width(520)
    .width(Length::Fill)
    .max_height(720)
    .style(move |_| container::Style { border: Border { radius: 12.0.into(), ..glass.border }, ..glass })
    .into()
}
