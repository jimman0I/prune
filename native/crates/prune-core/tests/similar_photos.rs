//! Similar photos: what counts as alike, and reading real pictures. The
//! pictures are made here, in a temp folder.
#![cfg(windows)]
use std::path::Path;

use prune_core::clean::cancel::Cancel;
use prune_core::disk::exclude::Exclusions;
use prune_core::similar_photos::{find, print, score, thumbnail};

/// A picture with shapes that survive being resized.
fn scene(width: u32, height: u32, turn: u32) -> Vec<u8> {
    let mut out = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let (u, v) = (x * 8 / width, y * 8 / height);
            let light = if (u * (3 + turn) + v * (5 + turn * 2)) % 7 < 3 { 210 } else { 40 };
            out.extend([light, (u * 30) as u8, (v * 30) as u8, 255]);
        }
    }
    out
}

fn flat(shade: u8) -> Vec<u8> {
    [shade, shade, shade, 255].repeat(32 * 32)
}

fn save(path: &Path, width: u32, height: u32, rgba: &[u8]) {
    let mut out = png::Encoder::new(std::fs::File::create(path).unwrap(), width, height);
    out.set_color(png::ColorType::Rgba);
    out.write_header().unwrap().write_image_data(rgba).unwrap();
}

#[test]
fn a_resized_copy_is_alike_and_another_picture_is_not() {
    let original = print(&scene(32, 32, 0), 640, 480);
    assert_eq!(score(&original, &print(&scene(32, 32, 0), 320, 240)), Some(100));
    assert_eq!(score(&original, &print(&scene(32, 32, 1), 640, 480)), None);
    // The same pixels in another shape are another picture.
    assert_eq!(score(&original, &print(&scene(32, 32, 0), 480, 480)), None);
}

#[test]
fn plain_pictures_only_match_when_the_shade_is_the_same() {
    let grey = print(&flat(120), 100, 100);
    assert!(score(&grey, &print(&flat(121), 100, 100)).is_some());
    assert_eq!(score(&grey, &print(&flat(135), 100, 100)), None);
}

#[test]
fn a_folder_is_read_and_pairs_are_found_with_the_likeliest_first() {
    let dir = std::env::temp_dir().join(format!("prune-photos-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    save(&dir.join("a.png"), 640, 480, &scene(640, 480, 0));
    save(&dir.join("sub").join("a-small.png"), 320, 240, &scene(320, 240, 0));
    save(&dir.join("other.png"), 640, 480, &scene(640, 480, 1));
    std::fs::write(dir.join("broken.jpg"), b"not a picture").unwrap();
    std::fs::write(dir.join("notes.txt"), b"text").unwrap();
    let folder = dir.to_string_lossy().into_owned();
    let found = find(&folder, &Exclusions::default(), &Cancel::never(), &|_, _| {}).unwrap();
    let small = thumbnail(&found.photos[0].path, 160).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!((found.looked, found.skipped, found.capped), (4, 1, false));
    assert_eq!(found.pairs.len(), 1, "{found:?}");
    assert!(found.pairs[0].score >= 90);
    let mut names: Vec<&str> = found.photos.iter().map(|p| p.path.rsplit('\\').next().unwrap()).collect();
    names.sort();
    assert_eq!(names, ["a-small.png", "a.png"]);
    assert!(small.width.max(small.height) == 160 && small.rgba.len() == (small.width * small.height * 4) as usize);
}
