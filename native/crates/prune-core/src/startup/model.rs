//! A startup entry and what can be said about it without asking Windows.
use std::path::Path;

use crate::clean::expand::expand_path;
use crate::programs::paths::{is_absolute_path, parse_uninstaller_path};
use crate::removal::model::RegistryTarget;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Source {
    #[default]
    Registry,
    Folder,
    Task,
    Service,
    Appx,
}

impl Source {
    fn word(self) -> &'static str {
        match self {
            Source::Registry => "registry",
            Source::Folder => "folder",
            Source::Task => "task",
            Source::Service => "service",
            Source::Appx => "appx",
        }
    }
}

/// An entry as it was found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Raw {
    pub name: String,
    /// The name Windows files its on/off decision under, when it is not `name`.
    pub approved_name: Option<String>,
    pub command: String,
    pub machine: bool,
    pub location: &'static str,
    pub source: Source,
    /// What names it exactly: a task's full path, a service's short name.
    pub key: Option<String>,
    pub registry_key: Option<&'static str>,
    /// On or off, where the place itself says so.
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub approved_name: String,
    pub command: String,
    pub executable: Option<String>,
    pub machine: bool,
    pub location: String,
    pub source: Source,
    pub key: Option<String>,
    pub registry_key: Option<String>,
    pub is_shortcut: bool,
    /// Whether the program is there; `None` where the entry names it by a bare
    /// name, which nothing here can check.
    pub exists: Option<bool>,
    pub enabled: bool,
    /// Why it cannot be switched here.
    pub note: Option<&'static str>,
    pub description: Option<String>,
    pub publisher: Option<String>,
    pub running: bool,
}

impl Item {
    pub fn broken(&self) -> bool {
        self.exists == Some(false)
    }
}

/// A Store package's own name out of its identity: `Microsoft.Todos` -> `Todos`.
pub fn appx_name(package: &str) -> &str {
    match package.rsplit_once('.') {
        Some((_, tail)) if !tail.is_empty() => tail,
        _ => package,
    }
}

/// `None` for an entry with no name, or no command where one belongs.
pub fn normalize(raw: Raw) -> Option<Item> {
    let command = raw.command.trim().to_owned();
    if raw.name.is_empty() || (command.is_empty() && raw.source != Source::Appx) {
        return None;
    }
    let lower = command.to_lowercase();
    let executable = parse_uninstaller_path(&command).executable.map(|e| expand_path(&e));
    let checkable = executable.as_deref().filter(|e| is_absolute_path(e) || e.starts_with(r"\\"));
    let scope = if raw.machine { "machine" } else { "user" };
    let mut item = Item {
        id: format!("{}:{scope}:{}:{}", raw.source.word(), raw.location, raw.key.as_deref().unwrap_or(&raw.name)),
        name: if raw.source == Source::Appx { appx_name(&raw.name).to_owned() } else { raw.name.clone() },
        approved_name: raw.approved_name.unwrap_or(raw.name),
        machine: raw.machine,
        location: raw.location.to_owned(),
        source: raw.source,
        key: raw.key.filter(|k| !k.is_empty()),
        registry_key: raw.registry_key.map(str::to_owned),
        is_shortcut: lower.ends_with(".lnk") || lower.ends_with(".url"),
        exists: checkable.map(|e| Path::new(e).exists()),
        enabled: raw.enabled.unwrap_or(true),
        executable,
        command,
        ..Item::default()
    };
    item.note = super::approved::refusal(&item);
    Some(item)
}

// --------------------------------------------------------------- the list's own

const GROUP_ORDER: [&str; 10] = [
    "Startup folder|machine",
    "Startup folder|user",
    "Run|user",
    "Run|machine",
    "Run (32-bit)|machine",
    "Run (policy)|user",
    "Run (policy)|machine",
    "RunOnce|user",
    "RunOnce|machine",
    "RunOnce (32-bit)|machine",
];

/// Entries of one place, by where they are in the list they came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// `Run|user`: also how the catalog names its label.
    pub key: String,
    pub machine: bool,
    pub items: Vec<usize>,
    pub enabled: usize,
}

impl Group {
    /// The place's own name, where the catalog has no label for it.
    pub fn place(&self) -> &str {
        self.key.split('|').next().unwrap_or("")
    }

