//! The rule every leftover search matches names by (`leftoverPattern.js`,
//! `leftoverMatch.js`), without a regular-expression engine.
//!
//! 3.x built a regex of escaped literal terms joined by `|`, each with
//! `(?<![A-Za-z0-9])` in front and, for a term of three characters or fewer
//! and for every single word (token), `(?![A-Za-z0-9])` behind, matched
//! case-insensitively. That is all the regexes ever expressed, so it is
//! written out here directly:
//!
//! - a term must start a word: the character before it is not an ASCII
//!   letter or digit (`msteams` does not contain `steam`);
//! - a short term or a token must end one too (`jim` is not in `jimmanol`,
//!   the token `steam` is not in `steamlink`), while an ordinary term stays
//!   open at the end, because a program's own keys extend its name;
//! - no usable term is no pattern, never one that matches everything.
use super::model::Confidence;

/// A term of this many characters or fewer must end a word as well.
const SHORT_TERM_LENGTH: usize = 3;

/// The shortest compact name worth searching for: four is the first length
/// at which "7Zip" or "GoPro" is a name rather than a word fragment.
const MIN_COMPACT_LENGTH: usize = 4;

/// A program's name written the way folders and keys are so often named: its
/// words run together, no spaces or punctuation (`File Converter` becomes
/// `FileConverter`, `7-Zip` becomes `7Zip`). `None` for a one-word name or a
/// result too short to mean anything (`leftoverPattern.js` `compactName`).
///
/// Found by uninstalling File Converter and comparing with another tool: the
/// program's own folder and its tracing keys never matched the name with its
/// literal space.
pub fn compact_name(name: &str) -> Option<String> {
    let words: Vec<&str> = name.trim().split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect();
    if words.len() < 2 {
        return None;
    }
    let compact: String = words.concat();
    (compact.chars().count() >= MIN_COMPACT_LENGTH).then_some(compact)
}

/// The terms a product NAME is searched under: the name itself and, when it
/// has more than one word, the same words run together. The publisher gets no
/// second spelling: a publisher's folder is shared by everything it makes.
pub fn name_terms(name: &str) -> Vec<String> {
    let mut terms = vec![name.to_owned()];
    terms.extend(compact_name(name));
    terms
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Term {
    text: String,
    folded: Vec<char>,
    closed_end: bool,
}

/// One program's search: any of its terms, by the rules above.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    terms: Vec<Term>,
}

/// Simple one-to-one case folding, as JavaScript's and .NET's
/// case-insensitive matching use.
fn fold(c: char) -> char {
    let mut lower = c.to_lowercase();
    match (lower.next(), lower.next()) {
        (Some(l), None) => l,
        _ => c,
    }
}

fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric()
}

impl Term {
    fn new(text: &str, closed_end: bool) -> Self {
        Term { text: text.to_owned(), folded: text.chars().map(fold).collect(), closed_end }
    }

    fn found_in(&self, text: &[char]) -> bool {
        let n = self.folded.len();
        if n == 0 || n > text.len() {
            return false;
        }
        (0..=text.len() - n).any(|start| {
            let before_ok = start == 0 || !is_word_char(text[start - 1]);
            let after_ok = !self.closed_end || text.get(start + n).is_none_or(|&c| !is_word_char(c));
            before_ok && after_ok && text[start..start + n].iter().map(|&c| fold(c)).eq(self.folded.iter().copied())
        })
    }
}

impl Pattern {
    /// `buildSearchPattern(...terms)`: each term trimmed, blanks dropped.
    pub fn search(terms: &[&str]) -> Option<Pattern> {
        let terms: Vec<Term> = terms
            .iter()
            .map(|t| t.trim())
            .filter(|t| !t.is_empty())
            .map(|t| Term::new(t, t.chars().count() <= SHORT_TERM_LENGTH))
            .collect();
        (!terms.is_empty()).then_some(Pattern { terms })
    }

    /// The pattern for one program: its name (and the name run together)
    /// and, if there is one, its publisher. `buildSearchPattern(...nameTerms(
    /// name), publisher)` in 3.x.
    pub fn for_program(name: &str, publisher: Option<&str>) -> Option<Pattern> {
        let mut terms = name_terms(name);
        terms.extend(publisher.map(str::to_owned));
        let refs: Vec<&str> = terms.iter().map(String::as_str).collect();
        Pattern::search(&refs)
    }

    /// `buildTokenPattern(tokens)`: whole words, closed at both ends.
    pub fn tokens(tokens: &[String]) -> Option<Pattern> {
        let terms: Vec<Term> = tokens.iter().filter(|t| !t.is_empty()).map(|t| Term::new(t, true)).collect();
        (!terms.is_empty()).then_some(Pattern { terms })
    }

    /// Either pattern: the `${named}|${extra}` joins of 3.x's scripts.
    pub fn either(a: Option<Pattern>, b: Option<Pattern>) -> Option<Pattern> {
        match (a, b) {
            (Some(mut a), Some(b)) => {
                a.terms.extend(b.terms);
                Some(a)
            }
            (a, b) => a.or(b),
        }
    }

    pub fn is_match(&self, text: &str) -> bool {
        let chars: Vec<char> = text.chars().collect();
        self.terms.iter().any(|t| t.found_in(&chars))
    }

    /// The terms searched on, as given (trimmed).
    pub fn terms(&self) -> Vec<&str> {
        self.terms.iter().map(|t| t.text.as_str()).collect()
    }
}

/// The three patterns a result is judged by (`buildMatchers`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Matchers {
    pub name: Option<Pattern>,
    pub publisher: Option<Pattern>,
    pub token: Option<Pattern>,
}

impl Matchers {
    pub fn new(name: &str, publisher: &str, tokens: &[String]) -> Self {
        Matchers {
            name: Pattern::for_program(name, None),
            publisher: Pattern::search(&[publisher]),
            token: Pattern::tokens(tokens),
        }
    }
}

/// `classifyLabel`: the product's own name is likely; anything else that
/// matched (the publisher, one word of the name) is only possible.
/// Certainty comes from the program's own folders, never from names.
pub fn classify_label(label: &str, matchers: &Matchers) -> Confidence {
    if matchers.name.as_ref().is_some_and(|p| p.is_match(label)) { Confidence::Likely } else { Confidence::Possible }
}
