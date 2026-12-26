//! What the screen says, for the page and the screen reader alike.
use prune_core::programs::view::format_bytes;
use prune_core::similar_photos::Photo;

use super::Similar;
use crate::disk_map::Ctx;

pub(super) fn reading(s: &Similar, c: &Ctx) -> String {
    let (done, total) = s.read();
    c.ta("similarPhotos.reading", &[("done", done.to_string().into()), ("total", total.to_string().into())])
}

/// What the reading found, and what it left out.
pub(super) fn summary(s: &Similar, c: &Ctx) -> Vec<String> {
    let Some(found) = &s.found else { return Vec::new() };
    let mut out = vec![c.ta("similarPhotos.looked", &[("count", found.looked.to_string().into())])];
    if found.pairs.is_empty() {
        out.push(c.t("similarPhotos.none"));
    }
    if found.skipped > 0 {
        out.push(c.ta("similarPhotos.skipped", &[("count", found.skipped.to_string().into())]));
    }
    if found.capped {
        out.push(c.t("similarPhotos.capped"));
    }
    out
}

pub(super) fn name(photo: &Photo) -> &str {
    photo.path.rsplit('\\').next().unwrap_or(&photo.path)
}

pub(super) fn folder(photo: &Photo) -> &str {
    photo.path.rsplit_once('\\').map_or("", |(folder, _)| folder)
}

/// Its size in pixels and on the disk.
pub(super) fn measure(photo: &Photo, c: &Ctx) -> String {
    format!("{} \u{00d7} {} \u{00b7} {}", photo.width, photo.height, format_bytes(Some(photo.bytes), c.units))
}

pub(super) fn alike(score: u8, c: &Ctx) -> String {
    c.ta("similarPhotos.alike", &[("percent", score.to_string().into())])
}

pub(super) fn counted(key: &str, s: &Similar, c: &Ctx) -> String {
    c.ta(key, &[("count", s.ticked.len().to_string().into())])
}

pub(super) fn page_of(s: &Similar, c: &Ctx) -> String {
    c.ta("similarPhotos.page", &[("n", (s.page + 1).to_string().into()), ("total", s.pages().to_string().into())])
}
