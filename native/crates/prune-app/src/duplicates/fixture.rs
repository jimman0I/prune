//! The Duplicates screen in every state worth looking at, for the rendered
//! screens and the tests, reached through the app's own messages. The folder and
//! its files are made up; the work the messages would start is dropped.
use std::sync::Arc;

use prune_core::disk::duplicates::{Copy, Found, Group, Keep};
use prune_core::disk::memory::Memory;

use super::Msg;
use crate::app::{App, Message};

pub const FOLDER: &str = r"C:\Users\you\Pictures";

#[derive(Debug, Clone, std::marker::Copy, PartialEq, Eq)]
pub enum Shot {
    Fresh,
    Recent,
    Searching,
    Stopped,
    Failed,
    Nothing,
    Found,
    /// Every copy but the oldest is ticked.
    Ticked,
    /// And in one set the oldest too.
    Emptied,
    Moving,
    Confirm,
}

pub const SHOTS: [Shot; 11] = [
    Shot::Fresh,
    Shot::Recent,
    Shot::Searching,
    Shot::Stopped,
    Shot::Failed,
    Shot::Nothing,
    Shot::Found,
    Shot::Ticked,
    Shot::Emptied,
    Shot::Moving,
    Shot::Confirm,
];

impl Shot {
    pub fn name(self) -> &'static str {
        match self {
            Shot::Fresh => "fresh",
            Shot::Recent => "recent",
            Shot::Searching => "searching",
            Shot::Stopped => "stopped",
            Shot::Failed => "failed",
            Shot::Nothing => "nothing",
            Shot::Found => "found",
            Shot::Ticked => "ticked",
            Shot::Emptied => "emptied",
            Shot::Moving => "moving",
            Shot::Confirm => "confirm",
        }
    }
}

const DAY: i64 = 86_400_000;
const START: i64 = 1_760_000_000_000;

pub fn found(truncated: bool) -> Found {
    let sets: [(&str, u64, &[&str]); 5] = [
        ("wedding", 734_003_200, &[r"Wedding\film.mp4", r"Backup\2023\Wedding\film.mp4", r"To sort\film (1).mp4"]),
        ("panorama", 48_234_496, &[r"Holidays\Crete\panorama.tif", r"Desktop copy\panorama.tif"]),
        ("raw", 25_165_824, &[r"Camera\DSC_0412.NEF", r"Camera\Imports\DSC_0412.NEF"]),
        (
            "long",
            6_291_456,
            &[
                r"Projects\Kitchen\Plans and quotes from the three builders, spring 2024\final drawings, second version.pdf",
                r"Kitchen\final drawings, second version.pdf",
                r"Kitchen\Old\final drawings, second version.pdf",
                r"Mail attachments\final drawings, second version.pdf",
            ],
        ),
        ("icon", 90_112, &[r"Icons\leaf.png", r"Icons\leaf - Copy.png"]),
    ];
    let groups = sets.iter().enumerate().map(|(i, (digest, size, files))| {
        let copy = |(j, path): (usize, &&str)| Copy {
            path: format!(r"{FOLDER}\{path}"),
            size: *size,
            modified: Some(START + DAY * (i as i64 * 40 + j as i64 * 9)),
        };
        Group { digest: (*digest).into(), size: *size, files: files.iter().enumerate().map(copy).collect() }
    });
    Found { groups: groups.collect(), scanned: 18_406, truncated }
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::Duplicates(msg));
}

fn searched(app: &mut App, answer: Result<Found, String>) {
    send(app, Msg::FindIn(FOLDER.into()));
    let number = app.duplicates().run.as_ref().expect("a search").number;
    send(app, Msg::Found(number, answer.map(Arc::new)));
}

pub fn show(app: &mut App, shot: Shot) {
    match shot {
        Shot::Fresh => {}
        Shot::Recent => {
            let mut memory = Memory::default();
            for folder in [r"D:\Archive\Old laptop", r"C:\Users\you\Downloads", FOLDER] {
                memory.remember_folder(folder);
            }
            let _ = app.update(Message::DiskMap(crate::disk_map::Msg::Remembered(Arc::new(memory))));
        }
        Shot::Searching | Shot::Stopped => {
            send(app, Msg::FindIn(FOLDER.into()));
            if shot == Shot::Stopped {
                send(app, Msg::Stop);
            }
        }
        Shot::Failed => searched(app, Err("That folder is no longer on disk.".into())),
        Shot::Nothing => searched(app, Ok(Found { groups: Vec::new(), scanned: 200_000, truncated: true })),
        Shot::Found => searched(app, Ok(found(true))),
        Shot::Ticked | Shot::Emptied | Shot::Moving | Shot::Confirm => {
            searched(app, Ok(found(false)));
            send(app, Msg::KeepOne(Keep::Oldest));
            match shot {
                Shot::Emptied => send(app, Msg::Toggle(format!(r"{FOLDER}\Holidays\Crete\panorama.tif"))),
                Shot::Moving => send(app, Msg::MoveThem),
                Shot::Confirm => send(app, Msg::Ask),
                _ => {}
            }
        }
    }
}