    /// The reason every entry here shares for not being switchable: said once
    /// over the group rather than on each of its rows.
    pub fn shared_note(&self, list: &[Item]) -> Option<&'static str> {
        let first = list[*self.items.first()?].note?;
        (self.items.len() > 1 && self.items.iter().all(|&i| list[i].note == Some(first))).then_some(first)
    }
}

pub fn group(list: &[Item], shown: &[usize]) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for &i in shown {
        let item = &list[i];
        let key = format!("{}|{}", item.location, if item.machine { "machine" } else { "user" });
        let at = groups.iter().position(|g| g.key == key).unwrap_or_else(|| {
            groups.push(Group { key, machine: item.machine, items: Vec::new(), enabled: 0 });
            groups.len() - 1
        });
        groups[at].items.push(i);
        groups[at].enabled += usize::from(item.enabled);
    }
    let place = |g: &Group| GROUP_ORDER.iter().position(|k| *k == g.key).unwrap_or(GROUP_ORDER.len());
    groups.sort_by(|a, b| place(a).cmp(&place(b)).then_with(|| a.key.cmp(&b.key)));
    groups
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    pub total: usize,
    pub enabled: usize,
    pub running: usize,
    pub broken: usize,
}

pub fn counts(list: &[Item]) -> Counts {
    let of = |f: fn(&Item) -> bool| list.iter().filter(|i| f(i)).count();
    Counts { total: list.len(), enabled: of(|i| i.enabled), running: of(|i| i.running), broken: of(Item::broken) }
}

/// Which entries have `query` in their name, command, publisher, description or place.
pub fn filter(list: &[Item], query: &str) -> Vec<usize> {
    let needle = query.trim().to_lowercase();
    let has = |text: &str| text.to_lowercase().contains(&needle);
    let shown = |i: &Item| {
        needle.is_empty()
            || has(&i.name)
            || has(&i.command)
            || has(&i.location)
            || i.publisher.as_deref().is_some_and(has)
            || i.description.as_deref().is_some_and(has)
    };
    (0..list.len()).filter(|&i| shown(&list[i])).collect()
}

// -------------------------------------------------------------------- removing

/// What a removal through Quarantine takes: files and registry values.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Batch {
    pub ids: Vec<String>,
    pub files: Vec<String>,
    pub registry_keys: Vec<RegistryTarget>,
}

impl Batch {
    fn add(&mut self, item: &Item) {
        match (item.source, &item.registry_key) {
            (Source::Registry, Some(key)) if !item.approved_name.is_empty() => {
                self.registry_keys
                    .push(RegistryTarget::Value { path: key.clone(), value_name: item.approved_name.clone() });
            }
            (Source::Folder, _) if !item.command.is_empty() => self.files.push(item.command.clone()),
            _ => return,
        }
        self.ids.push(item.id.clone());
    }

    fn of<'a>(items: impl Iterator<Item = &'a Item>) -> Batch {
        let mut batch = Batch::default();
        items.for_each(|i| batch.add(i));
        batch
    }
}

/// The entry's own removal: only one whose program is gone is offered it.
pub fn removal(item: &Item) -> Option<Batch> {
    Some(broken_batch(std::slice::from_ref(item))).filter(|b| !b.ids.is_empty())
}

pub fn broken_batch(list: &[Item]) -> Batch {
    Batch::of(list.iter().filter(|i| i.broken()))
}

/// Everything switched off. An Undo brings each back still switched off: the
/// decision is kept somewhere else, and stays.
pub fn disabled_batch(list: &[Item]) -> Batch {
    Batch::of(list.iter().filter(|i| !i.enabled))
}

// ----------------------------------------------------------------- a row's menu

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Run,
    End,
    Location,
    Folder,
    Copy,
    Remove,
}

pub fn actions(item: &Item) -> Vec<Action> {
    let has_program = !item.broken() && !item.command.is_empty();
    let mut out = Vec::new();
    if item.source != Source::Appx && has_program {
        out.push(if item.running { Action::End } else { Action::Run });
    }
    out.push(Action::Location);
    if has_program && item.source != Source::Appx {
        out.push(Action::Folder);
    }
    if !item.command.is_empty() {
        out.push(Action::Copy);
    }
    if removal(item).is_some() {
        out.push(Action::Remove);
    }
    out
}
