//! What the screen knows and what each message does to it.
use prune_core::winget::{Details, Outcome, Package, Source};

/// How many publishers are asked for at once.
const AT_ONCE: usize = 4;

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
    /// `None` until winget has answered.
    pub details: Option<Details>,
    pub ticked: bool,
    pub status: Status,
}

impl Row {
    fn new(package: Package) -> Self {
        Row { package, details: None, ticked: false, status: Status::Idle }
    }

    /// The publisher is on screen, and there is something to install.
    pub fn tickable(&self) -> bool {
        self.details.is_some() && !self.status.there()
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
    /// A list saved earlier, from here or by winget itself.
    Open,
    /// Its file name and what is in it; `None` when no file was chosen.
    Opened(Result<Option<(String, Vec<Package>)>, String>),
    Save,
    Saved(Result<Option<(String, usize)>, String>),
    Tick(Package),
    TickAll,
    /// Show what is about to happen.
    Ask,
    Cancel,
    Install,
    Installed(Package, Outcome),
    /// After the one being installed.
    Stop,
    /// The screen with made-up apps, to see it before switching it on.
    Preview,
    SwitchOn,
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
    PickList,
    PickSave,
    Install(Package),
    SwitchOn,
    Say(Said),
}

#[derive(Debug, Default)]
pub struct Installer {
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
    /// Made-up apps are showing: winget is not asked anything.
    pub sample: bool,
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
        self.winget == Some(true) && !self.sample && !self.installing()
    }

    /// The ticked ones that an install would take.
    pub fn chosen(&self) -> usize {
        self.rows.iter().filter(|r| r.ticked && r.tickable()).count()
    }

    /// The screen was opened.
    pub fn opened(&mut self) -> Vec<Effect> {
        if self.sample || self.was_opened {
            return Vec::new();
        }
        self.was_opened = true;
        vec![Effect::Look]
    }

    /// The screen was left: a preview is put away. An install carries on.
    pub fn left(&mut self) {
        self.asking = false;
        if self.sample {
            *self = Installer { generation: self.generation, ..Self::default() };
        }
    }

    fn row(&mut self, p: &Package) -> Option<&mut Row> {
        self.rows.iter_mut().find(|r| r.package.id == p.id && r.package.source == p.source)
    }

    /// New rows, and the first few publishers asked for.
    fn list(&mut self, packages: Vec<Package>) -> Vec<Effect> {
        self.rows = packages.into_iter().map(Row::new).collect();
        self.answered = true;
        self.asking = false;
        self.next = 0;
        (0..AT_ONCE).filter_map(|_| self.ask_next()).collect()
    }

    fn ask_next(&mut self) -> Option<Effect> {
        let package = self.rows.get(self.next)?.package.clone();
        self.next += 1;
        Some(Effect::Show(self.generation, package))
    }

    /// The next waiting one, or the end of the run.
    fn advance(&mut self) -> Vec<Effect> {
        match self.rows.iter_mut().find(|r| r.status == Status::Waiting) {
            Some(row) => {
                row.status = Status::Installing;
                vec![Effect::Install(row.package.clone())]
            }
            None => vec![Effect::Say(Said::Done(std::mem::take(&mut self.run)))],
        }
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        if self.sample && !matches!(msg, Msg::Preview | Msg::SwitchOn) {
            return Vec::new();
        }
        match msg {
            Msg::Looked(there) => {
                self.winget = Some(there);
                Vec::new()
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
                if number != self.generation {
                    return Vec::new();
                }
                if let Some(row) = self.row(&package) {
                    row.details = Some(details);
                }
                self.ask_next().into_iter().collect()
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
            Msg::SwitchOn => {
                self.left();
                let mut effects = vec![Effect::SwitchOn];
                effects.extend(self.opened());
                effects
            }
            Msg::Preview => {
                // A run in progress is not thrown away for made-up apps.
                if !self.installing() {
                    let generation = self.generation + 1;
                    *self = Installer {
                        winget: Some(true),
                        rows: sample(),
                        answered: true,
                        sample: true,
                        generation,
                        ..Self::default()
                    };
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

/// Made-up apps for the preview. No name is a real product's.
fn sample() -> Vec<Row> {
    [
        ("Sample Editor", "Sample Studio", "4.2", true, Status::Idle),
        ("Sample Player", "Example Software", "2.0", true, Status::Idle),
        ("Sample Archiver", "Demo Works", "24.1", false, Status::Already),
    ]
    .into_iter()
    .map(|(name, publisher, version, ticked, status)| {
        let id = name.replace(' ', ".");
        let package = Package { id, name: name.into(), version: version.into(), source: Source::Winget };
        let details = Some(Details { publisher: Some(publisher.into()), version: Some(version.into()) });
        Row { package, details, ticked, status }
    })
    .collect()
}
