//! The volume's first sector: where its file table is and how big things are.
use super::{u16_at, u64_at};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Geometry {
    pub bytes_per_sector: u64,
    pub bytes_per_cluster: u64,
    pub volume_bytes: u64,
    pub mft_offset: u64,
    pub bytes_per_record: usize,
}

/// Refuses anything that does not add up: every later read trusts these numbers.
pub fn parse_boot_sector(b: &[u8]) -> Result<Geometry, String> {
    if b.len() < 512 {
        return Err("Boot sector must be at least 512 bytes.".into());
    }
    if &b[3..11] != b"NTFS    " {
        let oem: String = b[3..11].iter().map(|c| char::from(*c)).filter(|c| !c.is_control()).collect();
        return Err(format!("Not an NTFS volume (OEM id \"{}\"). Only NTFS has an MFT to read.", oem.trim()));
    }
    let bytes_per_sector = u64::from(u16_at(b, 11).unwrap_or(0));
    if ![512, 1024, 2048, 4096].contains(&bytes_per_sector) {
        return Err(format!("Implausible sector size {bytes_per_sector} — this doesn't look like a boot sector."));
    }
    // Above 128 the byte is a negative power of two: clusters past 64 KB.
    let sectors_per_cluster = match b[13] {
        0 => return Err("Boot sector reports 0 sectors per cluster.".into()),
        n @ 1..=128 => u64::from(n),
        n => 1u64.checked_shl(256 - u32::from(n)).unwrap_or(0),
    };
    let bytes_per_cluster = bytes_per_sector * sectors_per_cluster;
    let raw = b[64].cast_signed();
    let bytes_per_record = if raw >= 0 {
        u64::from(raw.unsigned_abs()) * bytes_per_cluster
    } else {
        1u64.checked_shl(u32::from(raw.unsigned_abs())).unwrap_or(0)
    };
    // Powers of two, so a read of a few megabytes always holds whole records.
    if !(512..=65_536).contains(&bytes_per_record)
        || !bytes_per_record.is_power_of_two()
        || !(512..=2 << 20).contains(&bytes_per_cluster)
        || !bytes_per_cluster.is_power_of_two()
    {
        return Err("The boot sector's record or cluster size makes no sense.".into());
    }
    let too_big = || "The boot sector points past any real drive.".to_owned();
    Ok(Geometry {
        bytes_per_sector,
        bytes_per_cluster,
        volume_bytes: u64_at(b, 40).unwrap_or(0).checked_mul(bytes_per_sector).ok_or_else(too_big)?,
        mft_offset: u64_at(b, 48).unwrap_or(0).checked_mul(bytes_per_cluster).ok_or_else(too_big)?,
        bytes_per_record: bytes_per_record as usize,
    })
}
