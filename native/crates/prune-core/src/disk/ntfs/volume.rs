//! A whole volume: boot sector, file table, tree (3.x `lib/ntfs/scanVolume.js`).
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::super::Tree;
use super::boot::{Geometry, parse_boot_sector};
use super::record::{ATTR_DATA, Allocation, Record, apply_fixups, attributes, parse_record};
use super::runlist::{Run, decode_runlist};
use super::tree::{Options, Report, Slot, build_tree};
use super::{ReadAt, u16_at, u64_at};

const CHUNK_BYTES: usize = 4 * 1024 * 1024;
/// `$Bitmap`: one bit for each cluster in use.
const BITMAP_RECORD: u64 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Stats {
    pub records_read: u64,
    /// Files whose size was in an extension record: 290 GB of them on one real drive.
    pub completed_from_extensions: u64,
    pub total_bytes: u64,
    pub allocated_bytes: u64,
    pub stream_allocated: u64,
    pub index_allocated: u64,
    pub sparse_files: u64,
    pub hard_linked_files: u64,
    pub hard_link_extra_names: u64,
    pub left_out: Report,
    pub volume_bytes: u64,
    /// Space in use by the volume's own account; `None` rather than a guess.
    pub bitmap_used: Option<u64>,
    /// False when part of the table could not be found: totals are a lower bound.
    pub complete: bool,
}

pub fn scan_volume(volume: &mut dyn ReadAt, options: &Options) -> Result<(Tree, Stats), String> {
    let mut boot = [0u8; 512];
    volume.read_at(&mut boot, 0)?;
    let geometry = parse_boot_sector(&boot)?;
    let (runs, complete) = mft_runs(volume, &geometry)?;

    let mut stats = Stats { complete, volume_bytes: geometry.volume_bytes, ..Stats::default() };
    let mut slots: Vec<Option<Slot>> = Vec::new();
    let mut extensions: HashMap<u64, (u64, Allocation)> = HashMap::new();
    let mut table = Stream { runs: &runs, cluster: geometry.bytes_per_cluster, run: 0, done: 0 };
    let mut chunk = vec![0u8; CHUNK_BYTES];
    loop {
        let filled = table.fill(volume, &mut chunk)?;
        for raw in chunk[..filled].chunks_exact_mut(geometry.bytes_per_record) {
            let parsed = parse_record(raw, geometry.bytes_per_sector as usize, geometry.bytes_per_cluster);
            slots.push(match parsed {
                None => None,
                Some(Record::Extension { base, size, allocation }) => {
                    let seen = extensions.entry(base).or_default();
                    seen.0 = seen.0.max(size);
                    add(&mut seen.1, &allocation);
                    None
                }
                Some(Record::Entry(e)) => {
                    stats.records_read += 1;
                    stats.stream_allocated += e.allocation.streams;
                    stats.index_allocated += e.allocation.index;
                    stats.sparse_files += u64::from(e.allocation.sparse);
                    if let Some(n) = e.links {
                        stats.hard_linked_files += 1;
                        stats.hard_link_extra_names += u64::from(n) - 1;
                    }
                    Some(Slot {
                        name: e.name,
                        parent: e.parent,
                        size: e.size,
                        allocated: e.allocation.total(),
                        modified: e.modified,
                        links: e.links,
                        is_dir: e.is_dir,
                    })
                }
            });
        }
        if filled < CHUNK_BYTES {
            break;
        }
    }
    drop(chunk);

    for (base, (size, allocation)) in extensions {
        let Some(slot) = usize::try_from(base).ok().and_then(|b| slots.get_mut(b)?.as_mut()) else { continue };
        slot.allocated = slot.allocated.saturating_add(allocation.total());
        stats.stream_allocated += allocation.streams;
        stats.index_allocated += allocation.index;
        if !slot.is_dir && slot.size == 0 && size > 0 {
            slot.size = size;
            stats.completed_from_extensions += 1;
        }
    }

    let (tree, left_out) = build_tree(&slots, options);
    stats.left_out = left_out;
    stats.total_bytes = tree.root.size;
    stats.allocated_bytes = tree.root.allocated.unwrap_or(0);
    stats.bitmap_used = bitmap_used(volume, &geometry, &runs);
    Ok((tree, stats))
}

fn add(to: &mut Allocation, more: &Allocation) {
    to.data = to.data.saturating_add(more.data);
    to.streams = to.streams.saturating_add(more.streams);
    to.index = to.index.saturating_add(more.index);
    to.sparse |= more.sparse;
}

/// A fragmented file read as one run of bytes; holes read as zeros.
struct Stream<'a> {
    runs: &'a [Run],
    cluster: u64,
    run: usize,
    /// Bytes of the current run already read.
    done: u64,
}

