//! Fresh PC setup: Windows settings, each a value or a few with what was there
//! noted first, and the preinstalled apps people remove. Nothing is chosen for
//! anyone unless they press Recommended.
//!
//! Many of the registry values follow those published by Chris Titus Tech's winutil
//! (MIT licence; `installer/licenses.mjs` carries the notice).
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::game_analyzer::tweaks::Data;
use crate::winreg::{Key, Root, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Privacy,
    Explorer,
    Start,
    Speed,
    /// Changes that stop something working: folded, and never recommended.
    Deep,
}

impl Group {
    pub const ALL: [Group; 5] = [Group::Privacy, Group::Explorer, Group::Start, Group::Speed, Group::Deep];

    /// Names its words.
    pub fn key(self) -> &'static str {
        match self {
            Group::Privacy => "privacy",
            Group::Explorer => "explorer",
            Group::Start => "start",
            Group::Speed => "speed",
            Group::Deep => "deep",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hive {
    User,
    Machine,
}

#[derive(Debug, Clone, Copy)]
enum Put {
    Number(u32),
    Text(&'static str),
}

#[derive(Debug, Clone, Copy)]
struct Setting {
    hive: Hive,
    key: &'static str,
    name: &'static str,
    value: Put,
}

const fn user(key: &'static str, name: &'static str, value: u32) -> Setting {
    Setting { hive: Hive::User, key, name, value: Put::Number(value) }
}

const fn text(key: &'static str, name: &'static str, value: &'static str) -> Setting {
    Setting { hive: Hive::User, key, name, value: Put::Text(value) }
}

const fn machine(key: &'static str, name: &'static str, value: u32) -> Setting {
    Setting { hive: Hive::Machine, key, name, value: Put::Number(value) }
}

/// One tick box: its id, which also names its words, and what it sets.
pub struct Tweak {
    pub id: &'static str,
    pub group: Group,
    pub recommended: bool,
    /// Not in 4.0, so only checked on Windows 11.
    pub new: bool,
    values: &'static [Setting],
    /// Servers to answer with nothing, in the hosts file.
    blocks: &'static [&'static str],
}

const fn old(id: &'static str, group: Group, recommended: bool, values: &'static [Setting]) -> Tweak {
    Tweak { id, group, recommended, new: false, values, blocks: &[] }
}

const fn new(id: &'static str, group: Group, recommended: bool, values: &'static [Setting]) -> Tweak {
    Tweak { id, group, recommended, new: true, values, blocks: &[] }
}

const EXPLORER: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const DELIVERY: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const SEARCH: &str = r"Software\Microsoft\Windows\CurrentVersion\Search";
const PRIVACY: &str = r"Software\Microsoft\Windows\CurrentVersion\Privacy";
const INPUT: &str = r"Software\Microsoft\InputPersonalization";
const MOUSE: &str = r"Control Panel\Mouse";
const SYSTEM_POLICY: &str = r"SOFTWARE\Policies\Microsoft\Windows\System";

/// Adobe's own list of what its apps use for usage statistics alone: the
/// Analytics entries of the Acrobat admin guide. No licence, sign-in, update or
/// cloud server is among them.
const ADOBE_STATS: [&str; 4] = ["sstats.adobe.com", "hbrt.adobe.com", "adobe.demdex.net", "cc-api-data.adobe.io"];

pub const TWEAKS: [Tweak; 31] = [
    old("extensions", Group::Explorer, true, &[user(EXPLORER, "HideFileExt", 0)]),
    old("hidden", Group::Explorer, false, &[user(EXPLORER, "Hidden", 1)]),
    old("thisPc", Group::Explorer, false, &[user(EXPLORER, "LaunchTo", 1)]),
    old("taskView", Group::Explorer, false, &[user(EXPLORER, "ShowTaskViewButton", 0)]),
    old(
        "suggestions",
        Group::Start,
        true,
        &[
            user(DELIVERY, "SystemPaneSuggestionsEnabled", 0),
            user(DELIVERY, "SubscribedContent-338388Enabled", 0),
            user(DELIVERY, "SubscribedContent-338389Enabled", 0),
            user(DELIVERY, "SubscribedContent-353694Enabled", 0),
            user(DELIVERY, "SubscribedContent-353696Enabled", 0),
        ],
    ),
    old("silentApps", Group::Start, true, &[user(DELIVERY, "SilentInstalledAppsEnabled", 0)]),
    old(
        "advertising",
        Group::Privacy,
        true,
        &[user(r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", 0)],
    ),
    old(
        "lockTips",
        Group::Privacy,
        true,
        &[user(DELIVERY, "RotatingLockScreenOverlayEnabled", 0), user(DELIVERY, "SubscribedContent-338387Enabled", 0)],
    ),
    new(
        "activity",
        Group::Privacy,
        true,
        &[
            machine(SYSTEM_POLICY, "EnableActivityFeed", 0),
            machine(SYSTEM_POLICY, "PublishUserActivities", 0),
            machine(SYSTEM_POLICY, "UploadUserActivities", 0),
        ],
    ),
    new(
        "diagnostics",
        Group::Privacy,
        true,
        &[
            machine(r"SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowTelemetry", 0),
            user(PRIVACY, "TailoredExperiencesWithDiagnosticDataEnabled", 0),
        ],
    ),
    new(
        "delivery",
        Group::Privacy,
        true,
        &[machine(r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode", 0)],
    ),
    new(
        "webSearch",
        Group::Start,
        true,
        &[
            user(SEARCH, "BingSearchEnabled", 0),
            user(r"Software\Policies\Microsoft\Windows\Explorer", "DisableSearchBoxSuggestions", 1),
        ],
    ),
    new(
        "endTask",
        Group::Explorer,
        true,
        &[user(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings",
            "TaskbarEndTask",
            1,
        )],
    ),
    new(
        "typing",
        Group::Privacy,
        false,
        &[
            user(INPUT, "RestrictImplicitInkCollection", 1),
            user(INPUT, "RestrictImplicitTextCollection", 1),
            user(r"Software\Microsoft\InputPersonalization\TrainedDataStore", "HarvestContacts", 0),
            user(r"Software\Microsoft\Input\TIPC", "Enabled", 0),
        ],
    ),
    new(
        "speech",
        Group::Privacy,
        false,
        &[user(r"Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy", "HasAccepted", 0)],
    ),
    new("feedback", Group::Privacy, false, &[user(r"Software\Microsoft\Siuf\Rules", "NumberOfSIUFInPeriod", 0)]),
    new("launches", Group::Privacy, false, &[user(EXPLORER, "Start_TrackProgs", 0)]),
    new(
        "location",
        Group::Privacy,
        false,
        &[Setting {
            hive: Hive::Machine,
            key: r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\location",
            name: "Value",
            value: Put::Text("Deny"),
        }],
    ),
    Tweak { id: "adobeStats", group: Group::Privacy, recommended: false, new: true, values: &[], blocks: &ADOBE_STATS },
    new("widgets", Group::Explorer, false, &[machine(r"SOFTWARE\Policies\Microsoft\Dsh", "AllowNewsAndInterests", 0)]),
    new("searchBox", Group::Explorer, false, &[user(SEARCH, "SearchboxTaskbarMode", 0)]),
    new("taskbarLeft", Group::Explorer, false, &[user(EXPLORER, "TaskbarAl", 0)]),
    new(
        "gallery",
        Group::Explorer,
        false,
        &[user(r"Software\Classes\CLSID\{e88865ea-0e1c-4e20-9aa6-edcd0212c87c}", "System.IsPinnedToNameSpaceTree", 0)],
    ),
    new("startTips", Group::Start, false, &[user(EXPLORER, "Start_IrisRecommendations", 0)]),
    new(
        "effects",
        Group::Speed,
        false,
        &[
            user(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "EnableTransparency", 0),
            user(EXPLORER, "TaskbarAnimations", 0),
            text(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "0"),
        ],
    ),
    new(
        "mouse",
        Group::Speed,
        false,
        &[text(MOUSE, "MouseSpeed", "0"), text(MOUSE, "MouseThreshold1", "0"), text(MOUSE, "MouseThreshold2", "0")],
    ),
    new("stickyKeys", Group::Speed, false, &[text(r"Control Panel\Accessibility\StickyKeys", "Flags", "506")]),
    new(
        "gameCapture",
        Group::Speed,
        false,
        &[
            user(r"System\GameConfigStore", "GameDVR_Enabled", 0),
            user(r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0),
        ],
    ),
    new(
        "ipv6",
        Group::Deep,
        false,
        &[machine(r"SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters", "DisabledComponents", 255)],
    ),
    new("searchIndex", Group::Deep, false, &[machine(r"SYSTEM\CurrentControlSet\Services\WSearch", "Start", 4)]),
    new(
        "wpbt",
        Group::Deep,
        false,
        &[machine(r"SYSTEM\CurrentControlSet\Control\Session Manager", "DisableWpbtExecution", 1)],
    ),
];

/// Preinstalled apps that can be had again from the Microsoft Store: those of
/// 4.0 first.
const EXTRAS: [&str; 40] = [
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
    "Microsoft.BingSearch",
    "Microsoft.Copilot",
    "Microsoft.GamingApp",
    "Microsoft.MicrosoftStickyNotes",
    "Microsoft.OutlookForWindows",
    "Microsoft.Paint",
    "Microsoft.ScreenSketch",
    "Microsoft.StartExperiencesApp",
    "Microsoft.Windows.DevHome",
    "Microsoft.Windows.Photos",
    "Microsoft.WindowsAlarms",
    "Microsoft.WindowsCalculator",
    "Microsoft.WindowsCamera",
    "Microsoft.WindowsNotepad",
    "Microsoft.WindowsSoundRecorder",
    "Microsoft.Xbox.TCUI",
    "Microsoft.XboxGamingOverlay",
    "Microsoft.XboxIdentityProvider",
    "Microsoft.XboxSpeechToTextOverlay",
    "Microsoft.YourPhone",
    "Microsoft.ZuneMusic",
    "MicrosoftCorporationII.QuickAssist",
    "MicrosoftWindows.CrossDevice",
    "MSTeams",
];

/// Those 4.0 listed, the only ones offered on Windows 10 until the rest are
/// checked there.
const FIRST_EXTRAS: usize = 16;

/// The apps Recommended ticks: they hold nothing of the person's.
const RECOMMENDED_APPS: [&str; 8] = [
    "Microsoft.549981C3F5F10",
    "Microsoft.BingNews",
    "Microsoft.GetHelp",
    "Microsoft.Getstarted",
    "Microsoft.MixedReality.Portal",
    "Microsoft.People",
    "Microsoft.SkypeApp",
    "Microsoft.WindowsFeedbackHub",
];

/// Whether the package with this full name is one of `names`.
fn one_of(full_name: &str, names: &[&str]) -> bool {
    let package = full_name.split('_').next().unwrap_or_default();
    names.iter().any(|n| n.eq_ignore_ascii_case(package))
}

pub fn recommended_app(full_name: &str) -> bool {
    one_of(full_name, &RECOMMENDED_APPS)
}

pub fn first_app(full_name: &str) -> bool {
    one_of(full_name, &EXTRAS[..FIRST_EXTRAS])
}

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

fn tweak(id: &str) -> Option<&'static Tweak> {
    TWEAKS.iter().find(|t| t.id == id)
}

/// Whether changing it takes administrator rights. Windows keeps the policy
/// keys for administrators, the person's own ones too.
pub fn needs_admin(id: &str) -> bool {
    let guarded = |s: &Setting| s.hive == Hive::Machine || s.key.contains(r"\Policies\");
    tweak(id).is_some_and(|t| !t.blocks.is_empty() || t.values.iter().any(guarded))
}

/// Where a setting is. With a `base` (tests) everything stays under it, in the
/// person's own hive.
fn place(base: &str, s: &Setting) -> (Root, String) {
    match s.hive {
        Hive::Machine if base.is_empty() => (Root::LocalMachine, s.key.to_owned()),
        Hive::Machine => (Root::CurrentUser, format!("{base}HKLM\\{}", s.key)),
        Hive::User => (Root::CurrentUser, format!("{base}{}", s.key)),
    }
}

/// What is there now. An error for a value of a kind that could not be put
/// back.
fn current(base: &str, s: &Setting) -> Result<Option<Data>, String> {
    let (root, key) = place(base, s);
    match Key::open(root, &key).and_then(|k| k.value(s.name)) {
        None => Ok(None),
        Some(Value::Dword(n)) => Ok(Some(Data::Number(n))),
        Some(Value::Str(t)) => Ok(Some(Data::Text(t))),
        Some(_) => Err(format!("{} holds something unexpected", s.name)),
    }
}

fn put(base: &str, s: &Setting, data: Option<&Data>) -> Result<(), String> {
    let (root, path) = place(base, s);
    // Nothing to take away where there is no key.
    if data.is_none() && Key::open(root, &path).and_then(|k| k.value(s.name)).is_none() {
        return Ok(());
    }
    let key = Key::create(root, &path)?;
    match data {
        Some(Data::Number(n)) => key.set_dword(s.name, *n),
        Some(Data::Text(t)) => key.set_string(s.name, t),
        None => key.delete_value(s.name),
    }
}

fn wanted(value: Put) -> Data {
    match value {
        Put::Number(n) => Data::Number(n),
        Put::Text(t) => Data::Text(t.to_owned()),
    }
}

/// The system's own hosts file.
pub fn hosts_file() -> PathBuf {
    let windows = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
    windows.join(r"System32\drivers\etc\hosts")
}

/// Whether the PC is already as the tweak would leave it; `base` goes before
/// each key (empty outside tests).
pub fn is_done_at(base: &str, hosts: &Path, id: &str) -> bool {
    let Some(tweak) = tweak(id) else { return false };
    if !tweak.blocks.is_empty() {
        return hosts_block::holds(hosts, tweak.blocks);
    }
    tweak.values.iter().all(|s| current(base, s).ok().flatten() == Some(wanted(s.value)))
}

/// Notes what is there, then makes the change. One that fails part way is put
/// back.
pub fn apply_at(base: &str, hosts: &Path, id: &str, journal: &mut Journal) -> Result<(), String> {
    let Some(tweak) = tweak(id) else { return Ok(()) };
    let before: Vec<Option<Data>> = tweak.values.iter().map(|s| current(base, s)).collect::<Result<_, _>>()?;
    // The first note stands: applying again must not record the tweak itself.
    let first = !journal.applied(id);
    let done = if tweak.blocks.is_empty() {
        tweak.values.iter().try_for_each(|s| put(base, s, Some(&wanted(s.value))))
    } else {
        hosts_block::add(hosts, tweak.blocks)
    };
    match done {
        Ok(()) => {
            if first {
                journal.0.push(Entry { id: id.to_owned(), before });
            }
            Ok(())
        }
        Err(why) => {
            for (s, was) in tweak.values.iter().zip(&before) {
                let _ = put(base, s, was.as_ref());
            }
            Err(why)
        }
    }
}

/// Puts back what was there before Prune applied it.
pub fn undo_at(base: &str, hosts: &Path, id: &str, journal: &mut Journal) -> Result<(), String> {
    let Some(at) = journal.0.iter().position(|e| e.id == id) else { return Ok(()) };
    if let Some(tweak) = tweak(id) {
        for (s, before) in tweak.values.iter().zip(&journal.0[at].before) {
            put(base, s, before.as_ref())?;
        }
        if !tweak.blocks.is_empty() {
            hosts_block::remove(hosts)?;
        }
    }
    journal.0.remove(at);
    Ok(())
}

pub fn is_done(id: &str) -> bool {
    is_done_at("", &hosts_file(), id)
}

pub fn apply(id: &str, journal: &mut Journal) -> Result<(), String> {
    apply_at("", &hosts_file(), id, journal)
}

pub fn undo(id: &str, journal: &mut Journal) -> Result<(), String> {
    undo_at("", &hosts_file(), id, journal)
}

/// Prune's lines in the hosts file, between two marks. Everything else in it is
/// left byte for byte.
mod hosts_block {
    use std::path::Path;

    const START: &str = "# Prune: Adobe usage statistics (start)";
    const END: &str = "# Prune: Adobe usage statistics (end)";

    fn line(server: &str) -> String {
        format!("0.0.0.0 {server}")
    }

    fn read(path: &Path) -> Result<Vec<u8>, String> {
        std::fs::read(path).map_err(|e| e.to_string())
    }

    fn is(line: &[u8], text: &str) -> bool {
        line.trim_ascii() == text.as_bytes()
    }

    pub fn holds(path: &Path, servers: &[&str]) -> bool {
        let Ok(bytes) = read(path) else { return false };
        let has = |text: &str| bytes.split(|b| *b == b'\n').any(|l| is(l, text));
        has(START) && servers.iter().all(|s| has(&line(s)))
    }

    /// Without Prune's block; `None` when there is none.
    fn without(bytes: &[u8]) -> Option<Vec<u8>> {
        let mut out = Vec::new();
        let (mut inside, mut found) = (false, false);
        for l in bytes.split_inclusive(|b| *b == b'\n') {
            if is(l, START) {
                (inside, found) = (true, true);
            } else if inside && is(l, END) {
                inside = false;
            } else if inside && (l.trim_ascii().starts_with(b"0.0.0.0 ")) {
                // One of the lines between the marks.
            } else {
                inside = false;
                out.extend_from_slice(l);
            }
        }
        found.then_some(out)
    }

    pub fn add(path: &Path, servers: &[&str]) -> Result<(), String> {
        let bytes = read(path)?;
        let mut out = without(&bytes).unwrap_or_else(|| bytes.clone());
        // A copy of the file as it was, before the first change to it.
        std::fs::write(path.with_extension("prune-backup"), &bytes).map_err(|e| e.to_string())?;
        if !out.is_empty() && !out.ends_with(b"\n") {
            out.extend_from_slice(b"\r\n");
        }
        let lines = std::iter::once(START.to_owned()).chain(servers.iter().map(|s| line(s))).chain([END.to_owned()]);
        for l in lines {
            out.extend_from_slice(l.as_bytes());
            out.extend_from_slice(b"\r\n");
        }
        std::fs::write(path, out).map_err(|e| e.to_string())
    }

    pub fn remove(path: &Path) -> Result<(), String> {
        match without(&read(path)?) {
            Some(out) => std::fs::write(path, out).map_err(|e| e.to_string()),
            None => Ok(()),
        }
    }
}
