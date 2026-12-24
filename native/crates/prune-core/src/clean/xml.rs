//! A small, strict XML reader, for cleaner files and nothing else (3.x
//! `lib/xmlParse.js`).
//!
//! It builds a tree of elements and does nothing more: it never fetches,
//! includes, validates or expands. A DOCTYPE with an internal subset (the only
//! place entities can be declared, so where "billion laughs" lives) is refused,
//! and only the five predefined entities and numeric references are decoded. It
//! keeps its own stack, and caps depth and element count. It is strict where
//! leniency would hide a broken file, because importing half a cleaner is worse
//! than importing none.
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl fmt::Display for XmlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (line {}, column {})", self.message, self.line, self.column)
    }
}

impl std::error::Error for XmlError {}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Element {
    pub name: String,
    pub attrs: HashMap<String, String>,
    pub children: Vec<Element>,
    /// The text directly inside, not that of the children.
    pub text: String,
}

impl Element {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.get(name).map(String::as_str)
    }
    pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Element> {
        self.children.iter().filter(move |c| c.name == name)
    }
    pub fn first_child(&self, name: &str) -> Option<&Element> {
        self.children.iter().find(|c| c.name == name)
    }
    /// The element's own text, trimmed, with runs of white space collapsed.
    pub fn collapsed_text(&self) -> String {
        self.text.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub max_depth: usize,
    pub max_nodes: usize,
}

pub const DEFAULT_LIMITS: Limits = Limits { max_depth: 64, max_nodes: 50_000 };

fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r')
}

/// Every byte of a character beyond ASCII counts, so a name never ends inside one.
fn is_name_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b == b':' || b >= 0x80
}

fn is_name_byte(b: u8) -> bool {
    is_name_start(b) || b.is_ascii_digit() || b == b'-' || b == b'.'
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Reader<'a> {
    fn fail<T>(&self, message: impl Into<String>, at: usize) -> Result<T, XmlError> {
        let (mut line, mut column) = (1, 1);
        for (i, c) in self.text.char_indices() {
            if i >= at {
                break;
            }
            if c == '\n' {
                (line, column) = (line + 1, 1);
            } else {
                column += 1;
            }
        }
        Err(XmlError { message: message.into(), line, column })
    }

    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn starts(&self, what: &str) -> bool {
        self.text[self.at..].starts_with(what)
    }

    /// Where `what` next begins, from `from`.
    fn find(&self, what: &str, from: usize) -> Option<usize> {
        self.text.get(from..)?.find(what).map(|i| from + i)
    }

    fn skip_space(&mut self) {
        while self.peek().is_some_and(is_space) {
            self.at += 1;
        }
    }

    fn name(&mut self) -> Result<&'a str, XmlError> {
        let start = self.at;
        if !self.peek().is_some_and(is_name_start) {
            return self.fail("Expected a name", start);
        }
        while self.peek().is_some_and(is_name_byte) {
            self.at += 1;
        }
        Ok(&self.text[start..self.at])
    }

    /// `&...;` references in `raw`, which began at `base`.
    fn decode(&self, raw: &str, base: usize) -> Result<String, XmlError> {
        let mut out = String::with_capacity(raw.len());
        let mut from = 0;
        while let Some(amp) = raw[from..].find('&').map(|i| from + i) {
            out.push_str(&raw[from..amp]);
            let Some(semi) = raw[amp..].find(';').map(|i| amp + i) else {
                return self.fail("An & with no matching ;", base + amp);
            };
            let name = &raw[amp + 1..semi];
            let c = match name {
                "lt" => Some('<'),
                "gt" => Some('>'),
                "amp" => Some('&'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ => match name.strip_prefix('#') {
                    Some(number) => {
                        let (digits, radix) = match number.strip_prefix(['x', 'X']) {
                            Some(hex) => (hex, 16),
                            None => (number, 10),
                        };
                        let valid =
                            !digits.is_empty() && digits.len() <= 8 && digits.chars().all(|d| d.is_digit(radix));
                        let c = valid
                            .then(|| u32::from_str_radix(digits, radix).ok())
                            .flatten()
                            .filter(|&code| code > 0)
                            .and_then(char::from_u32);
                        if c.is_none() {
                            return self.fail(format!("Bad character reference &{name};"), base + amp);
                        }
                        c
                    }
                    None => return self.fail(format!("Unknown entity &{name};"), base + amp),
                },
            };
            out.extend(c);
            from = semi + 1;
        }
        out.push_str(&raw[from..]);
        Ok(out)
    }

    /// Skips a DOCTYPE that declares nothing.
    fn doctype(&mut self) -> Result<(), XmlError> {
        let bytes = self.text.as_bytes();
        let mut k = self.at + "<!DOCTYPE".len();
        let mut quote = None;
        while k < bytes.len() {
            let b = bytes[k];
            match quote {
                Some(q) if b == q => quote = None,
                Some(_) => {}
                None if b == b'"' || b == b'\'' => quote = Some(b),
                None if b == b'[' => return self.fail("A DOCTYPE with an internal DTD subset is not supported", k),
                None if b == b'>' => {
                    self.at = k + 1;
                    return Ok(());
                }
                None => {}
            }
            k += 1;
        }
        self.fail("Unterminated DOCTYPE", self.at)
    }

    /// The attributes of a start tag, and whether it closes itself.
    fn attributes(&mut self) -> Result<(HashMap<String, String>, bool), XmlError> {
        let mut attrs = HashMap::new();
        loop {
            let before = self.at;
            self.skip_space();
            match self.peek() {
                None => return self.fail("Unterminated tag", self.at),
                Some(b'>') => {
                    self.at += 1;
                    return Ok((attrs, false));
                }
                Some(b'/') => {
                    if !self.starts("/>") {
                        return self.fail("Expected /> to end the tag", self.at);
                    }
                    self.at += 2;
                    return Ok((attrs, true));
                }
                Some(_) if self.at == before => return self.fail("Expected whitespace between attributes", self.at),
                Some(_) => {}
            }
            let name = self.name()?;
            self.skip_space();
            if self.peek() != Some(b'=') {
                return self.fail(format!("Attribute {name} has no value"), self.at);
            }
            self.at += 1;
            self.skip_space();
            let quote = match self.peek() {
                Some(b'"') => "\"",
                Some(b'\'') => "'",
                _ => return self.fail(format!("Attribute {name} must be quoted"), self.at),
            };
            let Some(close) = self.find(quote, self.at + 1) else {
                return self.fail(format!("Unterminated value for {name}"), self.at);
            };
            let start = self.at + 1;
            let raw = &self.text[start..close];
            if let Some(i) = raw.find('<') {
                return self.fail(format!("A < is not allowed in the value of {name}"), start + i);
            }
            let value = self.decode(raw, start)?;
            if attrs.insert(name.to_owned(), value).is_some() {
                return self.fail(format!("Duplicate attribute {name}"), self.at);
            }
            self.at = close + 1;
        }
    }
}

