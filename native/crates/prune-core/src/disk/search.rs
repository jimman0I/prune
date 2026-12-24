//! The search box: plain text, `*` and `?`, or `/a regular expression/` (3.x
//! `lib/searchFilter.js`).
use regex::{Regex, RegexBuilder};

const MAX_INPUT: usize = 1024;

#[derive(Debug, Clone, Default)]
pub struct Filter {
    kind: Kind,
    /// Text with a slash in it is about where a file is, not what it is called.
    uses_path: bool,
}

#[derive(Debug, Clone, Default)]
enum Kind {
    #[default]
    Everything,
    Text(String),
    /// Matched in lower case.
    Wildcard(Regex),
    /// Says for itself whether case matters.
    Pattern(Regex),
}

impl Filter {
    /// The error is why a regular expression does not work.
    pub fn new(text: &str) -> Result<Filter, String> {
        let raw = text.trim();
        if raw.is_empty() {
            return Ok(Filter::default());
        }
        if let Some((source, flags)) = as_regex(raw) {
            if let Some(bad) = flags.chars().find(|f| !matches!(f, 'i' | 's' | 'm' | 'u')) {
                return Err(format!("Unknown flag \"{bad}\"."));
            }
            let pattern = RegexBuilder::new(source)
                .case_insensitive(flags.is_empty() || flags.contains('i'))
                .dot_matches_new_line(flags.contains('s'))
                .multi_line(flags.contains('m'))
                .size_limit(1 << 20)
                .build()
                .map_err(|e| {
                    e.to_string().lines().last().unwrap_or_default().trim_start_matches("error: ").to_owned()
                })?;
            return Ok(Filter { kind: Kind::Pattern(pattern), uses_path: false });
        }
        let lower = raw.to_lowercase();
        let uses_path = raw.contains(['\\', '/']);
        if !raw.contains(['*', '?']) {
            return Ok(Filter { kind: Kind::Text(lower), uses_path });
        }
        let mut source = String::from("(?s)^");
        for c in lower.chars() {
            match c {
                '*' => source.push_str(".*"),
                '?' => source.push('.'),
                c => source.push_str(&regex::escape(c.encode_utf8(&mut [0; 4]))),
            }
        }
        source.push('$');
        let pattern = Regex::new(&source).map_err(|e| e.to_string())?;
        Ok(Filter { kind: Kind::Wildcard(pattern), uses_path })
    }

    pub fn is_active(&self) -> bool {
        !matches!(self.kind, Kind::Everything)
    }

    pub fn matches(&self, name: &str, path: &str) -> bool {
        let text = if self.uses_path { path } else { name };
        match &self.kind {
            Kind::Everything => true,
            Kind::Text(wanted) => text.to_lowercase().contains(wanted.as_str()),
            Kind::Wildcard(pattern) => pattern.is_match(beginning(&text.to_lowercase())),
            Kind::Pattern(pattern) => pattern.is_match(beginning(text)),
        }
    }
}

fn beginning(text: &str) -> &str {
    let end = (0..=text.len().min(MAX_INPUT)).rev().find(|i| text.is_char_boundary(*i));
    &text[..end.unwrap_or(0)]
}

/// `/source/flags`.
fn as_regex(raw: &str) -> Option<(&str, &str)> {
    let (source, flags) = raw.strip_prefix('/')?.rsplit_once('/')?;
    (!source.is_empty() && flags.bytes().all(|b| b.is_ascii_lowercase())).then_some((source, flags))
}
