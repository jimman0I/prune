//! One record of the file table: a file or folder, or more room for one.
use super::runlist::decode_runlist;
use super::{u16_at, u32_at, u64_at};

const ATTR_STANDARD_INFORMATION: u32 = 0x10;
const ATTR_FILE_NAME: u32 = 0x30;
pub const ATTR_DATA: u32 = 0x80;
const ATTR_INDEX_ALLOCATION: u32 = 0xa0;
pub const END_OF_ATTRIBUTES: u32 = 0xffff_ffff;

const NAMESPACE_DOS: u8 = 2;
const COMPRESSED_OR_SPARSE: u16 = 0x0001 | 0x8000;

/// Clusters a record's streams occupy, in bytes. A sparse file's holes are in the
/// header's own figure and on no disk, so only the runs are counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Allocation {
    pub data: u64,
    /// Alternate data streams.
    pub streams: u64,
    /// A folder's index buffers.
    pub index: u64,
    /// Sparse or compressed.
    pub sparse: bool,
}

impl Allocation {
    pub fn total(&self) -> u64 {
        self.data.saturating_add(self.streams).saturating_add(self.index)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: Box<str>,
    pub parent: u64,
    /// The length of the data; 0 for a folder.
    pub size: u64,
    pub allocation: Allocation,
    pub modified: Option<i64>,
    /// Names the file has, when more than one.
    pub links: Option<u16>,
    pub is_dir: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Record {
    Entry(Entry),
    /// Attributes that outgrew the record they belong to.
    Extension {
        base: u64,
        size: u64,
        allocation: Allocation,
    },
}

/// Puts back the last two bytes of every sector, which NTFS swaps for a check
/// value. A sector that does not carry it was torn by an interrupted write, and
/// nothing in the record can be trusted.
pub fn apply_fixups(record: &mut [u8], bytes_per_sector: usize) -> bool {
    let (Some(offset), Some(count)) = (u16_at(record, 4), u16_at(record, 6)) else { return false };
    let (offset, count) = (usize::from(offset), usize::from(count));
    if count < 1 || (count - 1) * bytes_per_sector > record.len() || offset + count * 2 > record.len() {
        return false;
    }
    let expected = [record[offset], record[offset + 1]];
    for i in 0..count - 1 {
        let tail = (i + 1) * bytes_per_sector - 2;
        if record[tail..tail + 2] != expected {
            return false;
        }
        record[tail] = record[offset + 2 + i * 2];
        record[tail + 1] = record[offset + 3 + i * 2];
    }
    true
}

/// Each attribute of a record whose fixups are applied: its type and its bytes.
pub fn attributes(record: &[u8]) -> impl Iterator<Item = (u32, &[u8])> {
    let mut at = u16_at(record, 0x14).map_or(usize::MAX, usize::from);
    std::iter::from_fn(move || {
        let kind = u32_at(record, at)?;
        let length = u32_at(record, at.checked_add(4)?)? as usize;
        if kind == END_OF_ATTRIBUTES || length < 8 {
            return None;
        }
        let attribute = record.get(at..at.checked_add(length)?)?;
        at += length;
        Some((kind, attribute))
    })
}

/// `None` for an unused slot, a torn record, and one with no name of its own.
pub fn parse_record(record: &mut [u8], bytes_per_sector: usize, bytes_per_cluster: u64) -> Option<Record> {
    if record.len() < 0x30 || &record[..4] != b"FILE" || !apply_fixups(record, bytes_per_sector) {
        return None;
    }
    let record = &*record;
    let flags = u16_at(record, 0x16)?;
    if flags & 0x0001 == 0 {
        return None;
    }
    let is_dir = flags & 0x0002 != 0;
    let base = u64_at(record, 0x20)?;

    let mut name: Option<(u8, u64, &[u8])> = None;
    let (mut size, mut modified, mut allocation) = (0, None, Allocation::default());
    for (kind, a) in attributes(record) {
        match kind {
            ATTR_STANDARD_INFORMATION if base == 0 => modified = modified_time(a),
            ATTR_FILE_NAME if base == 0 => {
                // The long name over its 8.3 alias; otherwise the first there is.
                if let Some(found) = file_name(a)
                    && name.is_none_or(|(space, ..)| space == NAMESPACE_DOS && found.0 != NAMESPACE_DOS)
                {
                    name = Some(found);
                }
            }
            ATTR_DATA => {
                let named = a.get(9).is_some_and(|n| *n != 0);
                if !named
                    && !is_dir
                    && let Some(s) = data_size(a)
                {
                    size = s;
                }
                let (bytes, sparse) = stream_allocation(a, bytes_per_cluster);
                let bucket = if named { &mut allocation.streams } else { &mut allocation.data };
                *bucket = bucket.saturating_add(bytes);
                allocation.sparse |= sparse;
            }
            ATTR_INDEX_ALLOCATION => {
                let (bytes, sparse) = stream_allocation(a, bytes_per_cluster);
                allocation.index = allocation.index.saturating_add(bytes);
                allocation.sparse |= sparse;
            }
            _ => {}
        }
    }
    if base != 0 {
        return Some(Record::Extension { base: base & 0x0000_ffff_ffff_ffff, size, allocation });
    }
    let (_, parent, utf16) = name?;
    let units: Vec<u16> = utf16.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    Some(Record::Entry(Entry {
        name: String::from_utf16_lossy(&units).into_boxed_str(),
        parent,
        size,
        allocation,
        modified,
        links: u16_at(record, 0x12).filter(|n| *n > 1),
        is_dir,
    }))
}

/// The last-write time, if it is one: a corrupt record must not show a file from
/// the year 30000.
fn modified_time(a: &[u8]) -> Option<i64> {
    let value = usize::from(u16_at(a, 0x14)?);
    if *a.get(8)? != 0 || u32_at(a, 0x10)? < 16 {
        return None;
    }
    let ticks = u64_at(a, value + 8)?;
    // 1601 to 1970, and 1980 to 2100 as the plausible range.
    let ms = (ticks.saturating_add(5_000) / 10_000).cast_signed() - 11_644_473_600_000;
    (315_532_800_000..=4_102_444_800_000).contains(&ms).then_some(ms)
}

/// Namespace, parent folder and UTF-16 name.
fn file_name(a: &[u8]) -> Option<(u8, u64, &[u8])> {
    if *a.get(8)? != 0 {
        return None;
    }
    let value = a.get(usize::from(u16_at(a, 0x14)?)..)?;
    let length = usize::from(*value.get(0x40)?);
    if length == 0 {
        return None;
    }
    Some((*value.get(0x41)?, u64_at(value, 0)? & 0x0000_ffff_ffff_ffff, value.get(0x42..0x42 + length * 2)?))
}

/// The length of the unnamed stream. Only the fragment that starts at the
/// beginning states it; the others say zero.
fn data_size(a: &[u8]) -> Option<u64> {
    if *a.get(8)? == 0 {
        return u32_at(a, 0x10).map(u64::from);
    }
    if u64_at(a, 0x10)? != 0 { None } else { u64_at(a, 0x30) }
}

fn stream_allocation(a: &[u8], bytes_per_cluster: u64) -> (u64, bool) {
    let non_resident = a.get(8).is_some_and(|n| *n != 0);
    let (Some(offset), true) = (u16_at(a, 0x20), non_resident) else { return (0, false) };
    let offset = usize::from(offset);
    if offset < 0x40 || offset >= a.len() {
        return (0, false);
    }
    let clusters = decode_runlist(&a[offset..])
        .iter()
        .filter(|r| r.start.is_some())
        .fold(0u64, |sum, r| sum.saturating_add(r.clusters));
    let flags = u16_at(a, 0x0c).unwrap_or(0);
    (clusters.saturating_mul(bytes_per_cluster), flags & COMPRESSED_OR_SPARSE != 0)
}
