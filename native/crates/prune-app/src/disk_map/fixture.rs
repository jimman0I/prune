//! The Disk Map in every state worth looking at, for the rendered screens and
//! the tests: a made-up drive, never this machine's. Each state is reached the
//! way a person reaches it, through the app's own messages; the work those would
//! start is dropped, so nothing is ever scanned or moved.
use std::sync::Arc;

use prune_core::disk::compare::Growth;
use prune_core::disk::memory::Memory;
use prune_core::disk::ntfs::volume::Stats;
use prune_core::disk::saved::{Meta, Source};
use prune_core::disk::{Folded, Mark, Node, Tree};

use super::Msg;
use super::dialogs::{self, Compared, Dialog, Saved};
use super::state::{Current, DriveInfo, FastAnswer, Figures, GrowthView, Step, View};
use crate::app::{App, Message};
use crate::modal::Modal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shot {
    /// No scan yet: how to scan.
    Chooser,
    /// The fast scan is reading.
    Fast,
    /// It was not allowed to.
    Declined,
    Scanned,
    /// One of the folders is under the pointer.
    Selected,
    Inside,
    Files,
    Search,
    Walking,
    /// A walk that was stopped.
    Stopped,
    Failed,
    /// The last scan, and what grew since the one before.
    Last,
    /// Scanned again, and that is being compared.
    Comparing,
    Menu,
    Properties,
    Move,
    Saved,
    Compared,
}

pub const SHOTS: [Shot; 18] = [
    Shot::Chooser,
    Shot::Fast,
    Shot::Declined,
    Shot::Scanned,
    Shot::Selected,
    Shot::Inside,
    Shot::Files,
    Shot::Search,
    Shot::Walking,
    Shot::Stopped,
    Shot::Failed,
    Shot::Last,
    Shot::Comparing,
    Shot::Menu,
    Shot::Properties,
    Shot::Move,
    Shot::Saved,
    Shot::Compared,
];

impl Shot {
    pub fn name(self) -> &'static str {
        match self {
            Shot::Chooser => "chooser",
            Shot::Fast => "fast",
            Shot::Declined => "declined",
            Shot::Scanned => "scanned",
            Shot::Selected => "selected",
            Shot::Inside => "inside",
            Shot::Files => "files",
            Shot::Search => "search",
            Shot::Walking => "walking",
            Shot::Stopped => "stopped",
            Shot::Failed => "failed",
            Shot::Last => "last",
            Shot::Comparing => "comparing",
            Shot::Menu => "menu",
            Shot::Properties => "properties",
            Shot::Move => "move",
            Shot::Saved => "saved",
            Shot::Compared => "compared",
        }
    }
}

const MB: u64 = 1_048_576;
const GB: u64 = 1024 * MB;
/// 2026-12-20, noon.
const DAY: i64 = 1_797_768_000_000;

fn file(name: &str, mb: u64, days: i64) -> Node {
    let size = mb * MB - 1_234;
    Node {
        allocated: Some(size.next_multiple_of(4096)),
        modified: Some(DAY - days * 86_400_000),
        ..Node::file(name, size)
    }
}

fn folder(name: &str, children: Vec<Node>) -> Node {
    let mut node = Node::folder(name, children);
    let inside = node.children.iter().flatten();
    node.allocated = Some(inside.clone().filter_map(|c| c.allocated).sum());
    node.modified = inside.filter_map(|c| c.modified).max();
    node
}

/// `count` smaller files that were kept as one block.
fn small(mut node: Node, count: u64, mb: u64, exts: &[(&str, u64)]) -> Node {
    let all: u64 = exts.iter().map(|(_, share)| share).sum::<u64>().max(1);
    let mut left = (mb * MB, count);
    let mut exts: Vec<_> = (exts.iter())
        .map(|(e, share)| {
            let part = (mb * MB * share / all, count * share / all);
            left = (left.0 - part.0, left.1 - part.1);
            ((*e).into(), part.0, part.1)
        })
        .collect();
    // What the division left over.
    if let Some(first) = exts.first_mut() {
        (first.1, first.2) = (first.1 + left.0, first.2 + left.1);
    }
    node.folded = Some(Box::new(Folded { count, size: mb * MB, allocated: Some(mb * MB), exts }));
    node.size += mb * MB;
    node.allocated = node.allocated.map(|a| a + mb * MB);
    node
}

fn marked(name: &str, mark: Mark) -> Node {
    Node { mark, ..Node::folder(name, Vec::new()) }
}

