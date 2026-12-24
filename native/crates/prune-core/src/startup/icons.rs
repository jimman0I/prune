//! Each entry's picture (`startupIcons.js`, `squirrelStub.js`).
use std::collections::HashMap;
use std::path::Path;

use super::model::Item;
use super::shortcut;
use crate::programs::icons::{IconImage, extract_many, file_type_icon, type_icon_extension};

/// `C:\App\Update.exe --processStart App.exe` starts `App.exe` out of the
/// newest `app-1.2.3` folder beside it, and that is the one with a picture.
pub fn started_by_updater(executable: &str, command: &str) -> Option<String> {
    if !executable.to_lowercase().ends_with(r"\update.exe") {
        return None;
    }
    let lower = command.to_ascii_lowercase();
    let at = lower.find("--processstart")? + "--processstart".len();
    let rest = &command[at..];
    let rest = if lower[at..].starts_with("andwait") { &rest["andwait".len()..] } else { rest };
    let rest = rest.strip_prefix('=').or_else(|| Some(rest.trim_start()).filter(|r| r.len() < rest.len()))?;
    let name = match rest.strip_prefix('"') {
        Some(quoted) => quoted.split_once('"')?.0,
        None => rest.split([' ', '\t', '"']).next()?,
    };
    if name.is_empty() || name.starts_with('-') || name.contains(['\\', '/', ':']) {
        return None;
    }
    let root = Path::new(executable).parent()?;
    let version = |folder: &str| -> Option<Vec<u64>> {
        folder.strip_prefix("app-")?.split('.').map(|n| n.parse().ok()).collect()
    };
    let folders = std::fs::read_dir(root).ok()?.flatten().map(|f| f.file_name().to_string_lossy().into_owned());
    let newest = folders.filter_map(|f| Some((version(&f)?, f))).max()?.1;
    let found = root.join(newest).join(name);
    found.exists().then(|| found.display().to_string())
}

/// `C:\App\app.dll,3`: which picture of the file the command names.
fn index_in(command: &str) -> i32 {
    let command = command.trim();
    if command.starts_with('"') {
        return 0;
    }
    let digits = command.rsplit_once(',').map_or("", |(_, d)| d);
    if (1..=4).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit()) {
        digits.parse().unwrap_or(0)
    } else {
        0
    }
}

/// The file an entry's picture is in, and which one in it.
pub fn source_of(item: &Item) -> Option<(String, i32)> {
    let exe = item.executable.clone()?;
    if item.is_shortcut {
        let there = |p: &str| !p.is_empty() && Path::new(p).exists();
        let link = shortcut::read(&exe).unwrap_or_default();
        return Some(if there(&link.icon.0) {
            link.icon
        } else if there(&link.target) {
            (link.target, 0)
        } else {
            (exe, 0)
        });
    }
    let index = index_in(&item.command);
    let exe = exe.strip_suffix(&format!(",{index}")).map(str::to_owned).unwrap_or(exe);
    Some((started_by_updater(&exe, &item.command).unwrap_or(exe), index))
}

/// Pictures by entry id. An entry with none keeps its lettered tile.
pub fn load(items: &[Item]) -> HashMap<String, IconImage> {
    let sources: Vec<(&str, (String, i32))> =
        items.iter().filter_map(|i| Some((i.id.as_str(), source_of(i)?))).collect();
    let mut distinct: Vec<(String, i32)> = sources.iter().map(|s| s.1.clone()).collect();
    distinct.sort();
    distinct.dedup();
    let extracted: HashMap<_, _> = extract_many(&distinct).into_iter().collect();
    let mut by_type: HashMap<String, Option<IconImage>> = HashMap::new();
    let mut out = HashMap::new();
    for (id, source) in sources {
        let own = extracted.get(&source).cloned().flatten();
        let image = own.or_else(|| {
            let kind = type_icon_extension(&source.0)?;
            by_type.entry(kind.clone()).or_insert_with(|| file_type_icon(&kind)).clone()
        });
        out.extend(image.map(|i| (id.to_owned(), i)));
    }
    out
}
