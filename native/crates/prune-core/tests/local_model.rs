//! The Organizer's model: what fits this PC, the download and its fingerprint,
//! and the question asked of it. Nothing here goes to the network.
use prune_core::clean::cancel::Cancel;
use prune_core::local_model::{LARGE, MODELS, Model, SMALL, Unfit, download, fitting, installed, question, remove};

const GIB: u64 = 1 << 30;

/// "hello", and its SHA-256.
const HELLO: Model = Model {
    id: "test",
    file: "test.gguf",
    url: "https://example.invalid/test.gguf",
    bytes: 5,
    sha256: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824",
    memory: 0,
};

struct Folder(std::path::PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("prune-model-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn serve(body: &'static [u8]) -> impl Fn(&str, u64, &mut prune_core::http::Part) -> Result<u16, String> {
    move |_, _, part| {
        part(body, Some(body.len() as u64))?;
        Ok(200)
    }
}

#[test]
fn a_pc_is_offered_only_what_it_can_run() {
    assert_eq!(fitting(16 * GIB, 100 * GIB).unwrap(), [&LARGE, &SMALL]);
    // A "8 GB" PC reports a little less.
    assert_eq!(fitting(8 * GIB - GIB / 4, 100 * GIB).unwrap(), [&SMALL]);
    assert_eq!(fitting(4 * GIB, 100 * GIB), Err(Unfit::Memory));
    assert_eq!(fitting(16 * GIB, GIB), Err(Unfit::Disk));
}

#[test]
fn a_download_is_kept_only_when_it_is_the_named_file() {
    let dir = Folder::new("good");
    let said = std::cell::Cell::new(0);
    download(&HELLO, &dir.0, &serve(b"hello"), &Cancel::new(), &|p| said.set(p)).unwrap();
    assert_eq!(std::fs::read(dir.0.join("test.gguf")).unwrap(), b"hello");
    assert_eq!(said.get(), 100);

    let dir = Folder::new("bad");
    for body in [&b"jello"[..], b"hell"] {
        let wrong = download(&HELLO, &dir.0, &serve(body), &Cancel::new(), &|_| {});
        assert!(wrong.is_err());
        assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 0);
    }
}

#[test]
fn a_cancelled_download_leaves_nothing() {
    let dir = Folder::new("cancel");
    let cancel = Cancel::new();
    cancel.cancel();
    assert!(download(&HELLO, &dir.0, &serve(b"hello"), &cancel, &|_| {}).is_err());
    assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 0);
}

#[test]
fn removing_deletes_the_models_and_nothing_else() {
    let dir = Folder::new("remove");
    assert!(installed(&dir.0).is_none());
    std::fs::write(dir.0.join(SMALL.file), b"short").unwrap();
    // Not the whole file: not installed.
    assert!(installed(&dir.0).is_none());
    std::fs::write(dir.0.join("mine.txt"), b"x").unwrap();
    remove(&dir.0);
    assert!(!dir.0.join(SMALL.file).exists() && dir.0.join("mine.txt").exists());
}

#[test]
fn every_model_is_named_by_size_and_fingerprint() {
    for model in MODELS {
        assert!(model.url.starts_with("https://huggingface.co/Qwen/") && model.url.ends_with(model.file));
        assert!(model.sha256.len() == 64 && model.bytes > GIB / 4);
    }
}

#[test]
fn the_question_letters_the_folders_and_allows_none() {
    let folders = ["Taxes".to_owned(), "School".to_owned()];
    let (text, options) = question("Downloads", "notes.xyz", 1_772_700_000, &folders);
    assert_eq!(options, 3);
    for needle in ["notes.xyz", "2026-03", "Downloads", "A) Taxes", "B) School", "C) None of these"] {
        assert!(text.contains(needle), "{needle}: {text}");
    }
    assert!(text.ends_with("<|im_start|>assistant\n"));
}

#[test]
fn the_folders_already_there_can_be_named_but_hidden_ones_cannot() {
    let home = Folder::new("folders");
    let root = home.0.join("sorted");
    for name in ["Taxes", ".git-like", "School"] {
        std::fs::create_dir_all(root.join(name)).unwrap();
    }
    std::fs::write(root.join("file.txt"), b"x").unwrap();
    // As on a real PC: a home folder kept in git does not make what is in it a
    // project.
    let places = prune_core::organizer::Places { exactly: vec![home.0.clone()], ..Default::default() };
    let found = prune_core::organizer::folders(&root, &places).unwrap();
    assert_eq!(found, ["School", "Taxes"]);
}
