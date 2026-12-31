//! What the screen knows and what each message does to it. Two screens keep a
//! list like this: apps to put on the PC, and newer versions of those on it.
use prune_core::popular::{APPS, App, Category};
use prune_core::winget::{Details, Outcome, Package, Source, small_update};

/// How many publishers are asked for at once.
const AT_ONCE: usize = 4;

/// How many of a group's apps are on screen before it is unfolded.
const FIRST: usize = 8;

/// The button under a long group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fold {
    pub open: bool,
    /// Apps in the group.
    pub total: usize,
}

/// What the list is for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Install,
    Update,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Idle,
    /// Its turn to be installed has not come.
    Waiting,
    Installing,
    Installed,
    Already,
    Failed(String),
}

impl Status {
    /// It is on this PC now.
    pub fn there(&self) -> bool {
        matches!(self, Status::Installed | Status::Already)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub package: Package,
    /// The version on this PC, where the row is a newer one of it.
    pub from: Option<String>,
    /// `None` until winget has answered.
    pub details: Option<Details>,
    pub ticked: bool,
    pub status: Status,
    /// Chosen among the popular apps: kept through a search, and ticked as
    /// soon as its publisher is there to see.
    pub picked: bool,
}

impl Row {
    fn new(package: Package) -> Self {
        Row { package, from: None, details: None, ticked: false, status: Status::Idle, picked: false }
    }

    /// What it is, is on screen (its publisher, or what is installed of it),
    /// and there is something to do.
    pub fn tickable(&self) -> bool {
        (self.details.is_some() || self.from.is_some()) && !self.status.there()
    }

    /// An update that stays within its main version: the one Prune would take.
    pub fn recommended(&self) -> bool {
        self.tickable() && self.from.as_deref().is_some_and(|from| small_update(from, &self.package.version))
    }

    /// The one that would be installed, else the one that was saved or found.
    pub fn version(&self) -> &str {
        self.details.as_ref().and_then(|d| d.version.as_deref()).unwrap_or(&self.package.version)
    }
}

/// How an install run ended.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Done {
    pub installed: usize,
    pub failed: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    /// Whether winget is on this PC.
    Looked(bool),
    Query(String),
    Search,
    Found(u64, Result<Vec<Package>, String>),
    Shown(u64, Package, Details),
    /// Ask winget what is newer.
    Check,
    /// Each newer one, with the version installed now.
    Checked(u64, Result<Vec<(Package, String)>, String>),
    /// A list saved earlier, from here or by winget itself.
    Open,
    /// Its file name and what is in it; `None` when no file was chosen.
    Opened(Result<Option<(String, Vec<Package>)>, String>),
    Save,
    Saved(Result<Option<(String, usize)>, String>),
    Tick(Package),
    TickAll,
    /// Tick the rows marked Recommended, and no others.
    Recommended,
    /// Show what is about to happen.
    Ask,
    Cancel,
    Install,
    Installed(Package, Outcome),
    /// After the one being installed.
    Stop,
    /// One of the popular apps, pressed: chosen, or put back.
    Pick(Package),
    /// Put back everything chosen.
    Clear,
    Category(Option<Category>),
    /// Show all of a long group, or its first few again.
    Unfold(Category),
    /// From a search or a list to the popular apps.
    Back,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    Done(Done),
    Saved { name: String, count: usize },
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    Look,
    Search(u64, String),
    Show(u64, Package),
    Check(u64),
    Upgrade(Package),
    PickList,
    PickSave,
    Install(Package),
    Say(Said),
}

#[derive(Debug, Default)]
pub struct Installer {
    pub kind: Kind,
    /// Recommended has ticked this answer once.
    pub advised: bool,
    /// `None` until it was looked for.
    pub winget: Option<bool>,
    pub query: String,
    pub rows: Vec<Row>,
    /// There was a search or a list, so that no rows means none were found.
    pub answered: bool,
    pub searching: bool,
    /// A file dialog is up, or winget is writing the list.
    pub filing: bool,
    pub asking: bool,
    pub problem: Option<String>,
    /// The popular apps are narrowed to these.
    pub category: Option<Category>,
    unfolded: Vec<Category>,
    generation: u64,
    /// The first row whose publisher was not asked for.
    next: usize,
    run: Done,
    was_opened: bool,
}

