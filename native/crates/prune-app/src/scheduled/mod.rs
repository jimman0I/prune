//! The Scheduled clean module: once a week, the temporary files and nothing
//! else, and a notification that says what was cleared. Off until the person
//! turns it on. It shares the one schedule Settings has, so turning it on says
//! when it replaces one set there.
pub mod access;
pub mod page;

use prune_core::i18n::Catalog;
use prune_core::programs::view::format_bytes;
use prune_core::settings::SizeUnits;
use serde_json::{Map, Value, json};

/// Sunday at noon: a time a PC is likely to be on.
const HOUR: u64 = 12;

#[derive(Debug, Clone)]
pub enum Msg {
    Turn(bool),
    /// The day of the week, Sunday first.
    Day(u8),
}

#[derive(Debug, Clone)]
pub enum Effect {
    /// The schedule to keep from now on.
    Automation(Value),
}

#[derive(Debug, Default)]
pub struct Scheduled {
    /// The schedule as the settings have it.
    automation: Map<String, Value>,
}

impl Scheduled {
    /// What a look at it from More features shows.
    pub fn preview() -> Scheduled {
        let mut out = Scheduled::default();
        out.follow(Some(&json!({ "enabled": true, "task": "safe", "frequency": "weekly", "weekday": 0 })));
        out
    }

    pub fn follow(&mut self, automation: Option<&Value>) {
        self.automation = automation.and_then(Value::as_object).cloned().unwrap_or_default();
    }

    fn enabled(&self) -> bool {
        self.automation.get("enabled") == Some(&Value::Bool(true))
    }

    fn safe(&self) -> bool {
        self.automation.get("task").and_then(Value::as_str) == Some("safe")
    }

    /// Whether this module's run is on.
    pub fn on(&self) -> bool {
        self.enabled() && self.safe()
    }

    /// Whether Settings has a schedule of its own, which turning this on replaces.
    pub fn other(&self) -> bool {
        self.enabled() && !self.safe()
    }

    pub fn weekday(&self) -> u8 {
        self.automation.get("weekday").and_then(Value::as_u64).map_or(0, |d| d.min(6) as u8)
    }

    /// What came of the last run of this kind.
    pub fn last(&self) -> Option<&Value> {
        self.automation.get("lastResult").filter(|r| r["task"] == "safe")
    }

    pub fn schedule(&self) -> Value {
        Value::Object(self.automation.clone())
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        let mut next = self.automation.clone();
        match msg {
            Msg::Turn(true) => {
                next.insert("enabled".into(), true.into());
                next.insert("task".into(), "safe".into());
                next.insert("frequency".into(), "weekly".into());
                next.insert("weekday".into(), self.weekday().into());
                next.insert("hour".into(), HOUR.into());
                next.insert("minute".into(), 0.into());
            }
            Msg::Turn(false) => {
                next.insert("enabled".into(), false.into());
            }
            Msg::Day(day) => {
                next.insert("weekday".into(), day.min(6).into());
            }
        }
        self.automation = next;
        vec![Effect::Automation(self.schedule())]
    }
}

/// The notification for a run: `(title, body)`. None when nothing was cleared,
/// when it failed and for any other kind of run.
pub fn notice(result: &Value, c: &Catalog, units: SizeUnits) -> Option<(String, String)> {
    if result["task"] != "safe" || result["ok"] != true {
        return None;
    }
    let bytes = |key: &str| result[key].as_u64().unwrap_or(0);
    let cleared = bytes("freedBytes").saturating_add(bytes("movedBytes"));
    if cleared == 0 {
        return None;
    }
    let size = format_bytes(Some(cleared), units);
    let body = c.t("scheduledClean.toastBody", &[("size", size.into())]);
    Some((c.t("scheduledClean.toastTitle", &[]), body))
}
