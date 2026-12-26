//! Turning the question into the model's tokens: byte-level BPE as Qwen does
//! it, read from what the model file carries. Only encoding: the answer is one
//! letter, so nothing is ever turned back into words.
use std::collections::HashMap;

pub struct Bpe {
    ids: HashMap<String, u32>,
    /// The pair, and how early it is merged.
    ranks: HashMap<(String, String), usize>,
    bytes: [char; 256],
}

/// The marks that stand whole, never split.
const SPECIAL: [&str; 2] = ["<|im_start|>", "<|im_end|>"];

/// GPT-2's table: every byte as a character that can be seen.
fn byte_chars() -> [char; 256] {
    let seen = |b: u8| matches!(b, b'!'..=b'~' | 0xA1..=0xAC | 0xAE..=0xFF);
    let mut next = 256;
    std::array::from_fn(|i| {
        let b = i as u8;
        if seen(b) {
            char::from(b)
        } else {
            next += 1;
            char::from_u32(next - 1).unwrap_or('?')
        }
    })
}

fn newline(c: char) -> bool {
    c == '\r' || c == '\n'
}

fn word(c: char) -> bool {
    c.is_alphabetic() || c.is_numeric()
}

/// Where the piece that starts `chars` ends, as Qwen's pattern splits text.
fn piece(chars: &[char]) -> usize {
    let c = chars[0];
    let at = |i: usize| chars.get(i).copied();
    let run = |from: usize, of: &dyn Fn(char) -> bool| from + chars[from..].iter().take_while(|c| of(**c)).count();
    if c == '\'' {
        for end in ["s", "t", "re", "ve", "m", "ll", "d"] {
            let n = 1 + end.len();
            if chars.len() >= n && chars[1..n].iter().map(char::to_ascii_lowercase).eq(end.chars()) {
                return n;
            }
        }
    }
    let letter = |c: char| c.is_alphabetic();
    if letter(c) {
        return run(0, &letter);
    }
    if !newline(c) && !c.is_numeric() && at(1).is_some_and(letter) {
        return run(1, &letter);
    }
    if c.is_numeric() {
        return 1;
    }
    let mark = |c: char| !c.is_whitespace() && !word(c);
    let start = usize::from(c == ' ' && at(1).is_some_and(mark));
    if mark(chars[start]) {
        return run(run(start, &mark), &newline);
    }
    let blank = run(0, &|c| c.is_whitespace());
    if let Some(last) = chars[..blank].iter().rposition(|c| newline(*c)) {
        return last + 1;
    }
    // The last space goes with what follows it.
    if blank < chars.len() && blank > 1 { blank - 1 } else { blank }
}

impl Bpe {
    /// `tokens` in id order, and the merges as "left right", earliest first.
    pub fn new<'a>(tokens: impl Iterator<Item = &'a str>, merges: impl Iterator<Item = &'a str>) -> Bpe {
        let ids = tokens.enumerate().map(|(i, t)| (t.to_owned(), i as u32)).collect();
        let ranks = merges
            .filter_map(|m| m.split_once(' '))
            .enumerate()
            .map(|(rank, (a, b))| ((a.to_owned(), b.to_owned()), rank))
            .collect();
        Bpe { ids, ranks, bytes: byte_chars() }
    }

    pub fn id(&self, token: &str) -> Option<u32> {
        self.ids.get(token).copied()
    }

    fn word(&self, text: &str, out: &mut Vec<u32>) {
        let mut parts: Vec<String> = text.bytes().map(|b| self.bytes[usize::from(b)].to_string()).collect();
        loop {
            let best = parts
                .windows(2)
                .enumerate()
                .filter_map(|(i, w)| Some((*self.ranks.get(&(w[0].clone(), w[1].clone()))?, i)))
                .min();
            let Some((_, at)) = best else { break };
            let right = parts.remove(at + 1);
            parts[at].push_str(&right);
        }
        out.extend(parts.iter().filter_map(|p| self.id(p)));
    }

    fn plain(&self, text: &str, out: &mut Vec<u32>) {
        let chars: Vec<char> = text.chars().collect();
        let mut at = 0;
        while at < chars.len() {
            let end = at + piece(&chars[at..]).max(1);
            self.word(&chars[at..end].iter().collect::<String>(), out);
            at = end;
        }
    }

    pub fn encode(&self, text: &str) -> Vec<u32> {
        let mut out = Vec::new();
        let mut rest = text;
        while let Some((at, mark)) = SPECIAL.iter().filter_map(|m| Some((rest.find(m)?, *m))).min() {
            self.plain(&rest[..at], &mut out);
            out.extend(self.id(mark));
            rest = &rest[at + mark.len()..];
        }
        self.plain(rest, &mut out);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{Bpe, piece};

    fn pieces(text: &str) -> Vec<String> {
        let chars: Vec<char> = text.chars().collect();
        let mut at = 0;
        let mut out = Vec::new();
        while at < chars.len() {
            let end = at + piece(&chars[at..]);
            out.push(chars[at..end].iter().collect());
            at = end;
        }
        out
    }

    #[test]
    fn text_splits_as_the_model_was_taught() {
        assert_eq!(pieces("File name: a_b2.pdf"), ["File", " name", ":", " a", "_b", "2", ".pdf"]);
        assert_eq!(pieces("it's  x\n\nA) y"), ["it", "'s", " ", " x", "\n\n", "A", ")", " y"]);
    }

    #[test]
    fn merges_apply_earliest_first_and_marks_stay_whole() {
        let tokens = ["a", "b", "c", "ab", "bc", "Ġ", "<|im_end|>", "abc"];
        let bpe = Bpe::new(tokens.into_iter(), ["b c", "a bc"].into_iter());
        assert_eq!(bpe.encode("abc<|im_end|> "), [7, 6, 5]);
    }
}