impl Stream<'_> {
    /// Fills as much of `buffer` as there is left; less only at the end.
    fn fill(&mut self, volume: &mut dyn ReadAt, buffer: &mut [u8]) -> Result<usize, String> {
        let mut filled = 0;
        while filled < buffer.len()
            && let Some(run) = self.runs.get(self.run)
        {
            let left = run.clusters * self.cluster - self.done;
            let n = left.min((buffer.len() - filled) as u64) as usize;
            let part = &mut buffer[filled..filled + n];
            match run.start {
                Some(start) => volume.read_at(part, start * self.cluster + self.done)?,
                None => part.fill(0),
            }
            filled += n;
            self.done += n as u64;
            if self.done == run.clusters * self.cluster {
                self.run += 1;
                self.done = 0;
            }
        }
        Ok(filled)
    }
}

/// The runs and length of a record's own unnamed, non-resident data. Runs that
/// point past the volume are refused: they are damage, not data.
fn data_runs(record: &[u8], geometry: &Geometry) -> Option<(Vec<Run>, u64)> {
    let (_, a) =
        attributes(record).find(|(kind, a)| *kind == ATTR_DATA && a.get(8) == Some(&1) && a.get(9) == Some(&0))?;
    let runs = decode_runlist(a.get(usize::from(u16_at(a, 0x20)?)..)?);
    let clusters = geometry.volume_bytes / geometry.bytes_per_cluster;
    let mut sum = 0u64;
    for run in &runs {
        sum = sum.checked_add(run.clusters)?;
        if sum > clusters || run.start.is_some_and(|s| s.saturating_add(run.clusters) > clusters) {
            return None;
        }
    }
    Some((runs, u64_at(a, 0x30)?))
}

/// Where the file table itself is, from its own first record, and whether that
/// covers all of it. A badly fragmented one lists the rest elsewhere.
fn mft_runs(volume: &mut dyn ReadAt, geometry: &Geometry) -> Result<(Vec<Run>, bool), String> {
    let mut record = vec![0u8; geometry.bytes_per_record];
    volume.read_at(&mut record, geometry.mft_offset)?;
    if &record[..4] != b"FILE" || !apply_fixups(&mut record, geometry.bytes_per_sector as usize) {
        return Err("The MFT does not start with a FILE record — this volume may not be NTFS.".into());
    }
    let (runs, real_size) = data_runs(&record, geometry).ok_or("Could not find the MFT's own $DATA attribute.")?;
    if runs.is_empty() {
        return Err("The MFT reports no data runs — nothing to read.".into());
    }
    let covered = runs.iter().map(|r| r.clusters).sum::<u64>() * geometry.bytes_per_cluster;
    Ok((runs, covered >= real_size))
}

/// Clusters in use according to `$Bitmap`; `None` on any doubt.
fn bitmap_used(volume: &mut dyn ReadAt, geometry: &Geometry, mft: &[Run]) -> Option<u64> {
    let mut at = BITMAP_RECORD * geometry.bytes_per_record as u64;
    let mut offset = None;
    for run in mft {
        let bytes = run.clusters * geometry.bytes_per_cluster;
        if at < bytes {
            offset = Some(run.start? * geometry.bytes_per_cluster + at);
            break;
        }
        at -= bytes;
    }
    let mut record = vec![0u8; geometry.bytes_per_record];
    volume.read_at(&mut record, offset?).ok()?;
    if &record[..4] != b"FILE" || !apply_fixups(&mut record, geometry.bytes_per_sector as usize) {
        return None;
    }
    let (runs, real_size) = data_runs(&record, geometry)?;
    let clusters = geometry.volume_bytes / geometry.bytes_per_cluster;
    let bytes = clusters.div_ceil(8);
    // One with holes, or too short, is not one to trust.
    if real_size < bytes || runs.iter().any(|r| r.start.is_none()) {
        return None;
    }
    let mut stream = Stream { runs: &runs, cluster: geometry.bytes_per_cluster, run: 0, done: 0 };
    let mut buffer = vec![0u8; CHUNK_BYTES];
    let (mut used, mut bits) = (0u64, clusters);
    while bits > 0 {
        let filled = stream.fill(volume, &mut buffer).ok()?;
        if filled == 0 {
            return None;
        }
        for byte in &buffer[..filled] {
            let take = bits.min(8) as u32;
            used += u64::from((u32::from(*byte) & ((1 << take) - 1)).count_ones());
            bits -= u64::from(take);
        }
    }
    Some(used * geometry.bytes_per_cluster)
}
