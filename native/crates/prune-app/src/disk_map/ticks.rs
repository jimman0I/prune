//! What is ticked, to be moved all at once. A ticked folder holds what is inside
//! it, so nothing counts twice.
use std::collections::BTreeMap;

use super::state::Subject;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tick {
    No,
    Yes,
    /// Inside a ticked folder: it shows as ticked and cannot be ticked again.
    Inside,
}

#[derive(Debug, Clone, Default)]
pub struct Ticks {
    ticked: BTreeMap<String, Subject>,
    /// Why one that was to be moved stayed where it is.
    failed: BTreeMap<String, String>,
}

fn key(path: &str) -> String {
    path.trim_end_matches(['\\', '/']).to_lowercase()
}

fn inside(child: &str, parent: &str) -> bool {
    child.strip_prefix(parent).is_some_and(|rest| rest.starts_with('\\'))
}

impl Ticks {
    pub fn len(&self) -> usize {
        self.ticked.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ticked.is_empty()
    }

    pub fn bytes(&self) -> u64 {
        self.ticked.values().map(|s| s.size).sum()
    }

    pub fn state(&self, path: &str) -> Tick {
        let path = key(path);
        if self.ticked.contains_key(&path) {
            Tick::Yes
        } else if self.ticked.keys().any(|k| inside(&path, k)) {
            Tick::Inside
        } else {
            Tick::No
        }
    }

    /// On, or off again. A folder takes over the ticks inside it.
    pub fn toggle(&mut self, subject: Subject) {
        let path = key(&subject.path);
        match self.state(&subject.path) {
            Tick::Yes => self.remove(&subject.path),
            Tick::Inside => {}
            Tick::No => {
                self.ticked.retain(|k, _| !inside(k, &path));
                self.failed.retain(|k, _| !inside(k, &path));
                self.ticked.insert(path, subject);
            }
        }
    }

    pub fn remove(&mut self, path: &str) {
        let path = key(path);
        self.ticked.remove(&path);
        self.failed.remove(&path);
    }

    /// It and everything inside it: it is not there any more.
    pub fn gone(&mut self, path: &str) {
        let path = key(path);
        self.ticked.retain(|k, _| *k != path && !inside(k, &path));
        self.failed.retain(|k, _| *k != path && !inside(k, &path));
    }

    pub fn clear(&mut self) {
        self.ticked.clear();
        self.failed.clear();
    }

    pub fn retain(&mut self, keep: impl Fn(&Subject) -> bool) {
        self.ticked.retain(|_, s| keep(s));
        let ticked = &self.ticked;
        self.failed.retain(|k, _| ticked.contains_key(k));
    }

    /// Biggest first.
    pub fn list(&self) -> Vec<Subject> {
        let mut list: Vec<Subject> = self.ticked.values().cloned().collect();
        list.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.path.cmp(&b.path)));
        list
    }

    pub fn failed(&mut self, path: &str, why: String) {
        self.failed.insert(key(path), why);
    }

    pub fn why_not(&self, path: &str) -> Option<&str> {
        self.failed.get(&key(path)).map(String::as_str)
    }
}
