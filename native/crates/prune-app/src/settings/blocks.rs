//! The pieces a tab of Settings is made of, without any drawing in them.
use super::state::{Msg, PickId, Slot};
use crate::appicon;
use crate::screen::Screen;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Quiet,
    Muted,
    Good,
    Warning,
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Ghost,
    Primary,
    Danger,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Press {
    pub word: String,
    pub look: Look,
    /// `None`: it cannot be pressed now.
    pub press: Option<Msg>,
}

/// One of a group.
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    pub word: String,
    pub about: String,
    pub on: bool,
    pub msg: Msg,
    /// The word of the "Recommended" mark, on the choice that has it.
    pub mark: Option<String>,
}

impl Choice {
    pub fn new(word: impl Into<String>, on: bool, msg: Msg) -> Choice {
        Choice { word: word.into(), about: String::new(), on, msg, mark: None }
    }
}

/// A list that drops down.
#[derive(Debug, Clone, PartialEq)]
pub struct Pick {
    pub id: PickId,
    pub name: String,
    pub choices: Vec<Choice>,
    pub mono: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Control {
    Switch {
        on: bool,
        /// Said before it.
        word: String,
        press: Option<Msg>,
    },
    Pick(Pick),
    Number {
        slot: Slot,
        name: String,
        value: String,
        placeholder: String,
        unit: String,
        width: f32,
    },
    Buttons(Vec<Press>),
    /// A button, then the control.
    With(Press, Box<Control>),
    /// Side by side in a frame.
    Chips(Vec<Choice>),
    /// Under each other.
    Radios(Vec<Choice>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub title: String,
    pub size: f32,
    pub tone: Tone,
    pub about: Vec<(String, Tone)>,
    pub control: Option<Control>,
}

/// One thing of a list that can be taken off it.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub badge: String,
    pub words: String,
    pub mono: bool,
    pub about: String,
    pub remove: (String, Msg),
}

/// One thing of a list that can be ticked.
#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    pub name: String,
    pub words: String,
    pub about: String,
    pub badge: String,
    pub end: String,
    pub on: bool,
    pub press: Msg,
    pub remove: Option<(String, Msg)>,
}

/// One accent to pick.
#[derive(Debug, Clone, PartialEq)]
pub struct Swatch {
    pub word: String,
    /// `None`: a colour of your own that has not been chosen.
    pub colour: Option<[u8; 3]>,
    pub on: bool,
    pub msg: Msg,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    /// The colours side by side, each under its name.
    Swatches {
        name: String,
        all: Vec<Swatch>,
    },
    /// Red, green and blue, each on a slider.
    Channels {
        names: [String; 3],
        rgb: [u8; 3],
    },
    /// The app icons side by side, each under its name.
    Icons {
        name: String,
        all: Vec<IconChoice>,
    },
    /// Tabs of the side bar, one to a line.
    Tabs(Vec<TabLine>),
    /// The small word over a panel.
    Heading(String),
    Name(String),
    Row(Row),
    /// The line between two rows.
    Rule,
    Text {
        words: String,
        tone: Tone,
        size: f32,
        mono: bool,
        /// Read out when it changes.
        live: bool,
    },
    Bullets(Vec<String>),
    /// A group of choices, each with a line about it.
    Radios {
        name: String,
        choices: Vec<Choice>,
    },
    Field {
        slot: Slot,
        name: String,
        placeholder: String,
        value: String,
        mono: bool,
        button: Option<Press>,
    },
    /// Named lists beside each other.
    Picks(Vec<(String, Vec<Pick>)>),
    Buttons(Vec<Press>),
    /// The amber box.
    Warn(String),
    /// Each in a box of its own.
    Boxes(Vec<Entry>),
    /// In one frame with lines between.
    Frame(Vec<Entry>),
    CheckFrame(Vec<Check>),
    /// Scrolls when it is long.
    CheckBoxes(Vec<Check>),
    Step {
        name: String,
        detail: String,
        passed: bool,
    },
    /// The button that starts Prune again as administrator.
    Restart,
}

/// One icon to pick.
#[derive(Debug, Clone, PartialEq)]
pub struct IconChoice {
    pub word: String,
    pub look: appicon::Look,
    pub on: bool,
    pub msg: Msg,
}

/// One tab of the side bar.
#[derive(Debug, Clone, PartialEq)]
pub struct TabLine {
    pub screen: Screen,
    pub name: String,
    /// In the side bar.
    pub on: bool,
    pub flip: Msg,
    /// Move up and move down, for a tab in the bar; nothing to press at an end.
    pub moves: Option<[(String, Option<Msg>); 2]>,
    /// Being dragged.
    pub held: bool,
}

/// A card: each block, and the room above it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Panel(pub Vec<(f32, Block)>);

impl Panel {
    pub fn put(&mut self, gap: f32, block: Block) -> &mut Panel {
        let gap = if self.0.is_empty() { 0.0 } else { gap };
        self.0.push((gap, block));
        self
    }

    /// A row, with a line between it and the row before.
    pub fn row(&mut self, row: Row) -> &mut Panel {
        self.rule();
        self.put(12.0, Block::Row(row))
    }

    pub fn rule(&mut self) -> &mut Panel {
        let first = self.0.last().is_none_or(|(_, b)| matches!(b, Block::Heading(_)));
        if first { self } else { self.put(12.0, Block::Rule) }
    }

    pub fn text(&mut self, gap: f32, words: impl Into<String>, tone: Tone, size: f32) -> &mut Panel {
        self.put(gap, Block::Text { words: words.into(), tone, size, mono: false, live: false })
    }

    /// Words that answer something: read out as they appear.
    pub fn say(&mut self, gap: f32, words: impl Into<String>, tone: Tone, size: f32) -> &mut Panel {
        self.put(gap, Block::Text { words: words.into(), tone, size, mono: false, live: true })
    }
}
