//! "Install with monitoring": watch an installation as it happens (3.x
//! `installMonitor.js`, `installSnapshot.js`, `installTraces.js`).
//!
//! Take a "before" picture, run the installer, take an "after" picture, and
//! keep the difference. Uninstalling that program later then knows exactly
//! what its installer put on the machine, whatever it was named: what the
//! trace lists that is still there comes back as certain leftovers
//! (`leftovers::traces`).
pub mod files;
pub mod session;
pub mod snapshot;
pub mod tracefile;
pub mod traces;
