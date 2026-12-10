//! Quarantine's two limits (`quarantineRetention.js`, `quarantineSizeCap.js`,
//! `quarantineLimits.js`): an age window and a size cap, both off by
//! default, applied after every removal.
//!
//! Every rule rounds toward keeping: at the limit is not over it, an unknown
//! age is never old, an unmeasured batch never pushes a measured one out,
//! and the newest batch is never dropped for size even when it alone is
//! over the cap. Every batch that goes is named, with the rule that took it.
use serde::Serialize;

use super::quarantine::{Manifest, Store};
use crate::uninstall::options::UninstallOptions;

/// 1024-based, as the Quarantine screen prints sizes.
pub const GIB: u64 = 1024 * 1024 * 1024;
const DAY_MS: f64 = 24.0 * 60.0 * 60.0 * 1000.0;

/// Strictly older than the window; no date, or one in the future, never.
pub fn expired_batches(batches: &[Manifest], now_ms: u64, retention_days: Option<f64>) -> Vec<Manifest> {
    let Some(days) = retention_days.filter(|d| d.is_finite() && *d > 0.0) else { return Vec::new() };
    let cutoff = now_ms as f64 - days * DAY_MS;
    batches.iter().filter(|b| b.created_at.is_some_and(|c| c <= now_ms && (c as f64) < cutoff)).cloned().collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Totals {
    pub total_bytes: u64,
    pub batch_count: usize,
    /// Batches whose size was never recorded: not counted as 0.
    pub unknown_size_count: usize,
    pub exact: bool,
}

pub fn quarantine_totals(batches: &[Manifest]) -> Totals {
    let unknown = batches.iter().filter(|b| b.total_size_bytes.is_none()).count();
    Totals {
        total_bytes: batches.iter().filter_map(|b| b.total_size_bytes).sum(),
        batch_count: batches.len(),
        unknown_size_count: unknown,
        exact: unknown == 0,
    }
}

/// Newest first; a batch with no date at the back (unknown age is not
/// evidence of being new). Stable, so equal dates keep their order.
fn newest_first(batches: &[Manifest]) -> Vec<Manifest> {
    let mut sorted = batches.to_vec();
    sorted.sort_by_key(|b| std::cmp::Reverse(b.created_at));
    sorted
}

/// What has to go to fit, oldest first, never the newest.
pub fn batches_over_cap(batches: &[Manifest], max_bytes: Option<u64>) -> Vec<Manifest> {
    let Some(max) = max_bytes.filter(|m| *m > 0) else { return Vec::new() };
    let sorted = newest_first(batches);
    let mut running = 0u64;
    for (i, b) in sorted.iter().enumerate() {
        running += b.total_size_bytes.unwrap_or(0);
        if i > 0 && running > max {
            return sorted[i..].to_vec();
        }
    }
    Vec::new()
}

/// What one pass did.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PurgeOutcome {
    pub ok: bool,
    pub error: Option<String>,
    pub purged: Vec<Manifest>,
    /// A batch that could not be deleted, and why.
    pub failed: Vec<(Manifest, String)>,
    /// What is left (size pass only).
    pub total_bytes: Option<u64>,
    pub still_over_cap: bool,
}

/// Deletes each batch, inside the quarantine folder only, reporting rather
/// than stopping on one that will not go.
fn delete_each(store: &Store, doomed: Vec<Manifest>, out: &mut PurgeOutcome) {
    for batch in doomed {
        let deleted =
            store.resolve_batch_dir(&batch.batch_dir).is_some_and(|dir| store.delete_permanently(&dir).deleted);
        if deleted {
            out.purged.push(batch);
        } else {
            out.failed.push((batch, "could not be deleted".to_owned()));
        }
    }
}

/// The age pass. Off reads nothing.
pub fn purge_expired(store: &Store, retention_days: Option<f64>, now_ms: u64) -> PurgeOutcome {
    if retention_days.is_none() {
        return PurgeOutcome { ok: true, ..PurgeOutcome::default() };
    }
    let batches = match store.try_list_batches() {
        Ok(b) => b,
        Err(e) => return PurgeOutcome { ok: false, error: Some(e.to_string()), ..PurgeOutcome::default() },
    };
    let mut out = PurgeOutcome { ok: true, ..PurgeOutcome::default() };
    delete_each(store, expired_batches(&batches, now_ms, retention_days), &mut out);
    out
}

/// The size pass, on `batches` when the caller already has them. Off reads
/// nothing.
pub fn purge_oversize(store: &Store, max_bytes: Option<u64>, batches: Option<Vec<Manifest>>) -> PurgeOutcome {
    let Some(max) = max_bytes else { return PurgeOutcome { ok: true, ..PurgeOutcome::default() } };
    let list = match batches.map(Ok).unwrap_or_else(|| store.try_list_batches()) {
        Ok(l) => l,
        Err(e) => return PurgeOutcome { ok: false, error: Some(e.to_string()), ..PurgeOutcome::default() },
    };
    let mut out = PurgeOutcome { ok: true, ..PurgeOutcome::default() };
    delete_each(store, batches_over_cap(&list, Some(max)), &mut out);
    let kept: Vec<Manifest> =
        list.into_iter().filter(|b| !out.purged.iter().any(|p| p.batch_dir == b.batch_dir)).collect();
    let total = quarantine_totals(&kept).total_bytes;
    out.total_bytes = Some(total);
    out.still_over_cap = total > max;
    out
}

/// One batch that went (or would not), as a person can be told about it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Removed {
    pub program_name: String,
    /// `"age"` or `"size"`.
    pub reason: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Both passes, as 3.x's removal route reports them under `limits`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LimitsOutcome {
    pub ok: bool,
    pub purged: Vec<Removed>,
    pub failed: Vec<Removed>,
    pub errors: Vec<String>,
    pub retention_days: Option<f64>,
    pub max_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub still_over_cap: bool,
}

fn note(out: &mut LimitsOutcome, pass: PurgeOutcome, reason: &str) {
    for b in pass.purged {
        out.purged.push(Removed { program_name: b.program_name, reason: reason.into(), error: None });
    }
    for (b, e) in pass.failed {
        out.failed.push(Removed { program_name: b.program_name, reason: reason.into(), error: Some(e) });
    }
    if let Some(e) = pass.error.filter(|_| !pass.ok) {
        out.errors.push(e);
    }
}

/// Age, then size: an expired batch goes for being expired whatever the
/// total is, and the size pass decides on what the age pass left. The size
/// pass still runs when the age pass failed; both off reads nothing.
pub fn enforce(store: &Store, opts: &UninstallOptions, now_ms: u64) -> LimitsOutcome {
    let mut out = LimitsOutcome {
        ok: true,
        purged: Vec::new(),
        failed: Vec::new(),
        errors: Vec::new(),
        retention_days: opts.retention_days,
        max_bytes: opts.max_bytes,
        total_bytes: None,
        still_over_cap: false,
    };
    if opts.retention_days.is_none() && opts.max_bytes.is_none() {
        return out;
    }
    note(&mut out, purge_expired(store, opts.retention_days, now_ms), "age");
    let mut remaining = None;
    if opts.max_bytes.is_some() {
        match store.try_list_batches() {
            Ok(list) => remaining = Some(list),
            Err(e) => out.errors.push(e.to_string()),
        }
    }
    let by_size = purge_oversize(store, opts.max_bytes, remaining);
    out.total_bytes = by_size.total_bytes;
    out.still_over_cap = by_size.still_over_cap;
    note(&mut out, by_size, "size");
    out.ok = out.errors.is_empty();
    out
}