/// A drive as many people have it.
pub fn drive_tree(truncated: bool) -> Tree {
    let games = folder(
        "Games",
        vec![
            folder(
                "Voyager",
                vec![file("world.pak", 38_400, 12), file("audio.pak", 9_800, 12), file("game.exe", 96, 12)],
            ),
            small(folder("Racing", vec![file("tracks.bin", 21_300, 90)]), 1_840, 2_100, &[(".dds", 5), (".wav", 2)]),
            folder("Old saves", vec![file("backup-2024.zip", 6_200, 610), file("backup-2023.zip", 4_100, 900)]),
        ],
    );
    let user = folder(
        "Alex",
        vec![
            folder(
                "Videos",
                vec![file("Holiday.mp4", 14_200, 200), file("Birthday.mp4", 8_700, 330), file("Clip.mov", 1_900, 31)],
            ),
            small(
                folder("AppData", vec![file("cache.db", 3_100, 1), file("index.sqlite", 820, 2)]),
                96_400,
                17_500,
                &[(".js", 3), (".dll", 6), (".png", 1), ("", 2)],
            ),
            small(folder("Pictures", Vec::new()), 6_300, 15_800, &[(".jpg", 9), (".png", 2)]),
            folder("Downloads", vec![file("installer.iso", 5_600, 44), file("archive.7z", 2_300, 80)]),
            small(folder("Documents", vec![file("thesis.docx", 24, 5)]), 2_140, 1_700, &[(".pdf", 4), (".docx", 1)]),
        ],
    );
    let windows = folder(
        "Windows",
        vec![
            small(folder("WinSxS", Vec::new()), 88_000, 9_400, &[(".dll", 7), (".cat", 1), (".mui", 1)]),
            small(folder("System32", Vec::new()), 15_600, 6_100, &[(".dll", 8), (".exe", 2), (".sys", 1)]),
            small(folder("Installer", Vec::new()), 420, 3_300, &[(".msi", 3), (".msp", 2)]),
            marked("CSC", Mark::Unreadable),
        ],
    );
    let programs = folder(
        "Program Files",
        vec![
            small(folder("Office", Vec::new()), 5_200, 4_600, &[(".dll", 5), (".exe", 1)]),
            small(folder("Editor", vec![file("editor.exe", 180, 20)]), 9_100, 1_250, &[(".js", 4), (".node", 1)]),
        ],
    );
    let mut inside = vec![
        games,
        folder("Users", vec![user]),
        windows,
        programs,
        file("pagefile.sys", 12_288, 0),
        file("hiberfil.sys", 6_400, 0),
        marked("System Volume Information", Mark::Unreadable),
    ];
    if truncated {
        inside.push(marked("ProgramData", Mark::Unscanned));
    }
    Tree { root: folder("C:", inside), truncated, ..Tree::default() }
}

pub fn drives() -> Vec<DriveInfo> {
    let of = |letter, label: &str, total: u64, free: u64| DriveInfo {
        letter,
        label: label.into(),
        total: total * GB,
        free: free * GB,
        removable: false,
        system: letter == 'C',
        ntfs: true,
    };
    vec![
        of('C', "System", 476, 246),
        of('D', "Storage", 1_863, 402),
        DriveInfo { removable: true, ntfs: false, ..of('E', "Photos", 58, 11) },
    ]
}

fn stats(tree: &Tree) -> Stats {
    Stats {
        records_read: 1_204_880,
        total_bytes: tree.root.size,
        allocated_bytes: tree.root.allocated.unwrap_or(0),
        hard_linked_files: 41_200,
        hard_link_extra_names: 58_300,
        sparse_files: 37,
        bitmap_used: Some(230 * GB),
        complete: true,
        ..Stats::default()
    }
}

fn meta(id: &str, label: &str, days: i64, bytes: u64) -> Meta {
    Meta {
        id: id.into(),
        label: label.into(),
        saved_at: (DAY - days * 86_400_000).unsigned_abs(),
        root: r"C:\".into(),
        source: Source::Fast,
        total_bytes: bytes,
        allocated_bytes: Some(bytes),
        folders: 184_220,
        drive: Some("C".into()),
        ..Meta::default()
    }
}

fn scans() -> Vec<Meta> {
    let older = Meta { source: Source::Crawl, ..meta("c", "C: before the cleanup", 41, 214 * GB) };
    vec![meta("a", "C: today", 0, 197 * GB), meta("b", "C: last week", 7, 183 * GB), older]
}

fn grown() -> GrowthView {
    let row = |path: &str, mb: u64, is_new: bool| Growth {
        path: path.into(),
        bytes: mb * MB,
        is_new,
        // Between the two scans, which were seven days ago and two.
        changed: Some(DAY.unsigned_abs() - 2 * 86_400_000 - mb * 12_000),
    };
    GrowthView {
        older: meta("old", "", 7, 183 * GB),
        newer: meta("new", "", 0, 197 * GB),
        delta: (14 * GB).cast_signed(),
        rows: vec![
            row(r"C:\Games\Voyager", 10_296, false),
            row(r"C:\Users\Alex\Downloads", 2_800, false),
            row(r"C:\Program Files\Editor", 1_430, true),
        ],
        caveats: Vec::new(),
    }
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::DiskMap(msg));
}

fn dialog(app: &mut App, msg: dialogs::Msg) {
    let _ = app.update(Message::Modal(crate::modal::ModalMsg::Disk(msg)));
}

/// The number the screen gave the work it last started.
fn running(app: &App) -> u64 {
    let s = app.disk_map();
    s.scanning.as_ref().map(|f| f.number).or(s.walk.as_ref().map(|w| w.number)).unwrap_or(0)
}

