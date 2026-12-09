//! The scan for a program whose own uninstaller cannot run
//! (`forcedUninstall.scanForcedUninstall`): the ordinary scan, plus the
//! program's own Add/Remove entry, which a working uninstaller would have
//! removed itself and which is the reason a dead entry stays listed.
use super::model::{Anchors, RegistryItem, ScanMode, ScanResult};
use super::registry::canonical_key_path;
use super::scan::{ScanRequest, ScanSources, scan_for_leftovers};
use crate::programs::model::Program;

pub const NEEDS_A_NAME: &str = "A program name or folder is required to scan for leftovers.";

/// The typed name, else the last segment of the given folder (installers
/// name folders after the product). Neither is an error: an empty search
/// would offer the whole machine.
pub fn scan_forced_uninstall(
    name: &str,
    publisher: &str,
    registry_key: Option<&str>,
    mode: ScanMode,
    anchors: &Anchors,
    installed: &[Program],
    src: &ScanSources,
) -> Result<ScanResult, String> {
    let typed = name.trim();
    let folder = anchors.install_location.as_deref().unwrap_or("").trim().trim_end_matches(['\\', '/']);
    let term = if typed.is_empty() { folder.rsplit(['\\', '/']).next().unwrap_or("") } else { typed };
    if term.is_empty() {
        return Err(NEEDS_A_NAME.to_owned());
    }
    let mut with_key = anchors.clone();
    if let Some(key) = registry_key.filter(|k| !k.is_empty()) {
        with_key.registry_key = Some(key.to_owned());
    }
    let req = ScanRequest {
        name: term.to_owned(),
        publisher: publisher.to_owned(),
        mode,
        anchors: with_key,
        ..ScanRequest::default()
    };
    let mut result = scan_for_leftovers(&req, installed, src);

    if let Some(key) = registry_key.filter(|k| !k.is_empty()) {
        let target = canonical_key_path(key);
        match result.registry_keys.items.iter_mut().find(|i| canonical_key_path(&i.path) == target) {
            Some(existing) => existing.is_uninstall_entry = true,
            None => result
                .registry_keys
                .items
                .insert(0, RegistryItem { path: key.to_owned(), is_uninstall_entry: true, ..RegistryItem::default() }),
        }
    }
    Ok(result)
}