impl Installer {
    /// An install run is going: the list stays as it is.
    pub fn installing(&self) -> bool {
        self.rows.iter().any(|r| r.status == Status::Installing)
    }

    /// winget can be asked for something new.
    pub fn ready(&self) -> bool {
        self.winget == Some(true) && !self.installing()
    }

    /// The ticked ones that an install would take.
    pub fn chosen(&self) -> usize {
        self.rows.iter().filter(|r| r.ticked && r.tickable()).count()
    }

    /// The screen as it first is, for a look at it before it is added.
    pub fn preview() -> Self {
        Installer { winget: Some(true), ..Self::default() }
    }

    /// The popular apps are on screen: nothing was searched for or opened.
    pub fn browsing(&self) -> bool {
        self.kind == Kind::Install && !self.answered && !self.searching
    }

    /// An install run is going, or has left something to read.
    pub fn ran(&self) -> bool {
        self.rows.iter().any(|r| r.status != Status::Idle)
    }

    pub fn picked(&self, package: &Package) -> bool {
        self.rows.iter().any(|r| r.picked && r.package.id == package.id && r.package.source == package.source)
    }

    /// The popular apps of a group as they are on screen: those that match
    /// what is typed; in a folded group the first few, and what was picked.
    pub fn shown(&self, category: Category) -> (Vec<&'static App>, Option<Fold>) {
        if self.category.is_some_and(|on| on != category) {
            return (Vec::new(), None);
        }
        // Without the spaces, so that "vscode" finds VS Code.
        let close = |words: &str| words.to_lowercase().replace(' ', "");
        let typed = close(&self.query);
        let has = |words: &str| close(words).contains(&typed);
        let mut apps: Vec<&App> = APPS.iter().filter(|a| a.category == category).collect();
        if !typed.is_empty() {
            apps.retain(|a| has(a.name));
            return (apps, None);
        }
        // A group asked for by itself is what was asked for.
        if self.category.is_some() || apps.len() <= FIRST {
            return (apps, None);
        }
        let fold = Fold { open: self.unfolded.contains(&category), total: apps.len() };
        if !fold.open {
            let mut at = 0;
            apps.retain(|a| {
                at += 1;
                at <= FIRST || self.picked(&a.package())
            });
        }
        (apps, Some(fold))
    }

    /// The list of newer versions.
    pub fn updates() -> Self {
        Installer { kind: Kind::Update, ..Self::default() }
    }

    /// The same with made-up apps.
    pub fn preview_updates() -> Self {
        let rows = [("Sample Editor", "4.1", "4.2"), ("Sample Player", "1.9", "2.0")].map(|(name, from, to)| {
            let id = name.replace(' ', ".");
            let package = Package { id, name: name.into(), version: to.into(), source: Source::Winget };
            Row { from: Some(from.into()), ticked: from.starts_with('4'), ..Row::new(package) }
        });
        Installer { winget: Some(true), rows: rows.into(), answered: true, ..Self::updates() }
    }

    /// Whether Recommended is offered, and would change the ticks.
    pub fn advice(&self) -> Option<bool> {
        let offered = self.kind == Kind::Update && self.rows.iter().any(Row::recommended);
        offered.then(|| self.rows.iter().any(|r| r.recommended() != r.ticked))
    }

    /// Ticks the updates that stay within their main version.
    pub fn tick_small(&mut self) {
        for row in &mut self.rows {
            row.ticked |= row.recommended();
        }
    }

    fn check(&mut self) -> Vec<Effect> {
        if !self.ready() || self.searching {
            return Vec::new();
        }
        self.generation += 1;
        (self.searching, self.problem, self.asking) = (true, None, false);
        vec![Effect::Check(self.generation)]
    }

    /// The screen was opened.
    pub fn opened(&mut self) -> Vec<Effect> {
        if self.was_opened {
            return Vec::new();
        }
        self.was_opened = true;
        vec![Effect::Look]
    }

