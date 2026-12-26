//! "Recommended": what this PC's own numbers suggest on the open screen, each
//! with its reason. Ticked is only chosen; the screen's own button and its
//! confirmation stay, and what Prune does not know about is left unticked.
use iced::Task;
use prune_core::advice::{downloads_copies, unopened};
use prune_core::disk::biggest;
use prune_core::i18n::{FluentValue, count};
use prune_core::programs::view::{format_bytes, format_local_date};
use prune_core::winget::small_update;

use super::{App, Message, unix_ms};
use crate::dashboard::words::space_known;
use crate::guide::{Act, Button, Line};
use crate::screen::Screen;
use crate::startup::picks;

/// Older than this, a batch in Quarantine is worth mentioning.
const OLD_MS: u64 = 30 * 86_400_000;
/// The most one list names.
const MOST: usize = 8;
/// Below this share free, a drive is short of space.
const LOW: u64 = 10;
/// Free apps a great many people use, and why: name, key.
const APPS: [(&str, &str); 4] = [("7-Zip", "zip"), ("VLC", "video"), ("Notepad++", "editor"), ("SumatraPDF", "pdf")];

impl App {
    pub fn recommending(&self) -> bool {
        self.guide.advising && !self.update_is_open()
    }

    fn word(&self, key: &str) -> String {
        self.catalog.t(key, &[])
    }