pub fn parse(input: &str) -> Result<Element, XmlError> {
    parse_with(input, DEFAULT_LIMITS)
}

pub fn parse_with(input: &str, limits: Limits) -> Result<Element, XmlError> {
    let text = input.strip_prefix('\u{feff}').unwrap_or(input);
    let mut r = Reader { text, at: 0 };
    let mut stack: Vec<Element> = Vec::new();
    let mut root: Option<Element> = None;
    let mut nodes = 0;
    // A closed element joins its parent, or becomes the root.
    let close = |element: Element, stack: &mut Vec<Element>, root: &mut Option<Element>| match stack.last_mut() {
        Some(parent) => parent.children.push(element),
        None => *root = Some(element),
    };

    while r.at < text.len() {
        let lt = r.find("<", r.at);
        let end = lt.unwrap_or(text.len());
        if end > r.at {
            let chunk = &text[r.at..end];
            match stack.last() {
                None => {
                    if let Some(i) = chunk.bytes().position(|b| !is_space(b)) {
                        return r.fail("Text outside the root element", r.at + i);
                    }
                }
                Some(_) => {
                    let decoded = r.decode(chunk, r.at)?;
                    if let Some(top) = stack.last_mut() {
                        top.text.push_str(&decoded);
                    }
                }
            }
        }
        let Some(lt) = lt else { break };
        r.at = lt;

        if r.starts("<!--") {
            let Some(end) = r.find("-->", r.at + 4) else { return r.fail("Unterminated comment", r.at) };
            r.at = end + 3;
        } else if r.starts("<![CDATA[") {
            let Some(top) = stack.last_mut() else { return r.fail("CDATA outside the root element", r.at) };
            let Some(end) = r.find("]]>", r.at + 9) else { return r.fail("Unterminated CDATA section", r.at) };
            top.text.push_str(&text[r.at + 9..end]);
            r.at = end + 3;
        } else if r.starts("<?") {
            let Some(end) = r.find("?>", r.at + 2) else {
                return r.fail("Unterminated processing instruction", r.at);
            };
            r.at = end + 2;
        } else if r.starts("<!DOCTYPE") {
            if root.is_some() || !stack.is_empty() {
                return r.fail("DOCTYPE in the wrong place", r.at);
            }
            r.doctype()?;
        } else if r.starts("<!") {
            return r.fail("Unsupported markup declaration", r.at);
        } else if r.starts("</") {
            r.at += 2;
            let name = r.name()?;
            r.skip_space();
            if r.peek() != Some(b'>') {
                return r.fail("Expected > to end the closing tag", r.at);
            }
            let Some(top) = stack.pop() else {
                return r.fail(format!("Closing tag </{name}> with nothing open"), r.at);
            };
            if top.name != name {
                return r.fail(format!("Closing tag </{name}> does not match <{}>", top.name), r.at);
            }
            close(top, &mut stack, &mut root);
            r.at += 1;
        } else {
            r.at += 1;
            let tag_at = r.at;
            let name = r.name()?;
            if stack.is_empty() && root.is_some() {
                return r.fail("More than one root element", tag_at);
            }
            let (attrs, self_closing) = r.attributes()?;
            nodes += 1;
            if nodes > limits.max_nodes {
                return r.fail(format!("More than {} elements", limits.max_nodes), tag_at);
            }
            let element = Element { name: name.to_owned(), attrs, children: Vec::new(), text: String::new() };
            if self_closing {
                close(element, &mut stack, &mut root);
            } else {
                if stack.len() + 1 > limits.max_depth {
                    return r.fail(format!("Nested deeper than {} levels", limits.max_depth), tag_at);
                }
                stack.push(element);
            }
        }
    }

    if let Some(open) = stack.last() {
        return r.fail(format!("<{}> is never closed", open.name), text.len());
    }
    match root {
        Some(root) => Ok(root),
        None => r.fail("No root element", text.len()),
    }
}
