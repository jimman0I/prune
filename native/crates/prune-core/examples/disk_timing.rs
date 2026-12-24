//! Walks a real folder and times what the Disk Map does with it. Reads only:
//! `cargo run --release -p prune-core --example disk_timing -- "C:\Program Files"`
use std::time::Instant;

use prune_core::clean::cancel::Cancel;
use prune_core::disk::exclude::Exclusions;
use prune_core::disk::search::Filter;
use prune_core::disk::view::{MAX_FILES, breakdown, cells, largest_files, rows};
use prune_core::disk::walk::scan_folder;
use prune_core::settings::Settings;

fn main() {
    let none = Exclusions::from_settings(&Settings::default());
    for path in std::env::args().skip(1) {
        let start = Instant::now();
        let walked = scan_folder(&path, &none, &Cancel::new(), &mut |_| {}).expect("a folder that can be read");
        let walk = start.elapsed().as_millis();
        let start = Instant::now();
        let list = rows(&walked.tree.root, None);
        let map = cells(&list, None).len();
        let table = start.elapsed().as_micros();
        let start = Instant::now();
        let types = breakdown(&walked.tree.root, Some(&walked.tree.folded_exts)).rows.len();
        let files = largest_files(&walked.tree.root, &path, &Filter::default(), MAX_FILES).len();
        println!(
            "{path}: {} files, {} bytes, walk {walk} ms; {} rows and {map} cells {table} us; {types} types and {files} files {} us",
            walked.files,
            walked.tree.root.size,
            list.len(),
            start.elapsed().as_micros(),
        );
    }
}
