//! The tweaks: each is a few values under the person's own registry hive, so
//! none needs administrator rights, and what was there before is noted first
//! so it can be put back exactly.
use serde::{Deserialize, Serialize};

use crate::winreg::{Key, Root, Value};

const FLAG: &str = "DISABLEDXMAXIMIZEDWINDOWEDMODE";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tweak {
    BackgroundRecording,
    GameMode,
    HighPerformanceGpu,
    FullscreenOptimizations,
}

pub const ALL: [Tweak; 4] =
    [Tweak::BackgroundRecording, Tweak::GameMode, Tweak::HighPerformanceGpu, Tweak::FullscreenOptimizations];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Data {
    Number(u32),
    Text(String),
}

/// How a value is made from what is there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Want {
    Number(u32),
    /// The GPU preference among whatever else the value holds.
    GpuPreference,
    /// One compatibility flag beside the ones already set.
    Flag,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// Under `HKEY_CURRENT_USER`.
    pub key: String,
    pub name: String,
    pub want: Want,
}

impl Want {
    fn from(&self, now: Option<&Data>) -> Data {
        let text = match now {
            Some(Data::Text(t)) => t.as_str(),
            _ => "",
        };
        match self {
            Want::Number(n) => Data::Number(*n),
            Want::GpuPreference => {
                let others = text.split(';').filter(|p| !p.is_empty() && !p.starts_with("GpuPreference="));
                Data::Text(others.chain(["GpuPreference=2"]).map(|p| format!("{p};")).collect())
            }
            Want::Flag => {
                let mut words: Vec<&str> = text.split_whitespace().collect();
                if words.is_empty() {
                    words.push("~");
                }
                if !words.contains(&FLAG) {
                    words.push(FLAG);
                }
                Data::Text(words.join(" "))
            }
        }
    }

    fn holds(&self, now: Option<&Data>) -> bool {
        now.is_some_and(|data| self.from(Some(data)) == *data)
    }

    fn number(&self) -> bool {
        matches!(self, Want::Number(_))
    }
}

impl Tweak {
    /// Whether it is set for one game rather than for Windows.
    pub fn per_game(self) -> bool {
        matches!(self, Tweak::HighPerformanceGpu | Tweak::FullscreenOptimizations)
    }

    pub fn changes(self, exe: &str) -> Vec<Change> {
        let change = |key: &str, name: &str, want: Want| Change { key: key.to_owned(), name: name.to_owned(), want };
        match self {
            Tweak::BackgroundRecording => vec![
                change("System\\GameConfigStore", "GameDVR_Enabled", Want::Number(0)),
                change("Software\\Microsoft\\Windows\\CurrentVersion\\GameDVR", "AppCaptureEnabled", Want::Number(0)),
            ],
            Tweak::GameMode => {
                vec![change("Software\\Microsoft\\GameBar", "AutoGameModeEnabled", Want::Number(1))]
            }
            Tweak::HighPerformanceGpu => {
                vec![change("Software\\Microsoft\\DirectX\\UserGpuPreferences", exe, Want::GpuPreference)]
            }
            Tweak::FullscreenOptimizations => {
                vec![change("Software\\Microsoft\\Windows NT\\CurrentVersion\\AppCompatFlags\\Layers", exe, Want::Flag)]
            }
        }
    }
}

/// What was there before a tweak, one entry for each value it changed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub tweak: Tweak,
    /// Empty for a tweak of Windows itself.
    pub exe: String,
    pub before: Vec<Option<Data>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Journal(pub Vec<Entry>);

impl Journal {
    fn at(&self, tweak: Tweak, exe: &str) -> Option<usize> {
        let exe = if tweak.per_game() { exe } else { "" };
        self.0.iter().position(|e| e.tweak == tweak && e.exe.eq_ignore_ascii_case(exe))
    }

    /// Whether Prune made this change and can take it back.
    pub fn applied(&self, tweak: Tweak, exe: &str) -> bool {
        self.at(tweak, exe).is_some()
    }
}

/// The value as it is now; `base` goes before the key (empty outside tests).
pub fn current(base: &str, change: &Change) -> Option<Data> {
    let key = Key::open(Root::CurrentUser, &format!("{base}{}", change.key))?;
    match key.value(&change.name)? {
        Value::Dword(n) => Some(Data::Number(n)),
        Value::Str(s) => Some(Data::Text(s)),
        _ => None,
    }
}

/// Whether the PC is already as the tweak would leave it, whoever made it so.
pub fn is_on(base: &str, tweak: Tweak, exe: &str) -> bool {
    tweak.changes(exe).iter().all(|c| c.want.holds(current(base, c).as_ref()))
}

/// Writes a value, or takes it away for `None`.
pub fn put(base: &str, change: &Change, data: Option<&Data>) -> Result<(), String> {
    let key = Key::create(Root::CurrentUser, &format!("{base}{}", change.key))?;
    match data {
        Some(Data::Number(n)) => key.set_dword(&change.name, *n),
        Some(Data::Text(t)) => key.set_string(&change.name, t),
        None => key.delete_value(&change.name),
    }
}

/// Notes what is there, then makes the change.
pub fn apply(base: &str, tweak: Tweak, exe: &str, journal: &mut Journal) -> Result<(), String> {
    let changes = tweak.changes(exe);
    let mut before = Vec::new();
    for change in &changes {
        let there = Key::open(Root::CurrentUser, &format!("{base}{}", change.key))
            .is_some_and(|key| key.value(&change.name).is_some());
        let now = current(base, change);
        let fits = now.as_ref().is_none_or(|d| matches!(d, Data::Number(_)) == change.want.number());
        // A value of another kind could not be put back, so it is left alone.
        if (there && now.is_none()) || !fits {
            return Err(format!("{} holds something unexpected", change.name));
        }
        before.push(now);
    }
    // The first note stands: applying again must not record the tweak itself.
    if !journal.applied(tweak, exe) {
        let exe = if tweak.per_game() { exe.to_owned() } else { String::new() };
        journal.0.push(Entry { tweak, exe, before: before.clone() });
    }
    for (change, now) in changes.iter().zip(before) {
        put(base, change, Some(&change.want.from(now.as_ref())))?;
    }
    Ok(())
}

/// Puts back what was there before Prune applied it.
pub fn undo(base: &str, tweak: Tweak, exe: &str, journal: &mut Journal) -> Result<(), String> {
    let Some(at) = journal.at(tweak, exe) else { return Ok(()) };
    for (change, before) in tweak.changes(exe).iter().zip(&journal.0[at].before) {
        put(base, change, before.as_ref())?;
    }
    journal.0.remove(at);
    Ok(())
}
