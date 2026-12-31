//! Toasts (3.x `toastQueue.js` + `ToastHost.jsx`): short notices at the
//! bottom right, newest at the bottom, each going away on its own.
//!
//! Times are milliseconds handed in by the caller, so the rules are tested
//! without a clock. Nothing ticks while no toast is shown: the app asks
//! `next_wake` and schedules one wake-up for it (the thread-pool runtime has
//! no timer subscription, and a frame clock would redraw at display rate).
use std::time::Duration;

use iced::widget::{Space, button, column, container, mouse_area, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};

use crate::applications::widgets::{label, mono_label, plain};
use crate::theme::Palette;

pub const MAX_TOASTS: usize = 4;
pub const DEFAULT_TTL: u64 = 5000;
/// Long enough to reach an Undo: three times the default.
pub const UNDO_TTL: u64 = 15000;
pub const WARNING_TTL: u64 = 12000;
pub const ERROR_TTL: u64 = 20000;
/// The same words twice within this are one toast, counted.
pub const DEDUPE_WINDOW: u64 = 8000;
/// A new card ignores the pointer this long, so a click meant for what was
/// under it does not land on the card (or its Undo) as it arrives.
pub const ARM: Duration = Duration::from_millis(350);

pub const WIDTH: f32 = 330.0;
pub const BOTTOM: f32 = 88.0;
pub const RIGHT: f32 = 24.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Info,
    Success,
    Warning,
    Danger,
}

/// The one thing that can be done about a toast within its life.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToastAction {
    /// Bring these Quarantine batches back.
    Undo(Vec<String>),
    /// Show this program in the list again (it was just hidden).
    Unhide(String),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NewToast {
    pub message: String,
    pub detail: Option<String>,
    /// The paths behind a count ("Skipped 3 locked files": which ones).
    pub paths: Vec<String>,
    pub tone: Tone,
    /// Milliseconds; `Some(0)` stays until dismissed.
    pub ttl: Option<u64>,
    /// The button's word and what it does.
    pub action: Option<(String, ToastAction)>,
}

