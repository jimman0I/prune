//! Scratch folders that are gone once the test that made them is over.
use std::cell::RefCell;
use std::path::{Path, PathBuf};

struct Made(Vec<PathBuf>);

impl Drop for Made {
    fn drop(&mut self) {
        for dir in &self.0 {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

// A test has a thread of its own, and this ends with it.
thread_local!(static MADE: RefCell<Made> = const { RefCell::new(Made(Vec::new())) });

pub fn when_over(dir: &Path) {
    MADE.with_borrow_mut(|made| made.0.push(dir.to_owned()));
}
