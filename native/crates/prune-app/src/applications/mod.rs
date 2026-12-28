//! The Applications screen: its state, its messages and what each does.
//! Read-only in 2a: nothing here uninstalls, removes or writes anything. The
//! tools and the row actions that change the machine are drawn and inert until
//! 2b and 2c; "Folder" opens Explorer and is the one live action.
//!
//! Nothing runs before the screen is first opened (no work before the first
//! frame), no timer runs at idle, and the one poll (which programs are open,
//! 3.x: every 15 s) runs only while this screen is the one shown.
//!
//! One load runs at a time. Each is numbered; answers from a load that a
//! Retry has replaced are dropped, and a Retry while a load is still running
//! waits for it to finish before starting the next, so two loads never read
//! the machine (and write `folder-sizes.json`) at once.
//!
//! Coming back to the window after at least [`RETURN_MIN_AWAY`] away
//! re-reads what 3.x re-reads then (the list, sizes, Store apps and icons):
//! a refresh, numbered like any load, that keeps the rows on screen until
//! its answers replace them. One that finds a load running is not started.

pub(crate) mod access;
pub mod fixture;
pub mod grid;
pub mod menu;
pub mod view;
pub mod widgets;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use iced::{Point, Task};
use prune_core::programs::accounts::trace_for_program;
use prune_core::programs::hidden::{is_program_hidden, normalize_hidden_programs, program_hide_key};
use prune_core::programs::launchers::{read_steam_apps, steam_root_from};
use prune_core::programs::loader::{Stage, Table, load_all, load_basics, load_refresh};
use prune_core::programs::model::Program;
use prune_core::programs::running::{Running, running_programs};
use prune_core::programs::view::{
    Controls, Filter, Lists, SortColumn, SortState, Visible, can_batch, next_sort_state, visible,
};
use prune_core::settings::{Settings, SizeUnits};

/// The search box's id: Ctrl+K and Ctrl+F focus it (3.x's `data-app-search`).
pub const SEARCH_ID: &str = "applications-search";

/// How often the "Running" badge is refreshed while the screen is shown.
pub const RUNNING_POLL: Duration = Duration::from_secs(15);

/// How long the window has to have been away (unfocused, minimized or in the
/// tray) for coming back to re-read the list (3.x `RETURN_MIN_AWAY_MS`):
/// alt-tabbing out and straight back changes nothing worth re-reading.
pub const RETURN_MIN_AWAY: Duration = Duration::from_secs(15);

/// A stage handed across the message queue. Messages must be cloneable and a
/// stage owns its data, so it travels in a cell and is taken out once. It
/// carries the number of the load it came from (`None` for made-up data,
/// which is always taken).
#[derive(Clone)]
pub struct Delivery {
    load: Option<u64>,
    cell: Arc<Mutex<Option<Stage>>>,
}

impl std::fmt::Debug for Delivery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Delivery")
    }
}

impl Delivery {
    pub fn new(stage: Stage) -> Self {
        Delivery { load: None, cell: Arc::new(Mutex::new(Some(stage))) }
    }

    /// A stage as the load numbered `load` sends it (the tests use it to
    /// play a superseded load's late answers).
    pub fn from_load(load: u64, stage: Stage) -> Self {
        Delivery { load: Some(load), cell: Arc::new(Mutex::new(Some(stage))) }
    }

    fn take(&self) -> Option<Stage> {
        self.cell.lock().ok()?.take()
    }
}

/// The tools beside the heading, which are drawn now and work in 2b and 2c.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Hunter,
    Monitor,
    Forced,
    OtherAccounts,
}

