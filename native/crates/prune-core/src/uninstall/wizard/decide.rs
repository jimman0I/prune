//! The decider (3.x `wizardAutomation.js`'s `decide`): given what the
//! uninstaller's windows show, what to do. Pure. It presses only what
//! plainly means "go on", and hands the wizard back for anything that is
//! the person's to answer: a wrong "Yes" to "remove your saved data too?"
//! cannot be undone.
use std::collections::HashMap;

use serde::Serialize;

/// Pressed, in this order of preference when several are on screen. Exact
/// labels after normalising: "Next >" and "&Next" are "next".
pub const GO: [&str; 14] = [
    "finish",
    "uninstall",
    "uninstall now",
    "remove",
    "remove now",
    "delete",
    "yes",
    "yes, uninstall",
    "yes, remove",
    "next",
    "continue",
    "ok",
    "close",
    "done",
];
/// Never pressed. Their presence alone is not a reason to stop: every
/// wizard page has a Cancel.
pub const STOP: [&str; 15] = [
    "cancel",
    "back",
    "no",
    "abort",
    "decline",
    "repair",
    "modify",
    "change",
    "restart now",
    "reboot now",
    "restart",
    "reboot",
    "keep",
    "retry",
    "ignore",
];
/// Neither: they change nothing about the uninstall.
pub const NEUTRAL: [&str; 9] =
    ["show details", "details", "hide details", "browse", "help", "about", "more info", "more information", "view log"];
/// Standard dialog control IDs, the same in every language, trusted only
/// in a classic dialog (`#32770`): IDOK 1, IDYES 6; IDCANCEL 2, IDABORT 3,
/// IDRETRY 4, IDIGNORE 5, IDNO 7.
pub const GO_IDS: [&str; 2] = ["1", "6"];
pub const STOP_IDS: [&str; 5] = ["2", "3", "4", "5", "7"];

/// Text that means the question is about the person's own things (3.x's
/// `PERSONAL` expression, one phrase per alternative).
pub const PERSONAL: [&str; 27] = [
    "settings",
    "browsing data",
    "preferences",
    "user data",
    "personal",
    "saved",
    "profile",
    "profiles",
    "configuration",
    "keep your",
    "keep my",
    "keep the",
    "your files",
    "your data",
    "your documents",
    "your projects",
    "your library",
    "bookmarks",
    "history",
    "licence key",
    "license key",
    "serial",
    "feedback",
    "survey",
    "tell us",
    "reason",
    "why are you",
];
pub const RESTART: [&str; 2] = ["restart", "reboot"];
/// Matched at a word start only, as 3.x's expression did; "no" is the one
/// with an end boundary too.
pub const RESTART_LATER: [&str; 6] = ["later", "manually", "don't", "dont", "do not", "not now"];
/// Ticked boxes worth unticking: they open things or start things. "run "
/// and "start " keep 3.x's trailing space (a word must follow).
pub const SIDE_EFFECT: [&str; 12] = [
    "visit",
    "open",
    "website",
    "web site",
    "launch",
    "run ",
    "start ",
    "show readme",
    "show the readme",
    "view readme",
    "view the readme",
    "send",
];
pub const REMOVE_OPTION: [&str; 2] = ["remove", "uninstall"];

pub const MAX_PRESSES: u32 = 30;
pub const MAX_REPEATS: u32 = 3;

