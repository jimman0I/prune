//! The update button of the side bar (3.x `UpdateButton.jsx`): there only while
//! the check is on and has found a newer Prune.
//!
//! A press downloads the new version, checks it and hands over to its installer,
//! which closes Prune and opens the new one. With "Install updates
//! automatically" the download starts by itself and the installer runs when
//! Prune closes. A copy no installer put here opens the download page instead.
//!
//! What it says is the row's own label, not a tooltip, and how far a download is
//! stands where the icon was, so it can be read with the side bar narrow.
use std::sync::{Arc, Mutex};

use iced::widget::{column, container, row, space, svg, text};
use iced::{Background, Border, Element, Shadow, Task, alignment, font};
use prune_core::i18n::{Catalog, FluentValue};
use prune_core::update_install::{self, Ready};
use prune_core::updates::{self, Found};

use crate::app::Message;
use crate::applications::widgets::ghost;
use crate::modal::{PANICKED, worker_or};
use crate::screen::{geist, mono};
use crate::theme::Palette;
use crate::uninstall::view::{label, primary};

/// What two lines of the row hold in any of the app's scripts.
const TWO_LINES: usize = 30;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    /// Per cent.
    Downloading(u8),
    /// The installer is starting; Prune closes.
    Installing,
    /// Downloaded and checked: waiting for a press, or for Prune to close.
    Ready,
    Failed(String),
}

#[derive(Debug, Clone)]
pub enum Msg {
    Press,
    OpenPage,
    /// The page did not open: why.
    PageOpened(Result<(), String>),
    Progress(u64, u8),
    /// `true`: install it now, as a press asked.
    Downloaded(u64, bool, Result<Arc<Ready>, String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// The number of the download, the version, and whether to install it after.
    Download(u64, String, bool),
    /// Start the installer and close Prune.
    Install,
    OpenPage(Found),
}

#[derive(Debug, Default)]
pub struct UpdateButton {
    pub found: Option<Found>,
    pub phase: Phase,
    /// An installer put this Prune here, and can replace it.
    pub installed: bool,
    pub ready: Option<Arc<Ready>>,
    /// Drops the answers of a download nobody waits for any more.
    run: u64,
}

impl UpdateButton {
    /// What the daily check found, or that it is off now.
    pub fn offer(&mut self, found: Option<Found>, by_itself: bool) -> Vec<Effect> {
        let found = found.filter(|f| f.newer);
        if self.found != found {
            self.run += 1;
            self.phase = Phase::Idle;
            self.ready = None;
            self.found = found;
        }
        let waits = matches!(self.phase, Phase::Idle | Phase::Failed(_));
        if by_itself && self.installed && waits { self.download(false) } else { Vec::new() }
    }

    fn download(&mut self, then_install: bool) -> Vec<Effect> {
        let Some(found) = &self.found else { return Vec::new() };
        self.run += 1;
        self.phase = Phase::Downloading(0);
        vec![Effect::Download(self.run, found.version(), then_install)]
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Press if !self.installed => return self.page(),
            Msg::Press => match self.phase {
                Phase::Downloading(_) | Phase::Installing => {}
                Phase::Ready => {
                    self.phase = Phase::Installing;
                    return vec![Effect::Install];
                }
                Phase::Idle | Phase::Failed(_) => return self.download(true),
            },
            Msg::OpenPage => return self.page(),
            Msg::PageOpened(Ok(())) => {}
            Msg::PageOpened(Err(why)) => self.phase = Phase::Failed(why),
            Msg::Progress(run, percent) => {
                if run == self.run
                    && let Phase::Downloading(at) = &mut self.phase
                {
                    *at = percent;
                }
            }
            Msg::Downloaded(run, ..) if run != self.run => {}
            Msg::Downloaded(_, install, Ok(ready)) => {
                self.ready = Some(ready);
                self.phase = if install { Phase::Installing } else { Phase::Ready };
                return if install { vec![Effect::Install] } else { Vec::new() };
            }
            Msg::Downloaded(_, _, Err(why)) => self.phase = Phase::Failed(why),
        }
        Vec::new()
    }

    fn page(&self) -> Vec<Effect> {
        self.found.clone().map(Effect::OpenPage).into_iter().collect()
    }

    /// The installer would not start: Prune stays open and says so.
    pub fn stuck(&mut self, why: String) {
        self.phase = Phase::Failed(why);
    }

    /// The row's words.
    pub fn word(&self, catalog: &Catalog) -> String {
        let version = self.found.as_ref().map(Found::version).unwrap_or_default();
        let of = |key: &str| catalog.t(key, &[("version", FluentValue::from(version.as_str()))]);
        match &self.phase {
            Phase::Idle => of("updateButton.updateToShort"),
            Phase::Downloading(at) => format!("{at}%"),
            Phase::Installing => catalog.t("updateButton.restarting", &[]),
            // The row has two lines. Where the longer words would lose their end
            // in them, the shorter are as true.
            Phase::Ready => Some(of("updateButton.restartToUpdateShort"))
                .filter(|word| word.chars().count() <= TWO_LINES)
                .unwrap_or_else(|| of("updateButton.updateToShort")),
            Phase::Failed(_) => catalog.t("updateButton.tryAgain", &[]),
        }
    }