#[derive(Debug, Clone)]
pub enum Msg {
    Stage(Delivery),
    /// The load with this number has sent its last answer.
    LoadDone(u64),
    Query(String),
    Filter(Filter),
    Sort(SortColumn),
    ClearFilters,
    ShowHidden(bool),
    Toggle(String),
    ToggleAll,
    ClearSelection,
    /// The table scrolled: offset and viewport height, in pixels.
    Scrolled(f32, f32),
    Hover(Option<String>),
    /// The pointer left this row (ignored if it is already over another:
    /// moving up, the row above is entered before this one is left).
    Unhover(String),
    FocusRow(String),
    /// An arrow key, Home or End on the focused row.
    MoveRow(RowMove),
    OpenFolder(String),
    /// Explorer was (`true`) or could not be (`false`) opened on this path.
    FolderOpened(String, bool),
    Retry,
    PollRunning,
    Running(Arc<HashMap<String, Running>>),
    /// A button that does something in a later plan.
    Inert(Tool),
    OpenQuarantine,
    /// A right-click at this point in the window: the hovered row's menu.
    OpenMenu(Point),
    /// The menu's choice at this position.
    MenuPick(usize),
    /// An arrow key, Home or End while the menu is open.
    MenuKey(RowMove),
    /// Enter while the menu is open: the choice the keyboard is on.
    MenuEnter,
    CloseMenu,
    /// A press on the menu's own padding: neither closes it nor chooses.
    MenuIgnore,
    /// Windows' Properties sheet for the program's main executable.
    Properties(String),
    CopyCommand(String),
    /// Forget the install trace of this program.
    DeleteTrace(String),
    /// The trace with this id is (`true`) or could not be (`false`) deleted.
    TraceDeleted(String, bool),
    /// Hide (`true`) or show this program in the list.
    SetHidden(String, bool),
    /// An extension row's "Copy page address".
    ManageExtension(String),
    /// An unregistered or other-account row's Remove: Forced uninstall,
    /// opened on that row's name and folder.
    RemoveLeftover(String),
    /// A Store app Windows will not remove: Windows' own installed-apps page.
    InWindows,
    /// A registry row's Uninstall: the uninstall dialog (the app opens it).
    Uninstall(String),
    /// A broken registry row's Force remove: the same dialog, forced.
    ForceRemove(String),
    /// The batch bar's Uninstall: the ticked rows that are shown.
    BatchUninstall,
    /// A removable Store app's Uninstall.
    RemoveStore(String),
    /// A Chocolatey package's or an update's Uninstall, a feature's Turn off.
    RemoveSource(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowMove {
    Up,
    Down,
    Home,
    End,
}

pub struct Applications {
    pub table: Table,
    pub lists: Lists,
    /// Programs other accounts installed, from the last scan: kept across a
    /// reload of the list (3.x holds them in a query of their own).
    pub other_users: Vec<Program>,
    pub query: String,
    pub filter: Filter,
    pub sort: SortState,
    pub show_hidden: bool,
    pub hidden: HashSet<String>,
    /// Ticked rows. Kept while a filter or search hides them, as in 3.x: a
    /// tick comes back with its row, and only the ticked rows still shown
    /// count for the batch bar (see [`Applications::selected_rows`]).
    pub selected: HashSet<String>,
    /// The row the arrow keys are on: the one Tab stop in the list.
    pub cursor: Option<String>,
    /// The cursor's row has the keyboard (an arrow key, Home or End put it
    /// there): 3.x's `focus-visible` shade and `focus-within` actions. A click
    /// or the pointer moves it off, as a click moves focus in 3.x.
    pub row_focus: bool,
    pub scroll: f32,
    pub viewport: f32,
    pub running: HashMap<String, Running>,
    pub hover: Option<String>,
    /// The right-click menu, while one is open.
    pub menu: Option<menu::Menu>,
    /// Folders Explorer could not open ("Not found" replaces the button's word).
    pub folder_missing: HashSet<String>,
    pub units: SizeUnits,
    /// Today (the LOCAL calendar day) as a day number, read once per load and
    /// whenever the screen opens.
    pub today: i64,
    pub visible: Visible,
    /// Every program's size added up: the heading's total when nothing narrows the list.
    pub all_bytes: u64,
    /// Decoded icons, as handles the renderer keeps (building one per frame would hash its pixels each time).
    pub handles: HashMap<String, widgets::IconHandle>,
    /// The registry list has arrived for the current load (empty or not).
    list_arrived: bool,
    started: bool,
    /// Only the list and its sizes were asked for so far, for the Dashboard.
    basics: bool,
    /// The screen is shown: the running poll may schedule its next turn.
    polling: bool,
    /// A `PollRunning` is waiting on its timer; there is never more than one.
    poll_scheduled: bool,
    /// The number of the current load; answers from any other are dropped.
    load: u64,
    /// The load whose thread is still running, if any.
    load_running: Option<u64>,
    /// A Retry arrived while a load was running: start once it is done.
    retry_waiting: bool,
    settings_path: PathBuf,
}

/// Today (local) as a day number.
pub fn today() -> i64 {
    #[cfg(windows)]
    {
        use windows::Win32::System::SystemInformation::GetLocalTime;
        // SAFETY: GetLocalTime takes no input and returns a plain struct.
        let t = unsafe { GetLocalTime() };
        prune_core::programs::view::day_number(i64::from(t.wYear), i64::from(t.wMonth), i64::from(t.wDay))
    }
    #[cfg(not(windows))]
    {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        (secs / 86_400) as i64
    }
}

impl Applications {
    pub fn new(settings: &Settings, settings_path: PathBuf) -> Self {
        Applications {
            table: Table::default(),
            lists: Lists::default(),
            other_users: Vec::new(),
            query: String::new(),
            filter: Filter::All,
            sort: SortState::default(),
            show_hidden: false,
            hidden: normalize_hidden_programs(settings.rest.get("hiddenPrograms")).into_iter().collect(),
            selected: HashSet::new(),
            cursor: None,
            row_focus: false,
            scroll: 0.0,
            viewport: 600.0,
            running: HashMap::new(),
            hover: None,
            menu: None,
            folder_missing: HashSet::new(),
            units: settings.size_units,
            today: today(),
            visible: Visible::default(),
            all_bytes: 0,
            handles: HashMap::new(),
            list_arrived: false,
            started: false,
            basics: false,
            polling: false,
            poll_scheduled: false,
            load: 0,
            load_running: None,
            retry_waiting: false,
            settings_path,
        }
    }

    /// First opening of the screen: start reading. Later openings only
    /// refresh what is cheap and true only now (the date, who is running).
    pub fn opened(&mut self) -> Task<Msg> {
        self.today = today();
        self.polling = true;
        if self.started {
            self.recompute();
            return self.poll_now();
        }
        self.started = true;
        // What the Dashboard read stays on screen until this answers.
        if self.basics {
            self.load += 1;
            self.recompute();
        }
        self.start_load()
    }

    /// The Dashboard needs the list and its sizes, and none of what only this
    /// screen shows. Nothing once either has been asked for.
    pub fn preload(&mut self) -> Task<Msg> {
        if self.started || self.basics {
            return Task::none();
        }
        self.basics = true;
        self.load_basics()
    }

    fn load_basics(&mut self) -> Task<Msg> {
        self.load_running = Some(self.load);
        let sizes = prune_core::programs::folder_sizes::default_path(&self.settings_path);
        load_stream(self.load, move |send| load_basics(Some(sizes), send))
    }

    /// Every program there is and every size it will have have been read.
    pub fn sizes_settled(&self) -> bool {
        self.table.sizes_settled()
    }

    /// The window came forward after `away`: who is running is read again
    /// while the screen is shown, and after a real absence the list is
    /// refreshed (3.x keeps the screen mounted once visited, so this holds
    /// on any screen once this one has been opened).
    pub fn returned(&mut self, away: Duration) -> Task<Msg> {
        let poll = if self.started && self.polling { self.poll_now() } else { Task::none() };
        if away < RETURN_MIN_AWAY {
            return poll;
        }
        Task::batch([poll, self.refresh()])
    }

    /// Re-reads the list, sizes, Store apps and icons, keeping the rows on
    /// screen until the answers land. Nothing before the first opening, and
    /// nothing while a load runs (it is reading the machine now anyway).
    pub fn refresh(&mut self) -> Task<Msg> {
        if !(self.started || self.basics) || self.load_running.is_some() || self.retry_waiting {
            return Task::none();
        }
        self.load += 1;
        self.today = today();
        self.recompute();
        if !self.started {
            return self.load_basics();
        }
        self.load_running = Some(self.load);
        let sizes = prune_core::programs::folder_sizes::default_path(&self.settings_path);
        let (load, traces) = (self.load, self.traces_root());
        load_stream(load, move |send| load_refresh(Some(sizes), traces, send))
    }

    /// The number of the current load (each Retry or refresh takes the next).
    pub fn load_number(&self) -> u64 {
        self.load
    }

    /// The screen was left: the poll stops at its next tick.
    pub fn left(&mut self) {
        self.polling = false;
        self.hover = None;
        self.row_focus = false;
    }

    /// Whether a load's thread is still running.
    pub fn load_running(&self) -> bool {
        self.load_running.is_some()
    }

    /// Whether the running poll is waiting on its timer.
    pub fn poll_scheduled(&self) -> bool {
        self.poll_scheduled
    }

    /// Whether the registry read has answered for the current load.
    pub fn list_arrived(&self) -> bool {
        self.list_arrived
    }

    /// Where the install monitor keeps its records.
    fn traces_root(&self) -> std::path::PathBuf {
        self.settings_path.parent().map_or_else(|| "install-traces".into(), |d| d.join("install-traces"))
    }

    fn start_load(&mut self) -> Task<Msg> {
        self.load_running = Some(self.load);
        let sizes = prune_core::programs::folder_sizes::default_path(&self.settings_path);
        let traces = self.traces_root();
        load_stream(self.load, move |send| load_all(Some(sizes), traces, send))
    }

    fn poll_now(&mut self) -> Task<Msg> {
        if !self.list_arrived {
            return Task::none();
        }
        let programs = self.lists.programs.clone();
        // 3.x reads Steam's libraries on every poll too (`getRunningPrograms`).
        blocking(move || {
            let steam = read_steam_apps(steam_root_from(&programs).as_deref());
            Msg::Running(Arc::new(running_programs(&programs, &steam)))
        })
    }

    /// Fills the screen with made-up data, for `--render-screens` and tests:
    /// no thread is started and nothing is read from this machine.
    pub fn load_fixture(&mut self, f: fixture::Fixture) {
        if f == fixture::Fixture::None {
            return;
        }
        self.started = true;
        // Stands in for the load `opened` would have started.
        self.load_running = None;
        for delivery in fixture::deliveries(f, self.today) {
            let _ = self.update(Msg::Stage(delivery));
        }
        match f {
            fixture::Fixture::NothingMatches => {
                let _ = self.update(Msg::Query("zzz".into()));
            }
            fixture::Fixture::Selected => {
                let ids: Vec<String> = self.selectable().iter().take(2).map(|p| p.id.clone()).collect();
                for id in ids {
                    let _ = self.update(Msg::Toggle(id));
                }
            }
            _ => {}
        }
    }

    /// Hides or shows every row with this hide key, and drops a hidden row
    /// from the ticked ones: ticking it, hiding it and showing hidden again
    /// must not bring back a tick nobody saw being kept.
    pub fn set_hidden(&mut self, key: &str, hide: bool) {
        if hide {
            self.hidden.insert(key.to_owned());
            let gone: Vec<String> = self
                .all_programs()
                .filter(|p| program_hide_key(p).as_deref() == Some(key))
                .map(|p| p.id.clone())
                .collect();
            for id in gone {
                self.selected.remove(&id);
            }
        } else {
            self.hidden.remove(key);
        }
        self.menu = None;
        self.recompute();
    }

    /// Every program there is, whatever filter or search is showing: what
    /// matching a window or a trace to a program has to look through.
    /// This account's programs, whatever filter or search is on.
    pub fn programs(&self) -> &[Program] {
        &self.lists.programs
    }

    pub fn all_programs(&self) -> impl Iterator<Item = &Program> {
        self.lists.programs.iter().chain(self.lists.other_users.iter())
    }

    /// The programs a scan of the other accounts found (all of them, or none).
    pub fn set_other_users(&mut self, programs: Vec<Program>) {
        self.other_users = programs.clone();
        self.lists.other_users = programs;
        self.recompute();
    }

    pub fn recompute(&mut self) {
        let c = Controls {
            filter: self.filter,
            query: &self.query,
            sort: self.sort,
            show_hidden: self.show_hidden,
            hidden: &self.hidden,
            today: self.today,
        };
        self.visible = visible(&self.lists, &c);
        self.all_bytes = self.lists.programs.iter().filter_map(|p| p.size_bytes).sum();
        // With nothing hidden left in view the toggle disappears, and so does
        // its state: otherwise the next program hidden would stay on screen.
        // (Nothing hidden is in view, so the rows are the same either way.)
        if self.visible.hidden_count == 0 {
            self.show_hidden = false;
        }
    }

    fn keep_handles(&mut self, stage: &Stage) {
        use prune_core::programs::icons::RowIcon;
        let raster = |i: &prune_core::programs::icons::IconImage| {
            widgets::IconHandle::Raster(iced::widget::image::Handle::from_rgba(i.width, i.height, i.rgba.clone()))
        };
        match stage {
            Stage::ProgramIcons(map) => {
                for (id, i) in map {
                    self.handles.insert(id.clone(), raster(i));
                }
            }
            Stage::PackageIcons(map) => {
                for (id, icon) in map {
                    // A program's own icon wins (3.x: `{ ...packageIcons, ...programIcons }`).
                    if self.table.program_icons.contains_key(id) {
                        continue;
                    }
                    let handle = match icon {
                        RowIcon::Raster(i) => raster(i),
                        RowIcon::Svg(bytes) => {
                            widgets::IconHandle::Svg(iced::widget::svg::Handle::from_memory(bytes.clone()))
                        }
                    };
                    self.handles.insert(id.clone(), handle);
                }
            }
            _ => {}
        }
    }

    pub fn list(&self) -> &[Program] {
        self.lists.list_for(self.filter)
    }

    /// Whether the rows are from the programs list (not extensions, folders,
    /// Windows' items or other accounts).
    pub fn showing_programs(&self) -> bool {
        std::ptr::eq(self.list(), self.lists.programs.as_slice())
    }

    /// The rows in display order.
    pub fn rows(&self) -> impl Iterator<Item = &Program> {
        let list = self.list();
        self.visible.rows.iter().map(move |&i| &list[i])
    }

    /// The ticked rows that are still shown: what a batch would act on.
    pub fn selected_rows(&self) -> Vec<&Program> {
        self.rows().filter(|p| self.selected.contains(&p.id)).collect()
    }

    /// Rows "Select all" would tick: eligible, and never a hidden one even
    /// with Show hidden on (hiding is "leave this out", and the header box is
    /// the one control that acts on rows without anyone looking at each).
    pub fn selectable(&self) -> Vec<&Program> {
        self.rows()
            .filter(|p| can_batch(p) && !prune_core::programs::hidden::is_program_hidden(p, &self.hidden))
            .collect()
    }

    pub fn all_selected(&self) -> bool {
        let sel = self.selectable();
        !sel.is_empty() && sel.iter().all(|p| self.selected.contains(&p.id))
    }

    /// Each shown row's height in display order, its divider included (3.x's
    /// `divide-y`: a 1 px rule above every row but the first).
    pub fn row_heights(&self) -> Vec<f32> {
        self.rows().enumerate().map(|(i, p)| grid::row_height(p) + if i == 0 { 0.0 } else { 1.0 }).collect()
    }

    /// Brings the row the keyboard is on into view.
    fn scroll_to_cursor(&self) -> Task<Msg> {
        let Some(cursor) = self.cursor.as_deref() else { return Task::none() };
        let heights = self.row_heights();
        let mut top = 0.0;
        for (program, height) in self.rows().zip(heights) {
            if program.id == cursor {
                let target = if top < self.scroll {
                    top
                } else if top + height > self.scroll + self.viewport {
                    top + height - self.viewport
                } else {
                    return Task::none();
                };
                return iced::widget::operation::scroll_to(
                    view::TABLE_ID,
                    iced::widget::scrollable::AbsoluteOffset { x: None, y: Some(target) },
                );
            }
            top += height;
        }
        Task::none()
    }

    /// The row that has the keyboard, if one does (shaded, its actions shown).
    pub fn keyboard_row(&self) -> Option<&str> {
        self.cursor.as_deref().filter(|_| self.row_focus)
    }

    /// Keyboard focus left the rows: a click anywhere, or the search box.
    pub fn blur_row(&mut self) {
        self.row_focus = false;
    }

    /// The one row in the Tab order: the cursor's, or the first.
    pub fn tab_stop(&self) -> Option<&str> {
        let mut rows = self.rows();
        let first = rows.next().map(|p| p.id.as_str());
        match self.cursor.as_deref() {
            Some(c) if self.rows().any(|p| p.id == c) => Some(c),
            _ => first,
        }
    }

    pub fn update(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::Stage(delivery) => {
                if delivery.load.is_some_and(|n| n != self.load) {
                    return Task::none();
                }
                if let Some(stage) = delivery.take() {
                    self.keep_handles(&stage);
                    let list_arrived = matches!(stage, Stage::List(_));
                    self.table.apply(stage);
                    self.lists = self.table.lists();
                    self.lists.other_users = self.other_users.clone();
                    self.recompute();
                    if list_arrived {
                        self.list_arrived = true;
                        // For the Dashboard nobody asks who is running.
                        if self.polling {
                            return self.poll_now();
                        }
                    }
                }
            }
            Msg::LoadDone(n) => {
                if self.load_running == Some(n) {
                    self.load_running = None;
                }
                // A load that ended without ever answering (its thread died)
                // is a failed read, not a screen that loads forever.
                if n == self.load && self.table.loading() {
                    self.table
                        .apply(Stage::Failed("list", prune_core::programs::loader::LIST_NEVER_ARRIVED.to_owned()));
                }
                if self.retry_waiting {
                    self.retry_waiting = false;
                    return self.start_load();
                }
            }
            Msg::Query(q) => {
                self.query = q;
                self.recompute();
            }
            Msg::Filter(f) => {
                self.filter = f;
                self.recompute();
            }
            Msg::Sort(column) => {
                self.sort = next_sort_state(self.sort, column);
                self.recompute();
            }
            Msg::ClearFilters => {
                self.query.clear();
                self.filter = Filter::All;
                self.recompute();
            }
            Msg::ShowHidden(on) => {
                self.show_hidden = on;
                self.recompute();
            }
            Msg::Toggle(id) => {
                // A row that may not be ticked cannot be ticked by hand either.
                if !self.selected.remove(&id) && self.rows().any(|p| p.id == id && can_batch(p)) {
                    self.selected.insert(id);
                }
            }
            Msg::ToggleAll => {
                let all = self.all_selected();
                let ids: Vec<String> = self.selectable().iter().map(|p| p.id.clone()).collect();
                for id in ids {
                    if all {
                        self.selected.remove(&id);
                    } else {
                        self.selected.insert(id);
                    }
                }
            }
            Msg::ClearSelection => self.selected.clear(),
            Msg::Scrolled(y, h) => {
                self.scroll = y;
                self.viewport = h;
                // The menu is anchored to a point the rows have just moved from.
                self.menu = None;
            }
            Msg::OpenMenu(at) => {
                let found = self.hover.as_deref().and_then(|id| self.rows().find(|p| p.id == id));
                self.menu = found.and_then(|p| {
                    let traced = self.showing_programs() && trace_for_program(p, &self.table.traces).is_some();
                    menu::Menu::new(p, at, traced, is_program_hidden(p, &self.hidden))
                });
            }
            Msg::MenuKey(m) => {
                if let Some(menu) = &mut self.menu {
                    menu.step(m);
                }
            }
            Msg::MenuEnter => {
                if let Some(i) = self.menu.as_ref().and_then(|m| m.focused) {
                    return self.update(Msg::MenuPick(i));
                }
            }
            Msg::MenuPick(i) => {
                let Some(menu) = self.menu.take() else { return Task::none() };
                let program = self.all_programs().find(|p| p.id == menu.id);
                if let (Some(item), Some(program)) = (menu.items.get(i), program) {
                    return Task::done(item.action.message(program));
                }
            }
            Msg::CloseMenu => self.menu = None,
            Msg::MenuIgnore => {}
            Msg::TraceDeleted(id, true) => self.table.traces.retain(|t| t.id != id),
            Msg::TraceDeleted(_, false) => {}
            Msg::Hover(id) => {
                if id.is_some() {
                    self.row_focus = false;
                }
                self.hover = id;
            }
            Msg::Unhover(id) => {
                if self.hover.as_deref() == Some(id.as_str()) {
                    self.hover = None;
                }
            }
            Msg::FocusRow(id) => self.cursor = Some(id),
            Msg::MoveRow(m) => {
                let ids: Vec<&str> = self.rows().map(|p| p.id.as_str()).collect();
                if ids.is_empty() {
                    return Task::none();
                }
                let at = self.tab_stop().and_then(|c| ids.iter().position(|i| *i == c)).unwrap_or(0);
                let to = match m {
                    RowMove::Home => 0,
                    RowMove::End => ids.len() - 1,
                    RowMove::Up => at.saturating_sub(1),
                    RowMove::Down => (at + 1).min(ids.len() - 1),
                };
                self.cursor = Some(ids[to].to_owned());
                self.row_focus = true;
                return self.scroll_to_cursor();
            }
            Msg::OpenFolder(path) => {
                // Off the UI thread: a folder on a disconnected network or
                // mapped drive can take seconds to answer.
                return blocking(move || {
                    let opened = open_folder(&path);
                    Msg::FolderOpened(path, opened)
                });
            }
            Msg::FolderOpened(path, opened) => {
                if opened {
                    self.folder_missing.remove(&path);
                } else {
                    self.folder_missing.insert(path);
                }
            }
            Msg::Retry => {
                self.load += 1;
                self.table = Table::default();
                self.lists = Lists::default();
                self.handles.clear();
                self.list_arrived = false;
                self.today = today();
                self.recompute();
                if self.load_running.is_some() {
                    self.retry_waiting = true;
                    return Task::none();
                }
                return self.start_load();
            }
            Msg::PollRunning => {
                self.poll_scheduled = false;
                // The chain ends when the screen is left; it starts again on opening.
                if !self.polling {
                    return Task::none();
                }
                return self.poll_now();
            }
            Msg::Running(map) => {
                self.running = (*map).clone();
                if self.polling && !self.poll_scheduled {
                    self.poll_scheduled = true;
                    return after(RUNNING_POLL, Msg::PollRunning);
                }
            }
            // The app opens these dialogs over the page.
            Msg::Inert(_)
            | Msg::OpenQuarantine
            | Msg::Properties(_)
            | Msg::CopyCommand(_)
            | Msg::DeleteTrace(_)
            | Msg::SetHidden(..)
            | Msg::ManageExtension(_)
            | Msg::RemoveLeftover(_)
            | Msg::Uninstall(_)
            | Msg::ForceRemove(_)
            | Msg::BatchUninstall
            | Msg::RemoveStore(_)
            | Msg::RemoveSource(_) => {}
            // Starting Explorer returns at once; nothing to wait for.
            Msg::InWindows => {
                open_installed_apps_settings();
            }
        }
        Task::none()
    }
}

/// What Explorer is given for a path (3.x `resolveReveal`): only somewhere
/// that exists (Explorer given a missing path opens Documents, which looks
/// random), a folder opened, a file shown selected in its folder. `None` for
/// a path that is gone or blank.
pub fn reveal_args(target: &str) -> Option<Vec<String>> {
    let path = target.trim();
    let path = path.strip_prefix('"').unwrap_or(path);
    let path = path.strip_suffix('"').unwrap_or(path);
    if path.is_empty() {
        return None;
    }
    let meta = std::fs::metadata(path).ok()?;
    Some(if meta.is_dir() { vec![path.to_owned()] } else { vec!["/select,".to_owned(), path.to_owned()] })
}

/// Opens Explorer on a folder. A path that is gone says so on its button
/// ("Not found"), which usually means the entry is stale. Explorer is given
/// the path as an argument, never through a shell, and from the folder
/// Windows reports as its own rather than found on PATH or read from `SystemRoot`.
pub fn open_folder(path: &str) -> bool {
    let Some(args) = reveal_args(path) else { return false };
    let Some(windows) = prune_core::system::windows_directory() else { return false };
    // Explorer exits non-zero even when it worked (it hands the request to
    // the running shell), so only a failure to start it counts.
    std::process::Command::new(windows.join("explorer.exe")).args(args).spawn().is_ok()
}

/// Windows' installed-apps page (3.x `openInstalledAppsSettings`): a fixed
/// address, nothing interpolated, opened through Explorer, which is what
/// resolves a `ms-settings:` address to the Settings app.
pub fn open_installed_apps_settings() -> bool {
    let Some(windows) = prune_core::system::windows_directory() else { return false };
    std::process::Command::new(windows.join("explorer.exe")).arg("ms-settings:appsfeatures").spawn().is_ok()
}

/// Runs `f` off the UI thread and hands back its message.
pub fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Task<T> {
    Task::future(async move {
        let (tx, rx) = iced::futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let _ = tx.send(f());
        });
        rx.await.ok()
    })
    .and_then(Task::done)
}

/// `message` after `delay`, without a timer subscription.
pub fn after(delay: Duration, message: Msg) -> Task<Msg> {
    blocking(move || {
        std::thread::sleep(delay);
        message
    })
}

/// Starts a staged load (the whole read, or a refresh) on its own thread and
/// turns each answer into a message, then says the load is done. The loader's
/// `send` ignores a closed queue (the app is quitting): it never panics on the
/// loader's threads.
fn load_stream(load: u64, read: impl FnOnce(&(dyn Fn(Stage) + Sync)) + Send + 'static) -> Task<Msg> {
    use iced::futures::{SinkExt, StreamExt, channel::mpsc};
    let stream = iced::stream::channel(32, async move |mut out: mpsc::Sender<Msg>| {
        let (tx, mut rx) = mpsc::unbounded::<Stage>();
        std::thread::spawn(move || {
            read(&|stage| {
                let _ = tx.unbounded_send(stage);
            });
        });
        while let Some(stage) = rx.next().await {
            if out.send(Msg::Stage(Delivery::from_load(load, stage))).await.is_err() {
                return;
            }
        }
        let _ = out.send(Msg::LoadDone(load)).await;
    });
    Task::run(stream, |m| m)
}