fn is_word(c: Option<char>) -> bool {
    c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// `\b<phrase>` (and `\b` after it when `end`), case-insensitive, with
/// JavaScript's ASCII idea of a word character.
fn has_phrase(text: &str, phrase: &str, end: bool) -> bool {
    let lower = text.to_lowercase();
    lower.match_indices(phrase).any(|(i, m)| {
        let before = lower[..i].chars().next_back();
        let after = lower[i + m.len()..].chars().next();
        let first = phrase.chars().next();
        let last = phrase.chars().next_back();
        is_word(first) != is_word(before) && (!end || is_word(last) != is_word(after))
    })
}

fn any_phrase(text: &str, phrases: &[&str]) -> bool {
    phrases.iter().any(|p| has_phrase(text, p, true))
}

fn restart_later(text: &str) -> bool {
    RESTART_LATER.iter().any(|p| has_phrase(text, p, false)) || has_phrase(text, "no", true)
}

/// `&Next >` → `next`: accelerator marks, arrows and ellipses gone, a
/// trailing colon dropped, spaces collapsed, lower-cased.
pub fn normalize_label(name: &str) -> String {
    let mut out = strip_accelerators(name);
    out = out.replace(['<', '>', '…'], " ").replace("...", " ");
    let out = out.trim_end_matches(':');
    out.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// For showing: accelerator marks and arrows removed, the window's own
/// capitalisation kept.
pub fn display_label(name: &str) -> String {
    strip_accelerators(name).replace(['<', '>'], " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `&` goes unless another `&` follows it (`&&` is a literal ampersand).
fn strip_accelerators(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    chars.iter().enumerate().filter(|(i, c)| **c != '&' || chars.get(i + 1) == Some(&'&')).map(|(_, c)| *c).collect()
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Button {
    pub id: String,
    pub name: String,
    /// The dialog control ID, as text.
    pub automation_id: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Choice {
    pub id: String,
    pub name: String,
    pub checked: bool,
    pub enabled: bool,
}

/// One top-level window of the uninstaller's process tree.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Window {
    pub hwnd: isize,
    pub title: String,
    pub class_name: String,
    pub enabled: bool,
    /// Owned by a process above Prune's integrity level: its buttons
    /// cannot be pressed from here.
    pub cannot_control: bool,
    pub texts: Vec<String>,
    pub buttons: Vec<Button>,
    pub radios: Vec<Choice>,
    pub checkboxes: Vec<Choice>,
    pub edits: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Snapshot {
    pub windows: Vec<Window>,
}

/// "go", "stop", "neutral" or "unknown".
pub fn classify_button(button: &Button, dialog_class: &str) -> &'static str {
    let label = normalize_label(&button.name);
    if STOP.contains(&label.as_str()) {
        return "stop";
    }
    if GO.contains(&label.as_str()) {
        return "go";
    }
    if NEUTRAL.contains(&label.as_str()) {
        return "neutral";
    }
    if dialog_class == "#32770" {
        if GO_IDS.contains(&button.automation_id.as_str()) {
            return "go";
        }
        if STOP_IDS.contains(&button.automation_id.as_str()) {
            return "stop";
        }
    }
    "unknown"
}

/// Why the wizard was handed back to the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Handover {
    Personal,
    Typing,
    UnknownButton,
    UnknownChoice,
    Loop,
    Elevated,
    TooMany,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Wait,
    Invoke { id: String, label: String, window: String },
    Select { id: String, label: String, window: String },
    Toggle { id: String, label: String, window: String },
    Handover { reason: Handover, window: String, hwnd: isize },
}

/// What has been pressed so far, and how often each page was seen.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct State {
    pub presses: u32,
    pub seen: HashMap<String, u32>,
}

fn footprint(w: &Window) -> String {
    let mut parts = vec![w.title.clone()];
    parts.extend(w.texts.iter().cloned());
    parts.extend(w.buttons.iter().map(|b| format!("{}:{}", b.name, b.enabled)));
    parts.join("|")
}

/// The window to work on: an enabled one with something to press. A wizard
/// behind a popup is disabled while the popup is up, so the popup wins.
fn pick_window(windows: &[Window]) -> Option<&Window> {
    windows.iter().filter(|w| w.enabled).find(|w| w.buttons.iter().any(|b| b.enabled))
}

/// One step: the action, and the next state.
pub fn decide(snapshot: &Snapshot, state: &State) -> (Action, State) {
    let Some(window) = pick_window(&snapshot.windows) else { return (Action::Wait, state.clone()) };
    let title = window.title.clone();
    let hand = |reason| (Action::Handover { reason, window: title.clone(), hwnd: window.hwnd }, state.clone());
    if window.cannot_control {
        return hand(Handover::Elevated);
    }

    let kinds: Vec<(&Button, &str)> = window
        .buttons
        .iter()
        .filter(|b| b.enabled)
        .map(|b| (b, classify_button(b, &window.class_name)))
        .filter(|(_, k)| *k != "neutral")
        .collect();
    let go: Vec<&Button> = kinds.iter().filter(|(_, k)| *k == "go").map(|(b, _)| *b).collect();
    // Only Cancel left to press: a progress page, whatever its text says.
    let only_cancel = kinds.iter().all(|(b, _)| normalize_label(&b.name) == "cancel" || b.automation_id == "2");
    if go.is_empty() && only_cancel {
        return (Action::Wait, state.clone());
    }

    let mut words = vec![window.title.clone()];
    words.extend(window.texts.iter().cloned());
    words.extend(window.checkboxes.iter().map(|c| c.name.clone()));
    words.extend(window.radios.iter().map(|r| r.name.clone()));
    if any_phrase(&words.join(" \n "), &PERSONAL) {
        return hand(Handover::Personal);
    }
    if window.edits > 0 {
        return hand(Handover::Typing);
    }

    // Boxes first: a ticked "restart now" or "open the website" is unticked
    // before the button that would act on it is pressed.
    for b in &window.checkboxes {
        if b.checked
            && b.enabled
            && (any_phrase(&b.name, &RESTART) || SIDE_EFFECT.iter().any(|p| has_phrase(&b.name, p, true)))
        {
            return (Action::Toggle { id: b.id.clone(), label: b.name.clone(), window: title }, state.clone());
        }
    }

    let radios: Vec<&Choice> = window.radios.iter().filter(|r| r.enabled).collect();
    if !radios.is_empty() {
        let pick = if radios.iter().any(|r| any_phrase(&r.name, &RESTART)) {
            radios.iter().find(|r| restart_later(&r.name))
        } else {
            radios.iter().find(|r| any_phrase(&r.name, &REMOVE_OPTION))
        };
        match pick {
            None => return hand(Handover::UnknownChoice),
            Some(r) if !r.checked => {
                return (Action::Select { id: r.id.clone(), label: r.name.clone(), window: title }, state.clone());
            }
            Some(_) => {}
        }
    }

    let unknown = kinds.iter().any(|(_, k)| *k == "unknown");
    if go.is_empty() {
        // Retry/Ignore, a No on its own, a name Prune does not know.
        return hand(if unknown { Handover::UnknownButton } else { Handover::UnknownChoice });
    }
    if unknown {
        return hand(Handover::UnknownButton);
    }

    let rank = |b: &Button| {
        let label = normalize_label(&b.name);
        let fallback = if b.automation_id == "6" { "yes" } else { "next" };
        GO.iter().position(|g| *g == label).or_else(|| GO.iter().position(|g| *g == fallback)).unwrap_or(GO.len())
    };
    let Some(choice) = go.iter().min_by_key(|b| rank(b)) else { return (Action::Wait, state.clone()) };

    let print = footprint(window);
    let count = state.seen.get(&print).copied().unwrap_or(0) + 1;
    if count > MAX_REPEATS {
        return hand(Handover::Loop);
    }
    if state.presses >= MAX_PRESSES {
        return hand(Handover::TooMany);
    }
    let mut next = state.clone();
    next.presses += 1;
    next.seen.insert(print, count);
    (Action::Invoke { id: choice.id.clone(), label: display_label(&choice.name), window: title }, next)
}
