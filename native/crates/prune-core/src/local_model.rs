//! The Organizer's optional model: which size this PC can run, the download
//! checked against a fingerprint kept here, and the question it is asked. It
//! sees a file's name, type, date and folder, never what is in it.
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::clean::cancel::Cancel;
use crate::digest::{self, Hasher};
use crate::update_install::Fetch;

const GIB: u64 = 1 << 30;

#[derive(Debug, PartialEq, Eq)]
pub struct Model {
    pub id: &'static str,
    pub file: &'static str,
    /// Pinned to one revision, so the file cannot change under the fingerprint.
    pub url: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
    /// The least memory the PC should have. A little under the round number:
    /// Windows never reports all of it.
    pub memory: u64,
}

/// Qwen 2.5 Instruct, published by its makers under Apache 2.0.
pub const SMALL: Model = Model {
    id: "small",
    file: "qwen2.5-0.5b-instruct-q4_k_m.gguf",
    url: "https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/\
          9217f5db79a29953eb74d5343926648285ec7e67/qwen2.5-0.5b-instruct-q4_k_m.gguf",
    bytes: 491_400_032,
    sha256: "74a4da8c9fdbcd15bd1f6d01d621410d31c6fc00986f5eb687824e7b93d7a9db",
    memory: 6 * GIB,
};

pub const LARGE: Model = Model {
    id: "large",
    file: "qwen2.5-1.5b-instruct-q4_k_m.gguf",
    url: "https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/resolve/\
          91cad51170dc346986eccefdc2dd33a9da36ead9/qwen2.5-1.5b-instruct-q4_k_m.gguf",
    bytes: 1_117_320_736,
    sha256: "6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e",
    memory: 11 * GIB,
};

/// The better first.
pub const MODELS: [&Model; 2] = [&LARGE, &SMALL];

/// Left free on the drive after a download.
const SPARE: u64 = 2 * GIB;

/// Why no model is offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unfit {
    Memory,
    Disk,
}

/// The models a PC with this much memory and free disk can run, best first.
pub fn fitting(memory: u64, free: u64) -> Result<Vec<&'static Model>, Unfit> {
    let runs: Vec<_> = MODELS.into_iter().filter(|m| memory >= m.memory).collect();
    if runs.is_empty() {
        return Err(Unfit::Memory);
    }
    let holds: Vec<_> = runs.into_iter().filter(|m| free >= m.bytes + SPARE).collect();
    if holds.is_empty() { Err(Unfit::Disk) } else { Ok(holds) }
}

/// `%LOCALAPPDATA%\Prune\models`.
pub fn folder() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default().join("Prune").join("models")
}

/// The best model that is in `dir`, whole. Its fingerprint was checked when it
/// arrived.
pub fn installed(dir: &Path) -> Option<&'static Model> {
    MODELS.into_iter().find(|m| std::fs::metadata(dir.join(m.file)).is_ok_and(|f| f.is_file() && f.len() == m.bytes))
}

/// The models and half downloads in `dir`, and nothing else.
pub fn remove(dir: &Path) {
    for model in MODELS {
        let _ = std::fs::remove_file(dir.join(model.file));
        let _ = std::fs::remove_file(dir.join(format!("{}.part", model.file)));
    }
    let _ = std::fs::remove_dir(dir);
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn matches(model: &Model, path: &Path) -> Option<bool> {
    let mut file = File::open(path).ok()?;
    let digest = Hasher::sha256().and_then(|h| digest::of(h, &mut file))?;
    Some(hex(&digest) == model.sha256)
}

/// Downloads `model` into `dir`, and keeps it only if it is the file named.
pub fn download(model: &Model, dir: &Path, fetch: Fetch, cancel: &Cancel, percent: &dyn Fn(u8)) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let partial = dir.join(format!("{}.part", model.file));
    let done = receive(model, &partial, fetch, cancel, percent).and_then(|()| {
        if matches(model, &partial) != Some(true) {
            return Err("The download is not the expected file (its fingerprint is different).".into());
        }
        std::fs::rename(&partial, dir.join(model.file)).map_err(|e| e.to_string())
    });
    if done.is_err() {
        let _ = std::fs::remove_file(&partial);
    }
    done
}

fn receive(model: &Model, partial: &Path, fetch: Fetch, cancel: &Cancel, percent: &dyn Fn(u8)) -> Result<(), String> {
    const STOPPED: &str = "Cancelled.";
    let mut file = File::create(partial).map_err(|e| e.to_string())?;
    let (mut got, mut said) = (0u64, 0u8);
    let status = fetch(model.url, model.bytes, &mut |part, _| {
        if cancel.is_cancelled() {
            return Err(STOPPED.into());
        }
        file.write_all(part).map_err(|e| e.to_string())?;
        got += part.len() as u64;
        let now = (got.min(model.bytes) * 100 / model.bytes.max(1)) as u8;
        if now != said {
            said = now;
            percent(now);
        }
        Ok(())
    })?;
    if !(200..300).contains(&status) {
        return Err(format!("The model's site answered {status}."));
    }
    file.sync_all().map_err(|e| e.to_string())
}

/// What the model is asked about one file, and how many letters it may answer
/// with: one for each folder, and one for none of them.
pub fn question(within: &str, name: &str, modified: u64, folders: &[String]) -> (String, usize) {
    let folders = &folders[..folders.len().min(25)];
    let listed: String = ('A'..='Z')
        .zip(folders.iter().map(String::as_str).chain(["None of these"]))
        .map(|(letter, folder)| format!("{letter}) {folder}\n"))
        .collect();
    let month = crate::organizer::month(modified);
    let text = format!(
        "<|im_start|>system\nYou sort files into folders by their names. Answer with the letter of one folder.<|im_end|>\n\
         <|im_start|>user\nFile: {name}\nLast changed: {month}\nIt is in: {within}\n\nFolders:\n{listed}<|im_end|>\n\
         <|im_start|>assistant\n"
    );
    (text, folders.len() + 1)
}