    /// The same for someone who hears it, with nothing left to the picture.
    pub fn said(&self, catalog: &Catalog) -> String {
        let version = self.found.as_ref().map(Found::version).unwrap_or_default();
        let of = |key: &str| catalog.t(key, &[("version", FluentValue::from(version.as_str()))]);
        match &self.phase {
            Phase::Idle => of("updateButton.updateTo"),
            Phase::Downloading(at) => format!("{} {at}%", catalog.t("updateButton.downloadProgress", &[])),
            Phase::Installing => catalog.t("updateButton.restarting", &[]),
            Phase::Ready => of("updateButton.restartToUpdate"),
            Phase::Failed(why) => {
                format!("{}. {why} {}", of("updateButton.couldNotUpdate"), catalog.t("updateButton.tryAgain", &[]))
            }
        }
    }
}

/// The effects that are work; [`Effect::Install`] is the app's.
pub fn download(run: u64, version: String, then_install: bool) -> Task<Message> {
    let answer = move |done| Message::Update(Msg::Downloaded(run, then_install, done));
    worker_or(
        move |send| {
            let percent = |at| send(Message::Update(Msg::Progress(run, at)));
            let done =
                update_install::prepare(&version, &update_install::folder(), &update_install::over_https, &percent);
            send(answer(done.map(Arc::new)));
        },
        Some(answer(Err(PANICKED.into()))),
    )
}

pub fn open_page(found: Found) -> Task<Message> {
    worker_or(
        move |send| send(Message::Update(Msg::PageOpened(updates::open_page(&found)))),
        Some(Message::Update(Msg::PageOpened(Err(PANICKED.into())))),
    )
}

/// The update to install once Prune has closed.
static ON_QUIT: Mutex<Option<Arc<Ready>>> = Mutex::new(None);

pub fn install_on_quit(ready: Option<Arc<Ready>>) {
    *ON_QUIT.lock().unwrap_or_else(|e| e.into_inner()) = ready;
}

/// The last thing Prune does. Nobody is left to tell when it fails: the button
/// is there again at the next start.
pub fn closed() {
    if let Some(ready) = ON_QUIT.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let _ = update_install::launch(&ready, false);
    }
}

const RING: f32 = 34.0;

/// What stands in the row where the other rows have their icon.
pub fn mark<'a, M: 'a>(phase: &Phase, size: f32, p: &'static Palette) -> Element<'a, M> {
    let ink = p.accent_primary;
    let drawn = |body: String, size: f32| {
        svg(svg::Handle::from_memory(body.into_bytes()))
            .width(size)
            .height(size)
            .style(move |_, _| svg::Style { color: Some(ink) })
    };
    let Phase::Downloading(at) = phase else {
        return drawn(crate::rail::icon_svg(ARROW), size).into();
    };
    let round = 2.0 * std::f32::consts::PI * 15.0;
    let ring = drawn(
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 34 34" fill="none" stroke="currentColor" stroke-width="2"><circle cx="17" cy="17" r="15" stroke-opacity="0.22"/><circle cx="17" cy="17" r="15" stroke-linecap="round" stroke-dasharray="{} {round}" transform="rotate(-90 17 17)"/></svg>"#,
            round * f32::from(*at) / 100.0
        ),
        RING,
    );
    let number = text(at.to_string()).size(11).font(mono(font::Weight::Medium)).color(ink);
    iced::widget::stack![
        ring,
        container(number)
            .width(RING)
            .height(RING)
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center)
    ]
    .into()
}

/// The size the mark takes, wider than an icon while it is a ring.
pub fn mark_size(phase: &Phase, icon: f32) -> f32 {
    if matches!(phase, Phase::Downloading(_)) { RING } else { icon }
}

const ARROW: &str = r#"<path d="M12 3v12"/><path d="m7 10 5 5 5-5"/><path d="M5 21h14"/>"#;

pub const TROUBLE_WIDTH: f32 = 320.0;

impl UpdateButton {
    /// The panel's words for a screen reader. Its other button, Try again, is
    /// the rail's.
    pub fn access(&self, catalog: &Catalog) -> Vec<crate::access::Item<Message>> {
        use crate::access::Item;
        let Phase::Failed(why) = &self.phase else { return Vec::new() };
        let version = self.found.as_ref().map(Found::version).unwrap_or_default();
        let title = catalog.t("updateButton.couldNotUpdate", &[("version", FluentValue::from(version))]);
        let page = catalog.t("updateButton.openDownloadPage", &[]);
        vec![Item::live(format!("{title}. {why}")), Item::button(page, Some(Message::Update(Msg::OpenPage)))]
    }
}

/// Why it could not be done, beside the row, with what can be done about it.
pub fn trouble<'a>(state: &'a UpdateButton, catalog: &'a Catalog, p: &'static Palette) -> Option<Element<'a, Message>> {
    let Phase::Failed(why) = &state.phase else { return None };
    let version = state.found.as_ref().map(Found::version).unwrap_or_default();
    let title = catalog.t("updateButton.couldNotUpdate", &[("version", FluentValue::from(version.as_str()))]);
    let title = label(title, 12.5, p.text_primary).font(geist(font::Weight::Medium));
    let page =
        ghost(catalog.t("updateButton.openDownloadPage", &[]), 12.0, false, Some(Message::Update(Msg::OpenPage)), p);
    let again = primary(catalog.t("updateButton.tryAgain", &[]), Some(Message::Update(Msg::Press)), p);
    let buttons = row![again, page].spacing(8).align_y(alignment::Vertical::Center).wrap().vertical_spacing(8);
    let body = column![title, label(why.as_str(), 12.0, p.danger), space().height(6), buttons].spacing(4);
    let boxed = container(body).width(TROUBLE_WIDTH).padding(14).style(move |_| container::Style {
        background: Some(Background::Color(p.bg_panel)),
        border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
        shadow: Shadow::default(),
        ..container::Style::default()
    });
    Some(iced::widget::opaque(boxed))
}
