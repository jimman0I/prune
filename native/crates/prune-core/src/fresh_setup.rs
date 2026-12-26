//! Fresh PC setup: a short list of Windows settings, each a value or a few in
//! the person's own registry hive with what was there noted first, and the
//! preinstalled apps people most often remove. Nothing is chosen for anyone.
use serde::{Deserialize, Serialize};

use crate::game_analyzer::tweaks::{Change, Data, Want, current, put};

const EXPLORER: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced";
const DELIVERY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager";

/// One tick box: its id, which also names its words, and what it sets.
pub struct Tweak {
    pub id: &'static str,
    values: &'static [(&'static str, &'static str, u32)],
}

pub const TWEAKS: [Tweak; 8] = [
    Tweak { id: "extensions", values: &[(EXPLORER, "HideFileExt", 0)] },
    Tweak { id: "hidden", values: &[(EXPLORER, "Hidden", 1)] },
    Tweak { id: "thisPc", values: &[(EXPLORER, "LaunchTo", 1)] },
    Tweak { id: "taskView", values: &[(EXPLORER, "ShowTaskViewButton", 0)] },
    Tweak {
        id: "suggestions",
        values: &[
            (DELIVERY, "SystemPaneSuggestionsEnabled", 0),
            (DELIVERY, "SubscribedContent-338388Enabled", 0),
            (DELIVERY, "SubscribedContent-338389Enabled", 0),
            (DELIVERY, "SubscribedContent-353694Enabled", 0),
            (DELIVERY, "SubscribedContent-353696Enabled", 0),
        ],
    },
    Tweak { id: "silentApps", values: &[(DELIVERY, "SilentInstalledAppsEnabled", 0)] },
    Tweak {
        id: "advertising",
        values: &[("Software\\Microsoft\\Windows\\CurrentVersion\\AdvertisingInfo", "Enabled", 0)],
    },
    Tweak {
        id: "lockTips",
        values: &[(DELIVERY, "RotatingLockScreenOverlayEnabled", 0), (DELIVERY, "SubscribedContent-338387Enabled", 0)],
    },
];

/// Preinstalled apps that can be had again from the Microsoft Store.
const EXTRAS: [&str; 16] = [
    "Clipchamp.Clipchamp",
    "Microsoft.549981C3F5F10",
    "Microsoft.BingNews",
    "Microsoft.BingWeather",
    "Microsoft.GetHelp",
    "Microsoft.Getstarted",
    "Microsoft.MicrosoftOfficeHub",
    "Microsoft.MicrosoftSolitaireCollection",
    "Microsoft.MixedReality.Portal",
    "Microsoft.People",
    "Microsoft.PowerAutomateDesktop",
    "Microsoft.SkypeApp",
    "Microsoft.Todos",
    "Microsoft.WindowsFeedbackHub",
    "Microsoft.WindowsMaps",
    "Microsoft.ZuneVideo",
];

/// One of those apps that is on this PC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extra {
    pub full_name: String,
    pub name: String,
}

/// Of the installed packages (`name`, full name, shown name), those it knows.
pub fn extras<'a>(installed: impl Iterator<Item = (&'a str, &'a str, &'a str)>) -> Vec<Extra> {
    let mut found: Vec<Extra> = installed
        .filter(|(package, ..)| EXTRAS.iter().any(|e| e.eq_ignore_ascii_case(package)))
        .map(|(_, full_name, name)| Extra { full_name: full_name.to_owned(), name: name.to_owned() })
        .collect();
    found.sort_by_key(|e| e.name.to_lowercase());
    found
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub before: Vec<Option<Data>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Journal(pub Vec<Entry>);

impl Journal {
    pub fn applied(&self, id: &str) -> bool {
        self.0.iter().any(|e| e.id == id)
    }
}

fn changes(id: &str) -> Vec<Change> {
    let tweak = TWEAKS.iter().find(|t| t.id == id);
    let values = tweak.map_or(&[][..], |t| t.values);
    values
        .iter()
        .map(|(key, name, n)| Change { key: (*key).to_owned(), name: (*name).to_owned(), want: Want::Number(*n) })
        .collect()
}

/// Whether the PC is already as the tweak would leave it; `base` goes before
/// each key (empty outside tests).
pub fn is_done(base: &str, id: &str) -> bool {
    let changes = changes(id);
    !changes.is_empty()
        && changes
            .iter()
            .all(|c| matches!((&c.want, current(base, c)), (Want::Number(a), Some(Data::Number(b))) if *a == b))
}

/// Notes what is there, then makes the change.
pub fn apply(base: &str, id: &str, journal: &mut Journal) -> Result<(), String> {
    let changes = changes(id);
    let before: Vec<Option<Data>> = changes.iter().map(|c| current(base, c)).collect();
    // The first note stands: applying again must not record the tweak itself.
    if !journal.applied(id) {
        journal.0.push(Entry { id: id.to_owned(), before });
    }
    for change in &changes {
        if let Want::Number(n) = change.want {
            put(base, change, Some(&Data::Number(n)))?;
        }
    }
    Ok(())
}

/// Puts back what was there before Prune applied it.
pub fn undo(base: &str, id: &str, journal: &mut Journal) -> Result<(), String> {
    let Some(at) = journal.0.iter().position(|e| e.id == id) else { return Ok(()) };
    for (change, before) in changes(id).iter().zip(&journal.0[at].before) {
        put(base, change, before.as_ref())?;
    }
    journal.0.remove(at);
    Ok(())
}
