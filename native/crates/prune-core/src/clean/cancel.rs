//! A Stop that a long walk can see.
//!
//! 3.x's scans were synchronous and could not be interrupted ("per-rule
//! granularity is the honest limit"). A native worker thread checks this flag as
//! it goes, per directory and per file, so Stop is prompt even inside a 33 GB
//! shader cache. A scan that is cancelled returns nothing worth showing and its
//! caller drops it, never presenting a partial figure as a measurement; a clean
//! that is cancelled still finishes the rule it is in (a batch half-moved into
//! Quarantine is worse than a finished one), which is the caller's rule, not this
//! flag's.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Cloneable: every copy sees the same flag.
#[derive(Debug, Clone, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn new() -> Cancel {
        Cancel::default()
    }

    /// A flag nobody holds the other end of: it is never set.
    pub fn never() -> Cancel {
        Cancel::default()
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}
