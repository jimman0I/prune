//! Every cookie domain on this PC, with how many cookies each has, for the keep
//! list's picker (3.x `cleanerActions/cookieDomains.js`).
use std::collections::HashMap;
use std::path::Path;

use rusqlite::OpenFlags;

use super::cookie::detect_table;
use super::cookie_sql::normalize_domain;
use super::sqlite::{classify, open_with};
use crate::clean::expand::expand_path;
use crate::clean::glob::resolve_action_paths;
use crate::clean::guards::Held;
use crate::clean::rules::{Action, Rule};

/// The cookie databases the rules' `cookie` actions name, the same ones a clean
/// would use: a second hard-coded list would drift the first time a rule changed.
pub fn cookie_db_paths(rules: &[Rule]) -> Vec<String> {
    rules
        .iter()
        .flat_map(|rule| &rule.actions)
        .filter_map(|action| match action {
            Action::Cookie { path } => Some(path),
            _ => None,
        })
        .flat_map(|path| resolve_action_paths(&expand_path(path)))
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainCount {
    pub domain: String,
    pub count: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CookieDomains {
    /// Most cookies first.
    pub domains: Vec<DomainCount>,
    /// Databases that could not be read, each with why.
    pub errors: Vec<Held>,
}

fn hosts_of(path: &str) -> Result<Vec<(String, u64)>, String> {
    let table = match detect_table(path) {
        Ok(Some(t)) => t,
        Ok(None) => return Err("not a recognized cookie database".to_owned()),
        Err(e) => return Err(format!("not a valid cookie database: {e}")),
    };
    let read = |e: rusqlite::Error| format!("could not read cookies: {}", classify(e));
    let conn = open_with(Path::new(path), OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("could not read cookies: {e}"))?;
    let mut query = conn
        .prepare(&format!("SELECT {0}, COUNT(*) FROM {1} GROUP BY {0}", table.host_column(), table.table()))
        .map_err(read)?;
    let rows = query
        .query_map([], |row| Ok((row.get::<_, Option<String>>(0)?, u64::try_from(row.get::<_, i64>(1)?).unwrap_or(0))))
        .map_err(read)?;
    let mut out = Vec::new();
    for row in rows {
        let (host, count) = row.map_err(read)?;
        if let Some(host) = host.filter(|h| !h.is_empty()) {
            out.push((host, count));
        }
    }
    Ok(out)
}

/// The domains across `paths` (missing files are skipped). A database that cannot
/// be read goes into `errors` and does not stop the rest.
pub fn list_domains(paths: &[String]) -> CookieDomains {
    let mut counts: Vec<DomainCount> = Vec::new();
    let mut at: HashMap<String, usize> = HashMap::new();
    let mut errors = Vec::new();
    for path in paths.iter().filter(|p| Path::new(p).exists()) {
        match hosts_of(path) {
            Err(reason) => errors.push(Held { path: path.clone(), reason }),
            Ok(rows) => {
                for (host, count) in rows {
                    let domain = normalize_domain(&host);
                    match at.get(&domain) {
                        Some(&i) => counts[i].count += count,
                        None => {
                            at.insert(domain.clone(), counts.len());
                            counts.push(DomainCount { domain, count });
                        }
                    }
                }
            }
        }
    }
    // Stable: equal counts keep the order they were first seen in.
    counts.sort_by_key(|d| std::cmp::Reverse(d.count));
    CookieDomains { domains: counts, errors }
}