    /// The screen was left: a question is not come back to. An install carries on.
    pub fn left(&mut self) {
        self.asking = false;
    }

    fn row(&mut self, p: &Package) -> Option<&mut Row> {
        self.rows.iter_mut().find(|r| r.package.id == p.id && r.package.source == p.source)
    }

    /// The next one for winget to take.
    fn start(&self, package: Package) -> Effect {
        match self.kind {
            Kind::Install => Effect::Install(package),
            Kind::Update => Effect::Upgrade(package),
        }
    }

    /// New rows, and the first few publishers asked for. What was picked
    /// stays, after what was found.
    fn list(&mut self, packages: Vec<Package>) -> Vec<Effect> {
        let mut picks: Vec<Row> = std::mem::take(&mut self.rows).into_iter().filter(|r| r.picked).collect();
        self.rows = packages.into_iter().map(Row::new).collect();
        for row in &mut self.rows {
            let same = |p: &Row| p.package.id == row.package.id && p.package.source == row.package.source;
            if let Some(at) = picks.iter().position(same) {
                *row = picks.remove(at);
            }
        }
        self.rows.append(&mut picks);
        self.answered = true;
        self.asking = false;
        self.next = 0;
        (0..AT_ONCE).filter_map(|_| self.ask_next()).collect()
    }

    fn ask_next(&mut self) -> Option<Effect> {
        while self.rows.get(self.next).is_some_and(|r| r.details.is_some()) {
            self.next += 1;
        }
        let package = self.rows.get(self.next)?.package.clone();
        self.next += 1;
        Some(Effect::Show(self.generation, package))
    }

