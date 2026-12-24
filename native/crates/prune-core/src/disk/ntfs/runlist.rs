//! Where a file's clusters are: runs of a length and a signed step from the one
//! before.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Run {
    /// `None` for a hole in a sparse file: it takes no space.
    pub start: Option<u64>,
    pub clusters: u64,
}

/// Stops at the end mark, and at the first run that is cut off or makes no sense.
pub fn decode_runlist(b: &[u8]) -> Vec<Run> {
    let mut runs = Vec::new();
    let (mut at, mut lcn) = (0usize, 0i64);
    while let Some(&header) = b.get(at) {
        at += 1;
        let (length, offset) = (usize::from(header & 0x0f), usize::from(header >> 4));
        if header == 0 || length == 0 || length > 8 || offset > 8 || at + length + offset > b.len() {
            break;
        }
        let clusters = unsigned(&b[at..at + length]);
        at += length;
        if offset == 0 {
            runs.push(Run { start: None, clusters });
            continue;
        }
        let field = &b[at..at + offset];
        let shift = 64 - 8 * offset as u32;
        let delta = (unsigned(field) << shift).cast_signed() >> shift;
        at += offset;
        lcn = lcn.wrapping_add(delta);
        let Ok(start) = u64::try_from(lcn) else { break };
        runs.push(Run { start: Some(start), clusters });
    }
    runs
}

fn unsigned(b: &[u8]) -> u64 {
    b.iter().rev().fold(0, |v, byte| (v << 8) | u64::from(*byte))
}
