//! The fast scan: each drive's own file table, read by an administrator (3.x
//! `services/mftScan.js`, `mftJob.js`).
//!
//! One Windows prompt covers every drive asked for. The elevated copy of Prune
//! writes each drive's tree to its own file and answers with the figures, so one
//! drive that cannot be read does not take the others with it.
use std::io::{BufReader, BufWriter, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::Tree;
use super::exclude::Exclusions;
use super::ntfs::ReadAt;
use super::ntfs::tree::Options;
use super::ntfs::volume::{Stats, scan_volume};
use crate::uninstall::elevate::{self, ElevatedRequest, Elevation};

#[derive(Debug, Clone, PartialEq)]
pub struct Drive {
    pub letter: char,
    /// The error is for the person.
    pub result: Result<(Tree, Stats), String>,
}

/// What the elevated copy says about a drive; its tree is in a file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Answer {
    pub letter: char,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stats: Option<Stats>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Scans the drives, asking for administrator rights once if Prune has none.
pub fn scan_drives(letters: &[char], folders: &[String], extensions: &[String]) -> Result<Vec<Drive>, Elevation> {
    let letters = valid_letters(letters);
    if elevate::is_elevated() {
        let exclusions = Exclusions::new(folders, extensions);
        return Ok(letters
            .into_iter()
            .map(|letter| Drive { letter, result: scan_drive(letter, &exclusions) })
            .collect());
    }
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("prune-scan-{}-{stamp}", std::process::id()));
    std::fs::create_dir(&dir).map_err(|e| Elevation::Failed(format!("Couldn't create a temp folder: {e}")))?;
    let answer = elevate::run(&ElevatedRequest::ScanDrives {
        letters: letters.iter().collect(),
        out_dir: dir.display().to_string(),
        exclude_folders: folders.to_vec(),
        exclude_extensions: extensions.to_vec(),
    });
    let drives = answer.map(|value| {
        let answers: Vec<Answer> = serde_json::from_value(value).unwrap_or_default();
        read_answers(&letters, answers, &dir)
    });
    let _ = std::fs::remove_dir_all(&dir);
    drives
}

/// Every drive asked for, in order; one nobody answered for is a failure.
pub fn read_answers(letters: &[char], mut answers: Vec<Answer>, dir: &Path) -> Vec<Drive> {
    let mut read = |letter: char| -> Result<(Tree, Stats), String> {
        let at = answers.iter().position(|a| a.letter == letter).ok_or("The drive was not part of the scan.")?;
        let Answer { stats, error, .. } = answers.swap_remove(at);
        let Some(stats) = stats else {
            return Err(error.unwrap_or_else(|| "The drive could not be read.".into()));
        };
        let file = std::fs::File::open(tree_file(dir, letter)).map_err(|e| e.to_string())?;
        let tree = serde_json::from_reader(BufReader::with_capacity(1 << 20, file)).map_err(|e| e.to_string())?;
        Ok((tree, stats))
    };
    letters.iter().map(|&letter| Drive { letter, result: read(letter) }).collect()
}

/// The elevated half. `dir` is a folder the asking side has just made.
pub fn scan_to_files(letters: &str, dir: &Path, exclusions: &Exclusions) -> Vec<Answer> {
    let letters: Vec<char> = letters.chars().collect();
    let one = |letter: char| -> Result<Stats, String> {
        let (tree, stats) = scan_drive(letter, exclusions)?;
        write_tree(&tree_file(dir, letter), &tree)?;
        Ok(stats)
    };
    valid_letters(&letters)
        .into_iter()
        .map(|letter| match one(letter) {
            Ok(stats) => Answer { letter, stats: Some(stats), error: None },
            Err(e) => Answer { letter, stats: None, error: Some(e) },
        })
        .collect()
}

/// `create_new`: never over, or through, something put there meanwhile.
pub fn write_tree(path: &Path, tree: &Tree) -> Result<(), String> {
    let file = std::fs::OpenOptions::new().write(true).create_new(true).open(path).map_err(|e| e.to_string())?;
    let mut out = BufWriter::with_capacity(1 << 20, file);
    serde_json::to_writer(&mut out, tree).map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())
}

pub fn tree_file(dir: &Path, letter: char) -> std::path::PathBuf {
    dir.join(format!("{letter}.tree.json"))
}

fn valid_letters(letters: &[char]) -> Vec<char> {
    let mut out = Vec::new();
    for letter in letters.iter().filter(|c| c.is_ascii_alphabetic()).map(char::to_ascii_uppercase) {
        if !out.contains(&letter) {
            out.push(letter);
        }
    }
    out
}

fn scan_drive(letter: char, exclusions: &Exclusions) -> Result<(Tree, Stats), String> {
    let mut volume = Volume::open(letter)?;
    let name = format!("{letter}:");
    scan_volume(&mut volume, &Options::new(&name, exclusions))
}

/// `\\.\C:`: the drive as one long run of bytes, read in whole sectors.
struct Volume {
    file: std::fs::File,
    window: Vec<u8>,
}

/// The largest sector there is, so an aligned read is one on any drive.
const SECTOR: u64 = 4096;

impl Volume {
    fn open(letter: char) -> Result<Volume, String> {
        std::fs::File::open(format!(r"\\.\{letter}:")).map(|file| Volume { file, window: Vec::new() }).map_err(|e| {
            match e.raw_os_error() {
                Some(5) => "Reading a drive's file index needs administrator rights.".to_owned(),
                _ => format!("The drive could not be opened: {e}"),
            }
        })
    }

    fn fill(file: &std::fs::File, buffer: &mut [u8], offset: u64) -> Result<(), String> {
        use std::os::windows::fs::FileExt;
        let mut done = 0;
        while done < buffer.len() {
            let n = file.seek_read(&mut buffer[done..], offset + done as u64).map_err(|e| e.to_string())?;
            if n == 0 {
                return Err(format!("Unexpected end of volume reading {} bytes at {offset}.", buffer.len()));
            }
            done += n;
        }
        Ok(())
    }
}

impl ReadAt for Volume {
    fn read_at(&mut self, buffer: &mut [u8], offset: u64) -> Result<(), String> {
        let end = offset + buffer.len() as u64;
        if offset.is_multiple_of(SECTOR) && end.is_multiple_of(SECTOR) {
            return Volume::fill(&self.file, buffer, offset);
        }
        let from = offset / SECTOR * SECTOR;
        self.window.resize((end.next_multiple_of(SECTOR) - from) as usize, 0);
        Volume::fill(&self.file, &mut self.window, from)?;
        let skip = (offset - from) as usize;
        buffer.copy_from_slice(&self.window[skip..skip + buffer.len()]);
        Ok(())
    }
}
