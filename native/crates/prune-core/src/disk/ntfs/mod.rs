//! Reading a drive's own file table (3.x `lib/ntfs/`).
//!
//! NTFS keeps one record per file in the Master File Table. Read end to end, that
//! table names every file on a drive, its size and its folder, in seconds where a
//! folder walk takes minutes. It needs a raw volume handle, which Windows gives
//! only to an administrator; everything below the reading takes a [`ReadAt`], so
//! it is tested on a made-up volume.
pub mod boot;
pub mod record;
pub mod runlist;
pub mod tree;
pub mod volume;

/// Fills `buffer` from an absolute byte offset on the volume.
pub trait ReadAt {
    fn read_at(&mut self, buffer: &mut [u8], offset: u64) -> Result<(), String>;
}

impl<F: FnMut(&mut [u8], u64) -> Result<(), String>> ReadAt for F {
    fn read_at(&mut self, buffer: &mut [u8], offset: u64) -> Result<(), String> {
        self(buffer, offset)
    }
}

pub(crate) fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

pub(crate) fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

pub(crate) fn u64_at(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?))
}