fn scanned(app: &mut App) {
    send(app, Msg::Fast);
    let tree = drive_tree(false);
    let answer = FastAnswer::Drives(vec![('C', Ok((Arc::new(tree.clone()), stats(&tree))))]);
    let number = running(app);
    send(app, Msg::FastDone(number, Arc::new(answer)));
}

/// Adds up what the page is waiting for.
fn count(app: &mut App) {
    let s = app.disk_map();
    let Some(shown) = s.shown().filter(|_| s.counting) else { return };
    let figures = Figures::of(shown.tree, shown.root, &s.path, &s.filter);
    let number = s.counting_for();
    send(app, Msg::Figures(number, Arc::new(figures)));
}

/// Takes the open screen to `shot`.
pub fn show(app: &mut App, shot: Shot) {
    go(app, shot);
    count(app);
}

fn go(app: &mut App, shot: Shot) {
    let memory = Memory { fast_scan_ms: Some(4_200), ..Memory::default() };
    send(app, Msg::Remembered(Arc::new(memory)));
    send(app, Msg::Drives(Arc::new(drives())));
    let last = matches!(shot, Shot::Last | Shot::Comparing)
        .then(|| Arc::new((meta("last", "", 2, 197 * GB), drive_tree(false))));
    send(app, Msg::Last('C', last));
    match shot {
        Shot::Chooser => {}
        Shot::Last => send(app, Msg::Grown('C', Some(Arc::new(grown())))),
        Shot::Fast => {
            send(app, Msg::Also('D'));
            send(app, Msg::Fast);
        }
        Shot::Declined => {
            send(app, Msg::Fast);
            let number = running(app);
            send(app, Msg::FastDone(number, Arc::new(FastAnswer::Declined)));
        }
        Shot::Walking | Shot::Stopped | Shot::Failed => {
            send(app, Msg::Crawl);
            let number = running(app);
            let picture = Some(Arc::new(drive_tree(true)));
            let step = Step { files: 214_806, bytes: 96 * GB, picture };
            match shot {
                Shot::Walking => send(app, Msg::Walking(number, step)),
                Shot::Stopped => {
                    send(app, Msg::StopWalk);
                    send(app, Msg::Walked(number, Ok(step)));
                }
                _ => send(app, Msg::Walked(number, Err("The device is not ready.".into()))),
            }
        }
        _ => scanned(app),
    }
    match shot {
        Shot::Selected => send(app, Msg::Select(Some(r"C:\Users".into()))),
        Shot::Inside => send(app, Msg::Go(r"C:\Users\Alex".into())),
        Shot::Files => {
            count(app);
            send(app, Msg::Show(View::Files));
        }
        Shot::Search => {
            send(app, Msg::Go(r"C:\Users\Alex".into()));
            send(app, Msg::Search("do".into()));
            let number = app.disk_map().counting_for();
            send(app, Msg::Settled(number));
        }
        Shot::Menu => {
            let _ = app.update(Message::PressedAt(iced::Point::new(1_187.0, 484.0)));
            send(app, Msg::Menu(r"C:\Games".into()));
        }
        Shot::Properties | Shot::Move => {
            let subject = app.disk_map().subject(r"C:\Games").expect("the folder is on the page");
            let open = match shot {
                Shot::Move => Dialog::Move(Box::new(subject)),
                _ => Dialog::Properties(subject),
            };
            app.show_modal(Modal::Disk(Box::new(open)));
        }
        Shot::Saved | Shot::Compared => {
            let current = Current { letter: 'C', tree: Arc::new(drive_tree(false)), source: Source::Fast };
            app.show_modal(Modal::Disk(Box::new(Dialog::Saved(Saved::new(1, Some(current), DAY.unsigned_abs())))));
            dialog(app, dialogs::Msg::Listed(1, scans()));
            dialog(app, dialogs::Msg::Pick("a".into()));
            dialog(app, dialogs::Msg::Pick("b".into()));
            if shot == Shot::Compared {
                use prune_core::disk::compare::{Change, Comparison};
                let change = |path: &str, before: u64, after: u64| Change {
                    path: path.into(),
                    before: before * MB,
                    after: after * MB,
                    changed: None,
                };
                let comparison = Comparison {
                    total_before: 183 * GB,
                    total_after: 197 * GB,
                    grew: vec![
                        change(r"C:\Games\Voyager", 38_000, 48_296),
                        change(r"C:\Users\Alex\Downloads", 5_100, 7_900),
                    ],
                    shrank: vec![change(r"C:\Windows\Installer", 4_020, 3_300)],
                    added: vec![change(r"C:\Program Files\Editor", 0, 1_430)],
                    removed: vec![change(r"C:\Program Files\Old editor", 910, 0)],
                };
                let all = scans();
                let found = Compared { older: all[1].clone(), newer: all[0].clone(), comparison };
                dialog(app, dialogs::Msg::Compare);
                dialog(app, dialogs::Msg::Compared(1, Some(Arc::new(found))));
            }
        }
        _ => {}
    }
}
