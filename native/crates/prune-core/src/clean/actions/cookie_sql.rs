//! What a cookie database looks like, and which rows a keep list keeps (3.x
//! `cleanerActions/cookieSql.js`).
//!
//! 3.x builds the keep condition as SQL text, escaping each domain by hand
//! because its command-line tool cannot bind values, and chains every domain
//! with `OR`, which SQLite refuses past a few hundred terms. Here the domains are
//! bound into a temporary table (which lives in memory, never in the cookie
//! file), so nothing needs escaping and there is no limit; the matching is the
//! same: a host is kept when it **is** a kept domain, or ends with `.` and it.

/// The keep list's temporary table. Created on the connection doing the work.
pub const KEEP_TABLE: &str = "temp.prune_keep";

/// Normalises one keep-list entry the standard way before matching: lower-cased,
/// with any **single** leading dot stripped.
pub fn normalize_domain(domain: &str) -> String {
    domain.strip_prefix('.').unwrap_or(domain).to_lowercase()
}

/// The condition that is true for a row whose host is kept, for `host_column`.
///
/// `=` is exact (and the domains are lower-cased); `LIKE` ignores the case of
/// ASCII letters and treats `_` and `%` as wildcards, so a domain with one keeps
/// at least what 3.x keeps. A row with no host is neither, so `NOT (...)` leaves
/// it in place, as 3.x's does.
pub fn kept_condition(host_column: &str) -> String {
    format!(
        "({host_column} IN (SELECT d FROM {KEEP_TABLE}) OR EXISTS (SELECT 1 FROM {KEEP_TABLE} k WHERE {host_column} LIKE '%.' || k.d))"
    )
}