    /// The next waiting one, or the end of the run.
    fn advance(&mut self) -> Vec<Effect> {
        match self.rows.iter_mut().find(|r| r.status == Status::Waiting) {
            Some(row) => {
                row.status = Status::Installing;
                let package = row.package.clone();
                vec![self.start(package)]
            }
            None => vec![Effect::Say(Said::Done(std::mem::take(&mut self.run)))],
        }
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Looked(there) => {
                self.winget = Some(there);
                // Opening the list of newer versions is asking for it.
                match self.kind {
                    Kind::Update => self.check(),
                    Kind::Install => Vec::new(),
                }
            }
            Msg::Check => self.check(),
            Msg::Checked(number, result) => {
                if number != self.generation || !self.searching {
                    return Vec::new();
                }
                self.searching = false;
                match result {
                    Ok(found) => {
                        let row = |(package, from)| Row { from: Some(from), ..Row::new(package) };
                        self.rows = found.into_iter().map(row).collect();
                        (self.answered, self.asking, self.advised) = (true, false, false);
                        Vec::new()
                    }
                    Err(why) => self.failed(why),
                }
            }
            Msg::Query(words) => {
                self.query = words;
                Vec::new()
            }
            Msg::Search => {
                let words = self.query.trim();
                if !self.ready() || words.is_empty() {
                    return Vec::new();
                }
                let words = words.to_owned();
                self.generation += 1;
                (self.searching, self.problem, self.asking) = (true, None, false);
                vec![Effect::Search(self.generation, words)]
            }
            Msg::Found(number, result) => {
                if number != self.generation || !self.searching {
                    return Vec::new();
                }
                self.searching = false;
                match result {
                    Ok(packages) => self.list(packages),
                    Err(why) => self.failed(why),
                }
            }
            Msg::Shown(number, package, details) => {
                let current = number == self.generation;
                // A pick outlives the search it was made beside.
                if let Some(row) = self.row(&package).filter(|r| current || r.picked) {
                    let first = row.details.is_none();
                    row.details = Some(details);
                    row.ticked |= first && row.picked && row.status == Status::Idle;
                }
                // Picks are asked about one by one; a list, a few at a time.
                match current && !self.browsing() {
                    true => self.ask_next().into_iter().collect(),
                    false => Vec::new(),
                }
            }
            Msg::Pick(package) => {
                if !self.ready() {
                    return Vec::new();
                }
                if self.picked(&package) {
                    self.rows.retain(|r| r.package.id != package.id || r.status.there());
                    self.asking &= self.chosen() > 0;
                    return Vec::new();
                }
                self.rows.push(Row { picked: true, ..Row::new(package.clone()) });
                vec![Effect::Show(self.generation, package)]
            }
            Msg::Clear => {
                if !self.installing() {
                    self.rows.retain(|r| !r.picked);
                    self.asking = false;
                }
                Vec::new()
            }
            Msg::Category(category) => {
                self.category = category;
                Vec::new()
            }
            Msg::Unfold(category) => {
                match self.unfolded.iter().position(|c| *c == category) {
                    Some(at) => {
                        self.unfolded.remove(at);
                    }
                    None => self.unfolded.push(category),
                }
                Vec::new()
            }
            Msg::Back => {
                if !self.installing() {
                    self.generation += 1;
                    self.rows.retain(|r| r.picked && !r.status.there());
                    self.rows.iter_mut().for_each(|r| r.status = Status::Idle);
                    (self.answered, self.searching, self.asking) = (false, false, false);
                    (self.problem, self.next) = (None, 0);
                    self.query.clear();
                }
                Vec::new()
            }
            Msg::Open => self.file(Effect::PickList),
            Msg::Save => self.file(Effect::PickSave),
            Msg::Opened(result) => {
                self.filing = false;
                match result {
                    Ok(Some((_, packages))) if !self.installing() => {
                        self.generation += 1;
                        self.searching = false;
                        self.list(packages)
                    }
                    Ok(_) => Vec::new(),
                    Err(why) => self.failed(why),
                }
            }
            Msg::Saved(result) => {
                self.filing = false;
                match result {
                    Ok(Some((name, count))) => vec![Effect::Say(Said::Saved { name, count })],
                    Ok(None) => Vec::new(),
                    Err(why) => self.failed(why),
                }
            }
            Msg::Tick(package) => {
                let free = !self.installing();
                if let Some(row) = self.row(&package).filter(|r| free && r.tickable()) {
                    row.ticked = !row.ticked;
                }
                self.asking &= self.chosen() > 0;
                Vec::new()
            }
            Msg::TickAll => {
                if !self.installing() {
                    self.rows.iter_mut().filter(|r| r.tickable()).for_each(|r| r.ticked = true);
                }
                Vec::new()
            }
            Msg::Recommended => {
                if !self.installing() {
                    self.rows.iter_mut().for_each(|r| r.ticked = r.recommended());
                    self.asking = false;
                }
                Vec::new()
            }
            Msg::Ask => {
                self.asking = self.ready() && self.chosen() > 0;
                Vec::new()
            }
            Msg::Cancel => {
                self.asking = false;
                Vec::new()
            }
            Msg::Install => {
                if !self.asking || !self.ready() {
                    return Vec::new();
                }
                (self.asking, self.problem, self.run) = (false, None, Done::default());
                for row in self.rows.iter_mut().filter(|r| r.ticked && r.tickable()) {
                    row.status = Status::Waiting;
                }
                self.advance()
            }
            Msg::Installed(package, outcome) => {
                let Some(row) = self.row(&package).filter(|r| r.status == Status::Installing) else {
                    return Vec::new();
                };
                row.status = match outcome {
                    Outcome::Installed => Status::Installed,
                    Outcome::Already => Status::Already,
                    Outcome::Failed(why) => Status::Failed(why),
                };
                // A failed one stays ticked, to be tried again.
                if row.status.there() {
                    row.ticked = false;
                    self.run.installed += 1;
                } else {
                    self.run.failed += 1;
                }
                self.advance()
            }
            Msg::Stop => {
                for row in self.rows.iter_mut().filter(|r| r.status == Status::Waiting) {
                    row.status = Status::Idle;
                }
                Vec::new()
            }
        }
    }

    fn file(&mut self, effect: Effect) -> Vec<Effect> {
        if !self.ready() || self.filing {
            return Vec::new();
        }
        (self.filing, self.problem, self.asking) = (true, None, false);
        vec![effect]
    }

    fn failed(&mut self, why: String) -> Vec<Effect> {
        self.problem = Some(why.clone());
        vec![Effect::Say(Said::Failed(why))]
    }
}
