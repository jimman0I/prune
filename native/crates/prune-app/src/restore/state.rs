//! What the screen knows and what each message does to it.
use std::collections::BTreeSet;
use std::sync::Arc;

use prune_core::restore_points::{Answer, Point, Storage};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// The Windows prompt was declined.
    Declined,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    /// Read the list: the press that raises the Windows prompt.
    Show,
    Done(Result<Arc<Answer>, Problem>),
    Tick(u32),
    Ask,
    Cancel,
    Delete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// Delete these, none to only read, and say what there is.
    Run(Vec<u32>),
}

#[derive(Debug, Default)]
pub struct Restore {
    /// `None` until Windows has said.
    pub found: Option<Answer>,
    pub ticked: BTreeSet<u32>,
    pub asking: bool,
    /// Windows is being asked.
    pub busy: bool,
    pub problem: Option<Problem>,
    /// After a deletion: how many went and how many stayed.
    pub deleted: Option<(usize, usize)>,
    /// How many the deletion under way asked for.
    wanted: usize,
}

impl Restore {
    /// The screen with made-up points, for a look at it before it is added.
    pub fn preview() -> Self {
        const GIB: u64 = 1 << 30;
        let point = |sequence, description: &str, created| Point {
            sequence,
            description: description.into(),
            created: Some(created),
        };
        let points = vec![
            point(12, "Windows Update", 1_780_000_000),
            point(11, "Sample Setup", 1_776_000_000),
            point(10, "Sample Driver", 1_770_000_000),
        ];
        let storage = vec![Storage { drive: "C:".into(), used: 9 * GIB, allocated: 10 * GIB, max: Some(30 * GIB) }];
        Restore { found: Some(Answer { points, storage, failed: Vec::new() }), ..Restore::default() }
    }

    pub fn points(&self) -> &[Point] {
        self.found.as_ref().map_or(&[], |a| &a.points)
    }

    fn run(&mut self, delete: Vec<u32>) -> Vec<Effect> {
        self.busy = true;
        self.asking = false;
        self.problem = None;
        self.deleted = None;
        self.wanted = delete.len();
        vec![Effect::Run(delete)]
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Show if !self.busy => return self.run(Vec::new()),
            Msg::Done(result) => {
                self.busy = false;
                match result {
                    Ok(answer) => {
                        let failed = answer.failed.len();
                        self.deleted = (self.wanted > 0).then(|| (self.wanted.saturating_sub(failed), failed));
                        self.found = Some((*answer).clone());
                        self.ticked.clear();
                    }
                    Err(problem) => self.problem = Some(problem),
                }
                self.wanted = 0;
            }
            Msg::Tick(sequence) if !self.busy => {
                if !self.ticked.remove(&sequence) {
                    self.ticked.insert(sequence);
                }
                // A changed choice is asked about again.
                self.asking = false;
            }
            Msg::Ask => self.asking = !self.busy && !self.ticked.is_empty(),
            Msg::Cancel => self.asking = false,
            Msg::Delete if self.asking => {
                let ticked = self.ticked.iter().copied().collect();
                return self.run(ticked);
            }
            Msg::Show | Msg::Tick(_) | Msg::Delete => {}
        }
        Vec::new()
    }
}