    fn said(&self, key: &str, args: &[(&str, FluentValue<'_>)]) -> String {
        self.catalog.t(key, args)
    }

    fn bytes(&self, bytes: u64) -> String {
        format_bytes(Some(bytes), self.applications.units)
    }

    fn open_button(&self, screen: Screen) -> Button {
        let name = self.word(screen.nav_key_in(prune_core::interface::mode(&self.settings)));
        let word = self.said("advice.open", &[("screen", name.into())]);
        Button { spoken: word.clone(), word, act: Act::Open(screen) }
    }

    /// Ticks what the open screen recommends. On arrival each result is ticked
    /// once, so an untick is not undone; `pressed` ticks it again.
    pub(super) fn advise(&mut self, pressed: bool) {
        if !self.guide.advising {
            return;
        }
        match self.screen {
            Screen::Duplicates => {
                let new = pressed || !self.duplicates.advised;
                if new && self.duplicates.found.is_some() && self.duplicates.selected.is_empty() {
                    let ticked = downloads_copies(self.duplicates.groups(), &self.downloads);
                    self.duplicates.selected.extend(ticked);
                    self.duplicates.advised = true;
                }
            }
            Screen::Updates => {
                let list = &mut self.updates;
                if (pressed || !list.advised) && !list.rows.is_empty() && list.chosen() == 0 {
                    list.tick_small();
                    list.advised = true;
                }
            }
            Screen::Organizer => {
                let list = &mut self.organizer;
                if (pressed || !list.advised) && !list.rows.is_empty() && list.chosen() == 0 {
                    list.tick_all();
                    list.advised = true;
                }
            }
            // Simple's short list is ticked as it is; the full one only when asked.
            Screen::DeepClean if pressed => self.deep_clean.tick_recommended(),
            _ => {}
        }
    }

    /// What the strip says under Recommended; empty while it is put away.
    pub(super) fn advice(&self) -> Vec<Line> {
        if !self.recommending() {
            return Vec::new();
        }
        match self.screen {
            Screen::Dashboard => self.dashboard_advice(),
            Screen::DiskMap => self.disk_advice(),
            Screen::Applications => self.applications_advice(),
            Screen::Startup => self.startup_advice(),
            Screen::DeepClean => self.clean_advice(),
            Screen::Duplicates => self.duplicates_advice(),
            Screen::Quarantine => self.quarantine_advice(),
            Screen::BrokenShortcuts => self.shortcuts_advice(),
            Screen::Installer => self.installer_advice(),
            Screen::Updates => self.updates_advice(),
            Screen::Games => self.games_advice(),
            Screen::RestorePoints => self.restore_advice(),
            Screen::Organizer => self.organizer_advice(),
            Screen::ScheduledClean => self.scheduled_advice(),
            Screen::StorageWatch => self.watch_advice(),
            Screen::StorageReport => self.report_advice(),
            Screen::SimilarPhotos => self.similar_advice(),
            Screen::GameAnalyzer => self.analyzer_advice(),
            Screen::FreshSetup => self.fresh_advice(),
            Screen::Settings | Screen::Features => Vec::new(),
        }
    }

    fn dashboard_advice(&self) -> Vec<Line> {
        let mut out = Vec::new();
        if let Some(space) = space_known(&self.dashboard)
            && space.free.saturating_mul(100) < space.total.saturating_mul(LOW)
        {
            let args = [("free", self.bytes(space.free).into()), ("total", self.bytes(space.total).into())];
            out.push(Line::said(self.said("advice.driveFull", &args)));
        }
        let (junk, _) = self.deep_clean.junk();
        let measured = self.deep_clean.has_scanned;
        if !measured || junk > 0 {
            let title = if measured {
                self.said("advice.cleanable", &[("size", self.bytes(junk).into())])
            } else {
                self.word("advice.measure")
            };
            out.push(Line { button: Some(self.open_button(Screen::DeepClean)), ..Line::said(title) });
        }
        let counted = [
            ("advice.startupWaiting", picks::lines(self.startup.list()).len(), Screen::Startup),
            (
                "advice.orphans",
                self.dashboard_data().programs.iter().filter(|p| p.is_orphaned()).count(),
                Screen::Applications,
            ),
        ];
        for (key, n, screen) in counted {
            if n > 0 {
                let title = self.said(key, &[("n", count(n))]);
                out.push(Line { button: Some(self.open_button(screen)), ..Line::said(title) });
            }
        }
        if out.is_empty() {
            out.push(Line::said(self.word("advice.nothing")));
        }
        out
    }

    fn disk_advice(&self) -> Vec<Line> {
        let Some(shown) = self.disk_map.shown() else { return vec![Line::said(self.word("advice.scanDrive"))] };
        let windows = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()).to_lowercase();
        let why = |path: &str| {
            let path = path.to_lowercase();
            let rest = path.split_once('\\').map_or("", |(_, rest)| rest);
            if path.starts_with(&windows) {
                Some("advice.folderWindows")
            } else if rest.starts_with("program files") {
                Some("advice.folderPrograms")
            } else if rest.starts_with("users\\") {
                Some("advice.folderYours")
            } else {
                None
            }
        };
        let line = |f: biggest::Folder| Line {
            why: why(&f.path).map(|key| self.word(key)),
            ..Line::said(format!("{}: {}", f.path, self.bytes(f.size)))
        };
        biggest::folders(shown.tree, shown.root, 5).into_iter().map(line).collect()
    }

    fn applications_advice(&self) -> Vec<Line> {
        let programs = self.dashboard_data().programs;
        let mut out = Vec::new();
        for program in programs.iter().filter(|p| p.is_orphaned()).take(MOST) {
            let health = program.health.as_ref();
            let why = match health {
                Some(h) if h.uninstaller_missing == Some(true) => self.word("advice.goneUninstaller"),
                Some(h) if h.install_location_missing == Some(true) => self.word("advice.goneFolder"),
                _ => self.word("applications.batchReasons.orphaned"),
            };
            let word = self.word("sourcesV4.actions.remove");
            let spoken = format!("{word}: {}", program.name);
            let button = Some(Button { word, spoken, act: Act::Remove(program.id.clone()) });
            out.push(Line { why: Some(why), button, ..Line::said(program.name.clone()) });
        }
        // Running, or starting at sign-in, is being used whatever the record says.
        let busy: Vec<String> = self.startup.list().iter().filter_map(|i| i.executable.clone()).collect();
        let found = unopened(programs, &self.opened, &busy, unix_ms());
        for (id, ms) in found.into_iter().filter(|(id, _)| !self.applications.running.contains_key(id)).take(MOST) {
            let Some(program) = programs.iter().find(|p| p.id == id) else { continue };
            let date = format_local_date(ms).unwrap_or_default();
            let why = self.said("advice.unopened", &[("date", date.into())]);
            out.push(Line { why: Some(why), ..Line::said(program.name.clone()) });
        }
        if out.is_empty() && !programs.is_empty() {
            out.push(Line::said(self.word("advice.nothing")));
        }
        out
    }

    fn startup_advice(&self) -> Vec<Line> {
        if self.startup.items.is_none() {
            return Vec::new();
        }
        let lines = picks::lines(self.startup.list());
        if lines.is_empty() {
            return vec![Line::said(self.word("advice.nothing"))];
        }
        let ticked = |id: &str| !self.guide.unticked.contains(id);
        let any = lines.iter().any(|l| ticked(&l.id));
        let mut out: Vec<Line> = lines
            .into_iter()
            .map(|l| Line {
                why: Some(picks::reason(&self.catalog, l.why)),
                tick: Some((l.id.clone(), ticked(&l.id))),
                ..Line::said(l.name)
            })
            .collect();
        if any {
            let word = self.word("startup.recommended.turnOff");
            let button = Some(Button { spoken: word.clone(), word, act: Act::TurnOff });
            out.push(Line { button, ..Line::default() });
        }
        out
    }

    fn clean_advice(&self) -> Vec<Line> {
        if !self.deep_clean.has_scanned {
            return vec![Line::said(self.word("advice.scanFirst"))];
        }
        let (bytes, _) = self.deep_clean.junk();
        vec![Line { why: Some(self.bytes(bytes)), ..Line::said(self.word("advice.safeRules")) }]
    }

    fn duplicates_advice(&self) -> Vec<Line> {
        if self.duplicates.found.is_none() {
            return vec![Line::said(self.word("advice.searchFirst"))];
        }
        let groups = self.duplicates.groups();
        let extra = downloads_copies(groups, &self.downloads);
        if extra.is_empty() {
            return vec![Line::said(self.word("advice.downloadsNone"))];
        }
        let selected = &self.duplicates.selected;
        let size = |path: &str| groups.iter().find(|g| g.files.iter().any(|f| f.path == path)).map_or(0, |g| g.size);
        let ticked: Vec<&String> = extra.iter().filter(|p| selected.contains(*p)).collect();
        let bytes = ticked.iter().map(|p| size(p)).sum();
        let args = [("n", count(ticked.len())), ("size", self.bytes(bytes).into())];
        vec![Line::said(self.said("advice.downloadsTicked", &args))]
    }

    fn quarantine_advice(&self) -> Vec<Line> {
        let batches = &self.quarantine.batches;
        if batches.loading() || batches.error().is_some() {
            return Vec::new();
        }
        // Counted in place: this is asked at every redraw.
        let limit = unix_ms().saturating_sub(OLD_MS);
        let old: Vec<_> = batches.rows().iter().filter(|b| b.created_at.is_some_and(|at| at < limit)).collect();
        if old.is_empty() {
            return vec![Line::said(self.word("advice.noOld"))];
        }
        let bytes = old.iter().filter_map(|b| b.total_size_bytes).sum();
        let args = [("n", count(old.len())), ("size", self.bytes(bytes).into())];
        // Folded, only the whole lot can be emptied.
        let button = self.folded().then(|| {
            let word = self.word("advice.oneByOne");
            Button { spoken: word.clone(), word, act: Act::Unfold }
        });
        vec![Line { button, ..Line::said(self.said("advice.oldBatches", &args)) }]
    }

    fn shortcuts_advice(&self) -> Vec<Line> {
        if self.broken.found.is_none() {
            return Vec::new();
        }
        let n = self.broken.shown().len();
        let title = if n == 0 { self.word("advice.nothing") } else { self.said("advice.broken", &[("n", count(n))]) };
        vec![Line::said(title)]
    }

    fn updates_advice(&self) -> Vec<Line> {
        let list = &self.updates;
        if !list.answered || list.searching {
            return Vec::new();
        }
        let small = |r: &&crate::installer::Row| {
            r.tickable() && r.from.as_deref().is_some_and(|from| small_update(from, &r.package.version))
        };
        let n = list.rows.iter().filter(small).count();
        if n > 0 {
            let title = self.said("advice.updates", &[("n", count(n))]);
            return vec![Line { why: Some(self.word("advice.updatesWhy")), ..Line::said(title) }];
        }
        let left = list.rows.iter().any(|r| r.tickable());
        vec![Line::said(self.word(if left { "advice.updatesBig" } else { "advice.nothing" }))]
    }

    /// What has not been played for half a year, and what it takes.
    fn games_advice(&self) -> Vec<Line> {
        if self.games.found.is_none() {
            return Vec::new();
        }
        let left = prune_core::games::left_alone(&self.games.shelf, unix_ms() / 1000);
        if left.is_empty() {
            return vec![Line::said(self.word("advice.nothing"))];
        }
        let size = left.iter().filter_map(|g| g.size).sum();
        let title = self.said("advice.games", &[("n", count(left.len())), ("size", self.bytes(size).into())]);
        vec![Line { why: Some(self.word("advice.gamesWhy")), ..Line::said(title) }]
    }

    /// Nothing is ticked for them: they are the way back.
    fn restore_advice(&self) -> Vec<Line> {
        let why = Some(self.word("advice.restoreWhy"));
        vec![Line { why, ..Line::said(self.word("advice.restore")) }]
    }

    /// Every file planned is of a type it knows, so each may be ticked.
    fn organizer_advice(&self) -> Vec<Line> {
        if self.organizer.rows.is_empty() {
            return Vec::new();
        }
        let why = Some(self.word("advice.organizerWhy"));
        vec![Line { why, ..Line::said(self.word("advice.organizer")) }]
    }

    /// Off until the person turns it on: a line, and nothing done for them.
    fn scheduled_advice(&self) -> Vec<Line> {
        if self.scheduled.on() {
            return Vec::new();
        }
        let why = Some(self.word("advice.scheduledCleanWhy"));
        vec![Line { why, ..Line::said(self.word("advice.scheduledClean")) }]
    }

    /// Says where to start; nothing is switched on for the person.
    fn watch_advice(&self) -> Vec<Line> {
        if self.watch.config.daily && !self.watch.config.folders.is_empty() {
            return Vec::new();
        }
        let why = Some(self.word("advice.storageWatchWhy"));
        vec![Line { why, ..Line::said(self.word("advice.storageWatch")) }]
    }

    /// Says where to start; a report is only made when asked.
    fn report_advice(&self) -> Vec<Line> {
        if self.report.busy || self.report.report.is_some() {
            return Vec::new();
        }
        let why = Some(self.word("advice.storageReportWhy"));
        vec![Line { why, ..Line::said(self.word("advice.storageReport")) }]
    }

    /// Says where to start; nothing is ticked for the person.
    fn similar_advice(&self) -> Vec<Line> {
        if self.similar.busy || self.similar.found.is_some() {
            return Vec::new();
        }
        let why = Some(self.word("advice.similarPhotosWhy"));
        vec![Line { why, ..Line::said(self.word("advice.similarPhotos")) }]
    }

    /// Says where to start; Prune only measures.
    fn analyzer_advice(&self) -> Vec<Line> {
        if self.analyzer.busy || self.analyzer.capture.is_some() {
            return Vec::new();
        }
        let why = Some(self.word("advice.gameAnalyzerWhy"));
        vec![Line { why, ..Line::said(self.word("advice.gameAnalyzer")) }]
    }

    /// Nothing is chosen for anyone here; this only says so.
    fn fresh_advice(&self) -> Vec<Line> {
        if self.fresh.step != crate::fresh::Step::Choose {
            return Vec::new();
        }
        let why = Some(self.word("advice.freshSetupWhy"));
        vec![Line { why, ..Line::said(self.word("advice.freshSetup")) }]
    }

    fn installer_advice(&self) -> Vec<Line> {
        let programs = self.dashboard_data().programs;
        let here = |name: &str| programs.iter().any(|p| p.name.to_lowercase().contains(&name.to_lowercase()));
        let word = self.word("installer.find");
        let line = |(name, key): &(&str, &str)| {
            let spoken = format!("{word}: {name}");
            let button = Some(Button { word: word.clone(), spoken, act: Act::Search((*name).into()) });
            Line { why: Some(self.word(&format!("advice.app.{key}"))), button, ..Line::said((*name).into()) }
        };
        APPS.iter().filter(|(name, _)| !here(name)).map(line).collect()
    }

    pub(super) fn act(&mut self, act: Act) -> Task<Message> {
        match act {
            Act::Open(screen) => self.go(screen),
            // The strip has already unfolded it.
            Act::Unfold => Task::none(),
            Act::Remove(id) => self.update_inner(Message::Applications(crate::applications::Msg::RemoveLeftover(id))),
            Act::Search(name) => {
                let kind = crate::installer::Kind::Install;
                let query = self.installer_update(kind, crate::installer::Msg::Query(name));
                // Put there by the button: nobody is typing in the box.
                self.typing = false;
                Task::batch([query, self.installer_update(kind, crate::installer::Msg::Search)])
            }
            Act::TurnOff => {
                let lines = picks::lines(self.startup.list());
                let ids = lines.into_iter().map(|l| l.id).filter(|id| !self.guide.unticked.contains(id));
                let ids: Vec<String> = ids.collect();
                let switch = |id| self.startup_update(crate::startup::Msg::Toggle(id));
                Task::batch(ids.into_iter().map(switch).collect::<Vec<_>>())
            }
        }
    }
}