impl NewToast {
    pub fn new(message: impl Into<String>) -> Self {
        NewToast { message: message.into(), ..NewToast::default() }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Toast {
    pub id: String,
    pub message: String,
    pub detail: Option<String>,
    pub paths: Vec<String>,
    pub tone: Tone,
    pub ttl: u64,
    pub created_at: u64,
    /// When the card first appeared: a repeat refreshes `created_at`, not this.
    pub shown_at: u64,
    pub count: u32,
    pub paused_at: Option<u64>,
    pub action: Option<(String, ToastAction)>,
    hovered: bool,
    focused: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Toasts {
    list: Vec<Toast>,
    sequence: u64,
    /// Reduced motion: cards are armed at once.
    pub reduced: bool,
}

fn tone_ttl(tone: Tone) -> u64 {
    match tone {
        Tone::Warning => WARNING_TTL,
        Tone::Danger => ERROR_TTL,
        _ => DEFAULT_TTL,
    }
}

impl Toasts {
    pub fn with_reduced_motion(reduced: bool) -> Self {
        Toasts { reduced, ..Toasts::default() }
    }

    pub fn set_reduced_motion(&mut self, reduced: bool) {
        self.reduced = reduced;
    }

    /// Newest first.
    pub fn list(&self) -> &[Toast] {
        &self.list
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn add(&mut self, toast: NewToast, now: u64) {
        if toast.message.is_empty() {
            return;
        }
        let ttl =
            toast.ttl.unwrap_or_else(|| tone_ttl(toast.tone).max(if toast.action.is_some() { UNDO_TTL } else { 0 }));
        // The same words in the same tone, recently: counted, not stacked. A
        // toast with an action is its own thing (each Undo is for its own move).
        let same = |t: &Toast| {
            toast.action.is_none() && t.action.is_none() && t.message == toast.message && t.tone == toast.tone
        };
        if let Some(at) = self.list.iter().position(|t| same(t) && now.saturating_sub(t.created_at) < DEDUPE_WINDOW) {
            let mut held = self.list.remove(at);
            held.count += 1;
            held.created_at = now;
            if held.paused_at.is_some() {
                held.paused_at = Some(now);
            }
            self.list.insert(0, held);
            return;
        }
        self.sequence += 1;
        self.list.insert(
            0,
            Toast {
                id: format!("t{}", self.sequence),
                message: toast.message,
                detail: toast.detail,
                paths: toast.paths,
                tone: toast.tone,
                ttl,
                created_at: now,
                shown_at: now,
                count: 1,
                paused_at: None,
                action: toast.action,
                hovered: false,
                focused: false,
            },
        );
        self.list.truncate(MAX_TOASTS);
    }

    /// Drops what has lived its life; whether anything went.
    pub fn expire(&mut self, now: u64) -> bool {
        let before = self.list.len();
        self.list.retain(|t| t.paused_at.is_some() || t.ttl == 0 || now.saturating_sub(t.created_at) < t.ttl);
        self.list.len() != before
    }

    pub fn dismiss(&mut self, id: &str) -> bool {
        let before = self.list.len();
        self.list.retain(|t| t.id != id);
        self.list.len() != before
    }

    /// Holds it; the first pause moment is kept (hover, then focus, does not
    /// restart the clock).
    pub fn pause(&mut self, id: &str, now: u64) -> bool {
        match self.list.iter_mut().find(|t| t.id == id) {
            Some(t) if t.paused_at.is_none() => {
                t.paused_at = Some(now);
                true
            }
            _ => false,
        }
    }

    /// Lets it go; the time it was held does not count against it.
    pub fn resume(&mut self, id: &str, now: u64) -> bool {
        match self.list.iter_mut().find(|t| t.id == id) {
            Some(t) if t.paused_at.is_some() => {
                let held = now.saturating_sub(t.paused_at.take().unwrap_or(now));
                t.created_at += held;
                true
            }
            _ => false,
        }
    }

    fn sync(&mut self, id: &str, now: u64) {
        let Some(t) = self.list.iter().find(|t| t.id == id) else { return };
        if t.hovered || t.focused {
            self.pause(id, now);
        } else {
            self.resume(id, now);
        }
    }

    /// The pointer moved over the card (`true`) or left it.
    pub fn hover(&mut self, id: &str, on: bool, now: u64) {
        if let Some(t) = self.list.iter_mut().find(|t| t.id == id) {
            t.hovered = on;
        }
        self.sync(id, now);
    }

    /// Keyboard focus entered a control in the card (`true`) or left it.
    pub fn focus(&mut self, id: &str, on: bool, now: u64) {
        if let Some(t) = self.list.iter_mut().find(|t| t.id == id) {
            t.focused = on;
        }
        self.sync(id, now);
    }

    pub fn is_armed(&self, id: &str, now: u64, reduced: bool) -> bool {
        reduced || self.list.iter().any(|t| t.id == id && now.saturating_sub(t.shown_at) >= ARM.as_millis() as u64)
    }

    /// The action button: the toast goes first, then its action is
    /// answered, so a second press cannot fire it again.
    pub fn press(&mut self, id: &str, now: u64) -> Option<ToastAction> {
        if !self.is_armed(id, now, self.reduced) {
            return None;
        }
        let at = self.list.iter().position(|t| t.id == id)?;
        self.list.remove(at).action.map(|(_, act)| act)
    }

    /// How long until something changes on its own (a card arms or a toast
    /// expires); `None` when nothing will.
    pub fn next_wake(&self, now: u64) -> Option<Duration> {
        let arm = ARM.as_millis() as u64;
        self.list
            .iter()
            .flat_map(|t| {
                let arming = (!self.reduced && now < t.shown_at + arm).then(|| t.shown_at + arm - now);
                let expiry = (t.paused_at.is_none() && t.ttl > 0).then(|| (t.created_at + t.ttl).saturating_sub(now));
                [arming, expiry]
            })
            .flatten()
            .min()
            .map(Duration::from_millis)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Hover(String, bool),
    Dismiss(String),
    Press(String),
    /// A scheduled wake-up: expire what is due, redraw what armed.
    Wake,
}

const ACCENT_WIDTH: f32 = 3.0;
const CLOSE_WIDTH: f32 = 24.0;
const GAP: f32 = 12.0;
const SIDE: f32 = 16.0;
/// What the card leaves its words: all but the padding, the bar, the close button and the gaps.
const WORDS: f32 = WIDTH - 2.0 * SIDE - ACCENT_WIDTH - CLOSE_WIDTH - 2.0 * GAP;

fn accent(tone: Tone, p: &Palette) -> (Color, Color) {
    match tone {
        Tone::Success => (p.success, p.success_soft),
        Tone::Danger => (p.danger, p.danger_soft),
        Tone::Warning => (p.warning, p.warning_soft),
        Tone::Info => (p.text_secondary, p.surface_hover),
    }
}

/// One card: the tone's bar, the words (and a ×N count), the detail, the
/// action, the paths, and a close button.
fn card<'a>(t: &'a Toast, armed: bool, p: &'static Palette, glass: container::Style) -> Element<'a, Msg> {
    let (bar, edge) = accent(t.tone, p);
    // The helper's one-line default is right for a table row and wrong here: a long
    // message (the refusal for a dropped file, "copied the extension's address") must wrap
    // inside the card, not run off the window.
    let message = plain(t.message.as_str(), 12.5).color(p.text_primary).wrapping(text::Wrapping::Word);
    let mut words = row![message].spacing(6).align_y(Alignment::End);
    if t.count > 1 {
        words = words.push(mono_label(format!("\u{00D7}{}", t.count), 11.0, p.text_muted));
    }
    let mut body = column![words].spacing(4).width(Length::Fill);
    if let Some(detail) = &t.detail {
        body = body.push(label(detail.as_str(), 11.5, p.text_secondary).wrapping(text::Wrapping::Word));
    }
    if let Some((word, _)) = &t.action {
        let press = armed.then(|| Msg::Press(t.id.clone()));
        body = body.push(
            container(crate::applications::widgets::ghost(word.as_str(), 12.0, true, press, p))
                .padding(Padding::ZERO.top(4)),
        );
    }
    for path in &t.paths {
        // One line each, cut in the middle: iced lets a longer line run out of the card.
        let fits = crate::measure::fit_middle(path, WORDS, 11.0, true);
        body = body.push(mono_label(fits, 11.0, p.text_muted).wrapping(text::Wrapping::None));
    }
    let close = button(crate::applications::widgets::icon(CLOSE, 11.0, p.text_muted))
        .width(CLOSE_WIDTH)
        .height(CLOSE_WIDTH)
        .padding(6.5)
        .on_press_maybe(armed.then(|| Msg::Dismiss(t.id.clone())))
        .style(move |_, status| button::Style {
            background: matches!(status, button::Status::Hovered | button::Status::Pressed)
                .then_some(Background::Color(p.surface_hover)),
            border: Border { radius: 6.0.into(), ..Border::default() },
            ..button::Style::default()
        });
    let stripe = container(Space::new()).width(ACCENT_WIDTH).height(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(bar)),
        border: Border { radius: 2.0.into(), ..Border::default() },
        ..container::Style::default()
    });
    let content = row![stripe, body, close].spacing(GAP).height(Length::Shrink);
    let panel = container(content)
        .width(WIDTH)
        .padding([12.0, SIDE])
        .style(move |_| container::Style { border: Border { color: edge, ..glass.border }, ..glass });
    let id = t.id.clone();
    let out = t.id.clone();
    mouse_area(panel).on_move(move |_| Msg::Hover(id.clone(), true)).on_exit(Msg::Hover(out, false)).into()
}

const CLOSE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.6" stroke-linecap="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>"##;

/// The stack, placed 88 px above the bottom and 24 px from the right
/// (above the action bars pinned to a screen's bottom), newest at the
/// bottom. Clicks pass through the empty space around the cards.
pub fn view<'a>(toasts: &'a Toasts, now: u64, p: &'static Palette, glass: container::Style) -> Element<'a, Msg> {
    let cards = toasts.list.iter().rev().map(|t| card(t, toasts.is_armed(&t.id, now, toasts.reduced), p, glass));
    container(column(cards).spacing(10).align_x(Alignment::End))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::End)
        .align_y(Alignment::End)
        .padding(Padding::ZERO.bottom(BOTTOM).right(RIGHT))
        .into()
}

/// The same for a screen reader, newest first: each is read out as it comes, and
/// its button and its close can be reached.
pub fn access(toasts: &Toasts, dismiss: &str) -> Vec<crate::access::Item<Msg>> {
    use crate::access::Item;
    let one = |t: &Toast| {
        let times = (t.count > 1).then(|| format!("\u{00D7}{}", t.count));
        let words = [Some(t.message.clone()), times, t.detail.clone()].into_iter().flatten();
        let mut has = vec![Item::live(words.chain(t.paths.iter().cloned()).collect::<Vec<_>>().join(" "))];
        if let Some((word, _)) = &t.action {
            has.push(Item::button(word.clone(), Some(Msg::Press(t.id.clone()))).about(t.message.clone()));
        }
        has.push(Item::button(dismiss, Some(Msg::Dismiss(t.id.clone()))).about(t.message.clone()));
        Item::group("", has).keyed(t.id.clone())
    };
    toasts.list.iter().map(one).collect()
}
