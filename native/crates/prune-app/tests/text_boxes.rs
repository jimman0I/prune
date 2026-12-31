//! iced draws a text box with no style of its own as if it were switched off.
//! Every one of Prune's has to say how it looks.

use std::fs;
use std::path::Path;

fn sources(dir: &Path, out: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push((path.display().to_string(), fs::read_to_string(&path).unwrap()));
        }
    }
}

#[test]
fn every_text_box_has_prunes_look() {
    let mut files = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    let mut bare = Vec::new();
    let mut boxes = 0;
    for (name, code) in &files {
        let lines: Vec<&str> = code.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            // The widget being built, not the module or the type.
            if !line.contains("text_input(") {
                continue;
            }
            boxes += 1;
            let near = &lines[i..lines.len().min(i + 14)];
            if !near.iter().any(|l| l.contains(".style(")) {
                bare.push(format!("{name}:{}", i + 1));
            }
        }
    }
    assert!(boxes > 10, "the scan found only {boxes} boxes");
    assert!(bare.is_empty(), "text boxes with iced's own look: {bare:?}");
}
