//! The fast scan, on volumes made up byte by byte (3.x `lib/ntfs/*.test.js`,
//! `fakeVolume.js`): none of it needs a drive or an administrator.
use prune_core::disk::exclude::Exclusions;
use prune_core::disk::fast::{Answer, read_answers, tree_file, write_tree};
use prune_core::disk::ntfs::boot::parse_boot_sector;
use prune_core::disk::ntfs::record::{Entry, Record, apply_fixups, parse_record};
use prune_core::disk::ntfs::runlist::{Run, decode_runlist};
use prune_core::disk::ntfs::tree::{ORPHAN_BUCKET, Options, ROOT_RECORD, Report, Slot, build_tree};
use prune_core::disk::ntfs::volume::{Stats, scan_volume};
use prune_core::disk::{Kind, Mark, Node, Tree};

const SECTOR: usize = 512;
const RECORD: usize = 1024;
const C: u64 = 4096;
const MFT_CLUSTER: u64 = 4;
const WHEN: i64 = 1_773_043_626_000;

// ------------------------------------------------------------ making records

fn put(b: &mut [u8], at: usize, bytes: &[u8]) {
    b[at..at + bytes.len()].copy_from_slice(bytes);
}

fn padded(mut b: Vec<u8>) -> Vec<u8> {
    b.resize(b.len().next_multiple_of(8), 0);
    let length = b.len() as u32;
    put(&mut b, 4, &length.to_le_bytes());
    b
}

fn resident(kind: u32, value: &[u8]) -> Vec<u8> {
    let mut b = vec![0; 0x18];
    put(&mut b, 0, &kind.to_le_bytes());
    put(&mut b, 0x10, &(value.len() as u32).to_le_bytes());
    put(&mut b, 0x14, &0x18u16.to_le_bytes());
    b.extend(value);
    padded(b)
}

fn name_in(name: &str, parent: u64, namespace: u8) -> Vec<u8> {
    let units: Vec<u16> = name.encode_utf16().collect();
    let mut v = vec![0; 0x42];
    put(&mut v, 0, &(parent | (1 << 48)).to_le_bytes());
    v[0x40] = units.len() as u8;
    v[0x41] = namespace;
    v.extend(units.iter().flat_map(|u| u.to_le_bytes()));
    resident(0x30, &v)
}

fn dates(modified: i64) -> Vec<u8> {
    let ticks = |ms: i64| ((ms + 11_644_473_600_000) * 10_000).to_le_bytes();
    let mut v = vec![0; 0x30];
    put(&mut v, 0, &ticks(1000));
    put(&mut v, 8, &ticks(modified));
    put(&mut v, 0x10, &ticks(3000));
    put(&mut v, 0x18, &ticks(4000));
    resident(0x10, &v)
}

/// Runs as (clusters, step from the last one; `None` for a hole).
type Runs<'a> = &'a [(u64, Option<i64>)];

#[derive(Clone, Copy)]
struct Stream<'a> {
    kind: u32,
    runs: Runs<'a>,
    size: u64,
    vcn: u64,
    name: &'a str,
    flags: u16,
    allocated_field: u64,
}

const DATA: Stream = Stream { kind: 0x80, runs: &[], size: 0, vcn: 0, name: "", flags: 0, allocated_field: 0 };

fn stream(s: Stream) -> Vec<u8> {
    let name: Vec<u8> = s.name.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let runs_at = (0x48 + name.len()).next_multiple_of(8);
    let mut b = vec![0; runs_at];
    put(&mut b, 0, &s.kind.to_le_bytes());
    b[8] = 1;
    b[9] = s.name.len() as u8;
    put(&mut b, 0x0c, &s.flags.to_le_bytes());
    put(&mut b, 0x10, &s.vcn.to_le_bytes());
    put(&mut b, 0x20, &(runs_at as u16).to_le_bytes());
    put(&mut b, 0x28, &s.allocated_field.to_le_bytes());
    put(&mut b, 0x30, &(if s.vcn == 0 { s.size } else { 0 }).to_le_bytes());
    put(&mut b, 0x48, &name);
    for (clusters, step) in s.runs {
        // Always eight-byte lengths and offsets: long, and valid.
        b.push(if step.is_some() { 0x88 } else { 0x08 });
        b.extend(clusters.to_le_bytes());
        b.extend(step.iter().flat_map(|s| s.to_le_bytes()));
    }
    b.push(0);
    padded(b)
}

/// A record as it is on the disk: every sector's last two bytes swapped for the
/// check value.
fn record(flags: u16, base: u64, names: u16, attributes: &[Vec<u8>]) -> Vec<u8> {
    let mut b = vec![0u8; RECORD];
    put(&mut b, 0, b"FILE");
    put(&mut b, 4, &0x30u16.to_le_bytes());
    put(&mut b, 6, &3u16.to_le_bytes());
    put(&mut b, 0x12, &names.to_le_bytes());
    put(&mut b, 0x14, &0x38u16.to_le_bytes());
    put(&mut b, 0x16, &flags.to_le_bytes());
    put(&mut b, 0x20, &base.to_le_bytes());
    let mut at = 0x38;
    for a in attributes {
        put(&mut b, at, a);
        at += a.len();
    }
    put(&mut b, at, &u32::MAX.to_le_bytes());
    for i in 0..2 {
        let tail = (i + 1) * SECTOR - 2;
        b[0x32 + i * 2] = b[tail];
        b[0x33 + i * 2] = b[tail + 1];
        put(&mut b, tail, &5u16.to_le_bytes());
    }
    put(&mut b, 0x30, &5u16.to_le_bytes());
    b
}

fn parse(flags: u16, attributes: &[Vec<u8>]) -> Entry {
    let mut all = vec![name_in("f.bin", 5, 1)];
    all.extend(attributes.iter().cloned());
    match parse_record(&mut record(flags, 0, 1, &all), SECTOR, C) {
        Some(Record::Entry(e)) => e,
        other => panic!("{other:?}"),
    }
}

// -------------------------------------------------------------- boot sector

fn boot(sectors_per_cluster: u8, total_sectors: u64, mft: u64, record: i8) -> Vec<u8> {
    let mut b = vec![0u8; 512];
    put(&mut b, 3, b"NTFS    ");
    put(&mut b, 11, &512u16.to_le_bytes());
    b[13] = sectors_per_cluster;
    put(&mut b, 40, &total_sectors.to_le_bytes());
    put(&mut b, 48, &mft.to_le_bytes());
    b[64] = record.cast_unsigned();
    b
}

#[test]
fn the_boot_sector_gives_the_geometry_a_scan_needs() {
    let g = parse_boot_sector(&boot(8, 1000, 786_432, -10)).unwrap();
    assert_eq!((g.bytes_per_sector, g.bytes_per_cluster, g.bytes_per_record), (512, 4096, 1024));
    assert_eq!((g.volume_bytes, g.mft_offset), (512_000, 786_432 * 4096));
}

/// A negative record size is a power of two and not a count of clusters.
#[test]
fn the_record_size_is_signed() {
    let size = |clusters, raw| parse_boot_sector(&boot(clusters, 1, 1, raw)).unwrap().bytes_per_record;
    assert_eq!((size(8, -10), size(8, -12), size(1, 2)), (1024, 4096, 1024));
}

#[test]
fn anything_that_is_not_a_plausible_ntfs_boot_sector_is_refused() {
    let mut fat = boot(8, 1, 1, -10);
    put(&mut fat, 3, b"FAT32   ");
    let error = parse_boot_sector(&fat).unwrap_err();
    assert_eq!(error, "Not an NTFS volume (OEM id \"FAT32\"). Only NTFS has an MFT to read.");
    let mut odd = boot(8, 1, 1, -10);
    put(&mut odd, 11, &0u16.to_le_bytes());
    assert!(parse_boot_sector(&odd).unwrap_err().contains("sector size 0"));
    assert!(parse_boot_sector(&boot(0, 1, 1, -10)).unwrap_err().contains("0 sectors per cluster"));
    assert!(parse_boot_sector(&[0; 100]).unwrap_err().contains("at least 512 bytes"));
    // Sizes that would make every later figure nonsense, or overflow it.
    assert!(parse_boot_sector(&boot(3, 1, 1, -10)).is_err());
    assert!(parse_boot_sector(&boot(8, 1, 1, 0)).is_err());
    assert!(parse_boot_sector(&boot(8, 1, 1, -60)).is_err());
    assert!(parse_boot_sector(&boot(8, u64::MAX, 1, -10)).is_err());
    assert!(parse_boot_sector(&boot(8, 1, u64::MAX, -10)).is_err());
}

// ------------------------------------------------------------------ runlist

fn run(start: u64, clusters: u64) -> Run {
    Run { start: Some(start), clusters }
}

#[test]
fn a_runlist_is_lengths_and_signed_steps() {
    assert_eq!(decode_runlist(&[0x21, 0x28, 0x34, 0x03, 0x00]), [run(0x334, 0x28)]);
    let three = [0x21, 0x28, 0x34, 0x03, 0x11, 0x10, 0x08, 0x11, 0x08, 0xc0, 0x00];
    assert_eq!(decode_runlist(&three), [run(0x334, 0x28), run(0x33c, 0x10), run(0x2fc, 0x08)]);
    assert_eq!(decode_runlist(&[0x12, 0x00, 0x01, 0x05, 0x00]), [run(5, 256)]);
    let far = [0x44, 0, 0, 0x10, 0, 0, 0, 0x10, 0, 0x44, 0, 0, 1, 0, 0, 0, 0xf0, 0xff, 0];
    assert_eq!(decode_runlist(&far), [run(0x10_0000, 0x10_0000), run(0, 0x1_0000)]);
}

#[test]
fn a_hole_has_no_place_and_leaves_the_last_one_alone() {
    let runs = decode_runlist(&[0x21, 0x10, 0x20, 0x00, 0x01, 0x08, 0x11, 0x10, 0x05, 0x00]);
    assert_eq!(runs, [run(0x20, 0x10), Run { start: None, clusters: 8 }, run(0x25, 0x10)]);
}

#[test]
fn a_runlist_stops_at_its_end_mark_and_at_a_cut() {
    assert_eq!(decode_runlist(&[0x11, 0x04, 0x02, 0x00, 0xff, 0xff, 0xff]), [run(2, 4)]);
    for nothing in [&[][..], &[0], &[0x41, 0x10, 0x20], &[0xff, 1, 2], &[0x10, 1]] {
        assert_eq!(decode_runlist(nothing), [], "{nothing:?}");
    }
    // A step to before the start of the drive.
    assert_eq!(decode_runlist(&[0x11, 0x04, 0x80, 0x00]), []);
}

// ------------------------------------------------------------------ records

#[test]
fn fixups_put_the_sector_ends_back_and_refuse_a_torn_record() {
    let clean = record(1, 0, 1, &[]);
    let mut b = clean.clone();
    b[0x32] = 0xaa;
    b[0x33] = 0xbb;
    assert!(apply_fixups(&mut b, SECTOR));
    assert_eq!((b[510], b[511]), (0xaa, 0xbb));
    let mut torn = clean.clone();
    torn[2 * SECTOR - 2] = 0x99;
    assert!(!apply_fixups(&mut torn, SECTOR));
    let mut long = clean;
    put(&mut long, 6, &99u16.to_le_bytes());
    assert!(!apply_fixups(&mut long, SECTOR));
}

#[test]
fn a_record_that_is_not_a_file_is_nothing() {
    let named = [name_in("gone.txt", 5, 1)];
    assert_eq!(parse_record(&mut [0; RECORD], SECTOR, C), None);
    assert_eq!(parse_record(&mut record(0, 0, 1, &named), SECTOR, C), None, "not in use");
    assert_eq!(parse_record(&mut record(1, 0, 1, &[resident(0x80, &[0; 8])]), SECTOR, C), None, "no name");
    let mut absurd = resident(0x30, &[0; 16]);
    put(&mut absurd, 4, &0xffff_fff0u32.to_le_bytes());
    assert_eq!(parse_record(&mut record(1, 0, 1, &[absurd]), SECTOR, C), None);
}

/// Any bytes at all must come back as an answer and never as a crash.
#[test]
fn damaged_records_never_panic() {
    let attributes = [
        dates(WHEN),
        name_in("a file.txt", 5, 1),
        stream(Stream { runs: &[(3, Some(9)), (2, None)], size: 9000, ..DATA }),
    ];
    let good = record(1, 0, 1, &attributes);
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    for _ in 0..200_000 {
        let mut b = good.clone();
        for _ in 0..3 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            // The header and the attributes, not the empty end.
            b[seed as usize % 0x160] = (seed >> 32) as u8;
        }
        let _ = parse_record(&mut b, SECTOR, C);
    }
}

#[test]
fn a_file_has_its_name_folder_and_size() {
    let mut b = record(1, 0, 1, &[name_in("notes.txt", 42, 1), resident(0x80, &[0; 37])]);
    let Some(Record::Entry(e)) = parse_record(&mut b, SECTOR, C) else { panic!() };
    assert_eq!((&*e.name, e.parent, e.size, e.is_dir), ("notes.txt", 42, 37, false));
    assert_eq!(parse(1, &[stream(Stream { size: 5_000_000_000, ..DATA })]).size, 5_000_000_000);
    let folder = parse(3, &[resident(0x80, &[0; 9])]);
    assert_eq!((folder.is_dir, folder.size), (true, 0));
}

#[test]
fn the_long_name_wins_over_the_short_alias() {
    let name = |attributes: &[Vec<u8>]| match parse_record(&mut record(1, 0, 1, attributes), SECTOR, C) {
        Some(Record::Entry(e)) => e.name.to_string(),
        other => panic!("{other:?}"),
    };
    assert_eq!(name(&[name_in("PROGRA~1", 5, 2), name_in("Program Files", 5, 1)]), "Program Files");
    assert_eq!(name(&[name_in("ODDNAME", 5, 2)]), "ODDNAME");
}

#[test]
fn an_extension_record_names_the_file_it_belongs_to() {
    let ext = |s: Stream| parse_record(&mut record(1, 123 | (5 << 48), 1, &[stream(s)]), SECTOR, C);
    let Some(Record::Extension { base, size, .. }) = ext(Stream { size: 8_000_000_000, ..DATA }) else { panic!() };
    assert_eq!((base, size), (123, 8_000_000_000));
    let later = ext(Stream { size: 8_000_000_000, vcn: 4, runs: &[(6, Some(100))], ..DATA });
    let Some(Record::Extension { size, allocation, .. }) = later else { panic!() };
    assert_eq!((size, allocation.total()), (0, 6 * C));
}

#[test]
fn what_a_file_occupies_is_the_clusters_its_runs_map() {
    let on_disk = |s: Stream| parse(1, &[stream(s)]).allocation;
    assert_eq!(on_disk(Stream { size: 10_000, runs: &[(3, Some(100))], ..DATA }).total(), 3 * C);
    let jumps: Runs = &[(2, Some(500)), (1, Some(-300)), (2, Some(40))];
    assert_eq!(on_disk(Stream { runs: jumps, ..DATA }).total(), 5 * C);
    // The holes of a sparse file are in the header's figure and nowhere else.
    let sparse = Stream {
        size: 1_000_000_000,
        flags: 0x8000,
        allocated_field: 1_000_000_000,
        runs: &[(2, Some(900)), (200_000, None), (1, Some(10))],
        ..DATA
    };
    assert_eq!((on_disk(sparse).total(), on_disk(sparse).sparse), (3 * C, true));
    let compressed = Stream { flags: 1, runs: &[(5, Some(70)), (11, None)], ..DATA };
    assert_eq!((on_disk(compressed).total(), on_disk(compressed).sparse), (5 * C, true));
    assert_eq!(parse(1, &[resident(0x80, &[0; 300])]).allocation.total(), 0);
    assert_eq!(parse(1, &[]).allocation.total(), 0);
}

#[test]
fn other_streams_and_folder_indexes_count_on_disk_but_not_in_the_size() {
    let e = parse(
        1,
        &[
            stream(Stream { size: 5000, runs: &[(2, Some(10))], ..DATA }),
            stream(Stream { name: "Zone", size: 90_000, runs: &[(22, Some(50))], ..DATA }),
        ],
    );
    assert_eq!((e.size, e.allocation.streams, e.allocation.total()), (5000, 22 * C, 24 * C));
    let folder = parse(3, &[stream(Stream { kind: 0xa0, name: "$I30", runs: &[(4, Some(30))], ..DATA })]);
    assert_eq!((folder.size, folder.allocation.index, folder.allocation.total()), (0, 4 * C, 4 * C));
}

#[test]
fn a_file_with_several_names_is_one_file() {
    let names = [name_in("real.dll", 40, 1), name_in("link.dll", 77, 1), name_in("LINK~1.DLL", 77, 2)];
    let Some(Record::Entry(e)) = parse_record(&mut record(1, 0, 3, &names), SECTOR, C) else { panic!() };
    assert_eq!((&*e.name, e.links), ("real.dll", Some(3)));
    assert_eq!(parse(1, &[]).links, None);
}

#[test]
fn the_date_is_the_last_write_and_only_a_plausible_one() {
    assert_eq!(parse(1, &[dates(WHEN)]).modified, Some(WHEN));
    assert_eq!(parse(3, &[dates(WHEN)]).modified, Some(WHEN));
    let mut far = vec![0; 0x30];
    put(&mut far, 8, &(u64::MAX / 2).to_le_bytes());
    for bad in [vec![0; 0x30], vec![0; 8], far] {
        assert_eq!(parse(1, &[resident(0x10, &bad)]).modified, None);
    }
    assert_eq!(parse(1, &[]).modified, None);
}

// --------------------------------------------------------------------- tree

fn slots(rows: &[(usize, &str, u64, u64, bool, u64)]) -> Vec<Option<Slot>> {
    let mut out = vec![None; rows.iter().map(|r| r.0 + 1).max().unwrap_or(0).max(ROOT_RECORD + 1)];
    out[ROOT_RECORD] = Some(Slot { name: ".".into(), parent: 5, is_dir: true, ..Slot::default() });
    for &(at, name, parent, size, is_dir, allocated) in rows {
        out[at] = Some(Slot { name: name.into(), parent, size, allocated, is_dir, ..Slot::default() });
    }
    out
}

fn built(slots: &[Option<Slot>], change: impl FnOnce(&mut Options)) -> (Tree, Report) {
    built_without(slots, &Exclusions::default(), change)
}

fn built_without(slots: &[Option<Slot>], without: &Exclusions, change: impl FnOnce(&mut Options)) -> (Tree, Report) {
    let mut options = Options::new("C:", without);
    change(&mut options);
    build_tree(slots, &options)
}

fn names(node: &Node) -> Vec<&str> {
    node.children.iter().flatten().map(|c| &*c.name).collect()
}

#[test]
fn files_go_under_their_folders_and_sizes_add_up() {
    let rows = [
        (10, "Games", 5, 0, true, 4096),
        (11, "save.dat", 10, 500, false, 4096),
        (12, "art", 10, 0, true, 0),
        (13, "texture.png", 12, 1500, false, 8192),
        (14, "huge.bin", 5, 9000, false, 0),
    ];
    let (tree, _) = built(&slots(&rows), |_| {});
    assert_eq!((&*tree.root.name, tree.root.size, tree.root.allocated), ("C:", 11_000, Some(16_384)));
    assert_eq!(names(&tree.root), ["huge.bin", "Games"], "largest first");
    let games = tree.root.child("Games").unwrap();
    assert_eq!((games.size, games.allocated, names(games)), (2000, Some(16_384), vec!["art", "save.dat"]));
    assert_eq!(games.child("save.dat").unwrap().kind, Kind::File);
    // A file with nothing on the disk says nothing, rather than zero.
    assert_eq!(tree.root.child("huge.bin").unwrap().allocated, None);
}

#[test]
fn an_empty_table_is_an_empty_drive() {
    for table in [Vec::new(), slots(&[])] {
        let (tree, _) = built(&table, |_| {});
        assert_eq!((tree.root.size, tree.root.children), (0, Some(Vec::new())));
    }
}

#[test]
fn an_entry_whose_folder_is_gone_still_counts() {
    let rows = [
        (10, "normal.bin", 5, 100, false, 4096),
        (11, "orphan.bin", 9999, 250, false, 4096),
        (12, "stray", 77, 0, true, 8192),
    ];
    let (tree, _) = built(&slots(&rows), |_| {});
    let bucket = tree.root.child(ORPHAN_BUCKET).unwrap();
    assert_eq!((tree.root.size, tree.root.allocated), (350, Some(16_384)));
    assert_eq!((bucket.size, bucket.allocated, names(bucket)), (250, Some(12_288), vec!["orphan.bin", "stray"]));
}

#[test]
fn folders_that_go_round_in_a_circle_end() {
    let rows = [
        (10, "a", 11, 0, true, 0),
        (11, "b", 10, 0, true, 0),
        (12, "in-a.bin", 10, 7, false, 0),
        (13, "rooted.bin", 5, 3, false, 0),
        (14, "own parent", 14, 0, true, 0),
    ];
    assert_eq!(built(&slots(&rows), |_| {}).0.root.size, 10);
}

/// Half a million folders, each in the one before: damage can look like this,
/// and it must not end in a full stack.
#[test]
fn no_depth_of_folders_is_too_much() {
    let count = 500_000;
    let mut table = slots(&[]);
    for i in 0..count {
        let parent = if i == 0 { 5 } else { (i + 9) as u64 };
        table.resize(i + 10, None);
        table.push(Some(Slot { name: "d".into(), parent, is_dir: true, ..Slot::default() }));
    }
    table.push(Some(Slot { name: "deep".into(), parent: (count + 9) as u64, size: 4, ..Slot::default() }));
    assert_eq!(built(&table, |_| {}).0.root.size, 4);
}

#[test]
fn the_depth_limit_shortens_the_lists_and_not_the_totals() {
    let mut rows: Vec<_> =
        (0..8).map(|i| (100 + i, "level", if i == 0 { 5 } else { 99 + i as u64 }, 0, true, 0)).collect();
    rows.push((200, "deep.bin", 107, 4096, false, 0));
    let (tree, _) = built(&slots(&rows), |o| o.max_depth = 3);
    let (mut node, mut depth) = (&tree.root, 0);
    while let Some(child) = node.children.as_ref().and_then(|c| c.first()) {
        node = child;
        depth += 1;
    }
    assert_eq!((tree.root.size, depth, node.kind, &node.children), (4096, 3, Kind::Folder, &None));
}

fn games_and_users() -> Vec<Option<Slot>> {
    slots(&[
        (10, "Games", 5, 0, true, 0),
        (11, "pak0.ucas", 10, 800, false, 0),
        (12, "sub", 10, 0, true, 0),
        (13, "pak1.ucas", 12, 100, false, 0),
        (14, "Users", 5, 0, true, 0),
        (15, "win.iso", 14, 300, false, 0),
        (16, "notes.txt", 14, 5, false, 0),
    ])
}

#[test]
fn an_excluded_folder_or_type_is_named_and_counts_nothing() {
    let without = Exclusions::new(&[r"C:\Games".into()], &[".iso".into()]);
    let (tree, report) = built_without(&games_and_users(), &without, |_| {});
    assert_eq!(tree.root.size, 5);
    let games = tree.root.child("Games").unwrap();
    assert_eq!((games.size, games.mark, &games.children), (0, Mark::Excluded, &Some(Vec::new())));
    let users = tree.root.child("Users").unwrap();
    assert_eq!(users.child("win.iso").unwrap().mark, Mark::Excluded);
    assert_eq!(users.child("notes.txt").unwrap().size, 5);
    // Nor does what was in it turn up as lost files.
    assert_eq!(tree.root.child(ORPHAN_BUCKET), None);
    assert_eq!((report.excluded_items, report.excluded_bytes), (5, 1200));
    assert_eq!(built(&games_and_users(), |_| {}).0.root.size, 1205);
}

fn big_folder(files: usize) -> Vec<Option<Slot>> {
    let mut table =
        slots(&[(10, "Big", 5, 0, true, 0), (11, "Small", 5, 0, true, 0), (12, "a.txt", 11, 7, false, 4096)]);
    table.resize(100, None);
    for i in 1..=files {
        let name = format!("f{i}{}", if i % 2 == 0 { ".dll" } else { ".LOG" });
        table.push(Some(Slot { name: name.into(), parent: 10, size: i as u64, allocated: 4096, ..Slot::default() }));
    }
    table
}

#[test]
fn a_big_folder_keeps_its_largest_files_and_folds_the_rest() {
    let (tree, report) = built(&big_folder(50), |o| o.keep_files = 10);
    let big = tree.root.child("Big").unwrap();
    let kept: Vec<u64> = big.children.iter().flatten().map(|c| c.size).collect();
    assert_eq!(kept, (41..=50).rev().collect::<Vec<u64>>());
    let folded = big.folded.as_ref().unwrap();
    assert_eq!((folded.count, folded.size, folded.allocated), (40, 820, Some(40 * 4096)));
    assert_eq!((big.size, big.allocated, report.folded_files), (1275, Some(50 * 4096), 40));
    // What types they were, so a type's total stays exact.
    let expected = [(".dll".into(), 420, 20), (".log".into(), 400, 20)];
    assert_eq!((&folded.exts[..], &tree.folded_exts[..]), (&expected[..], &expected[..]));
    assert_eq!(tree.root.child("Small").unwrap().folded, None);
}

#[test]
fn one_or_two_files_are_never_folded() {
    let (tree, _) = built(&big_folder(11), |o| o.keep_files = 10);
    let big = tree.root.child("Big").unwrap();
    assert_eq!((big.children.as_ref().unwrap().len(), &big.folded), (11, &None));
    // Nor anything in an ordinary folder.
    assert_eq!(built(&big_folder(150), |_| {}).0.root.child("Big").unwrap().folded, None);
}

#[test]
fn a_tree_past_its_budget_folds_by_size_as_well() {
    let (tree, report) = built(&big_folder(40), |o| o.byte_budget = 2500);
    let big = tree.root.child("Big").unwrap();
    let kept = big.children.as_ref().unwrap();
    let floor = report.size_floor.unwrap();
    assert!(kept.len() < 40 && kept.iter().all(|c| c.size > floor), "{floor}");
    let folded = big.folded.as_ref().unwrap();
    assert_eq!(folded.count as usize + kept.len(), 40);
    assert_eq!(kept.iter().map(|c| c.size).sum::<u64>() + folded.size, 820);
}

#[test]
fn nothing_is_listed_past_the_depth_limit() {
    let (tree, _) = built(&big_folder(50), |o| (o.keep_files, o.max_depth) = (10, 1));
    let big = tree.root.child("Big").unwrap();
    assert_eq!((big.size, &big.children, &big.folded), (1275, &None, &None));
    assert!(tree.folded_exts.is_empty());
}

// ------------------------------------------------------------- whole volumes

#[derive(Default)]
struct Fake {
    records: Vec<(usize, Vec<u8>)>,
    clusters: u64,
    used: Option<u64>,
    mft_clusters: Option<u64>,
}

fn entry(is_dir: bool, name: &str, parent: u64, more: &[Vec<u8>]) -> Vec<u8> {
    let mut all = vec![name_in(name, parent, 1)];
    all.extend(more.iter().cloned());
    record(if is_dir { 3 } else { 1 }, 0, 1, &all)
}

fn file(name: &str, parent: u64, size: u64) -> Vec<u8> {
    let runs = [(size.div_ceil(C), Some(20))];
    entry(false, name, parent, &[stream(Stream { size, runs: &runs, ..DATA })])
}

fn folder(name: &str, parent: u64) -> Vec<u8> {
    entry(true, name, parent, &[])
}

fn extension(base: u64, size: u64, vcn: u64, clusters: u64) -> Vec<u8> {
    record(1, base, 1, &[stream(Stream { size, vcn, runs: &[(clusters, Some(20))], ..DATA })])
}

impl Fake {
    fn new(records: &[(usize, Vec<u8>)]) -> Fake {
        Fake { records: records.to_vec(), clusters: 256, ..Fake::default() }
    }

    fn bytes(&self) -> Vec<u8> {
        let mut volume = vec![0u8; (self.clusters * C) as usize];
        put(&mut volume, 0, &boot(8, self.clusters * 8, MFT_CLUSTER, -10));
        let mut records = self.records.clone();
        records.push((5, folder(".", 5)));
        if let Some(used) = self.used {
            let at = self.clusters - 2;
            let bits = Stream { size: self.clusters.div_ceil(8), runs: &[(1, Some(at.cast_signed()))], ..DATA };
            records.push((6, entry(false, "$Bitmap", 5, &[stream(bits)])));
            for i in 0..used {
                volume[(at * C + i / 8) as usize] |= 1 << (i % 8);
            }
        }
        let count = records.iter().map(|r| r.0 + 1).max().unwrap() as u64;
        let clusters = self.mft_clusters.unwrap_or((count * RECORD as u64).div_ceil(C));
        let own = Stream { size: count * RECORD as u64, runs: &[(clusters, Some(4))], ..DATA };
        records.push((0, entry(false, "$MFT", 5, &[stream(own)])));
        for (at, bytes) in records {
            put(&mut volume, (MFT_CLUSTER * C) as usize + at * RECORD, &bytes);
        }
        volume
    }

    fn scan_with(&self, exclusions: &Exclusions) -> Result<(Tree, Stats), String> {
        scan_bytes(&self.bytes(), exclusions)
    }

    fn scan(&self) -> (Tree, Stats) {
        self.scan_with(&Exclusions::default()).unwrap()
    }
}

fn scan_bytes(volume: &[u8], exclusions: &Exclusions) -> Result<(Tree, Stats), String> {
    let mut read = |buffer: &mut [u8], offset: u64| {
        let from = usize::try_from(offset).map_err(|e| e.to_string())?;
        let part = volume.get(from..from + buffer.len()).ok_or("Read past end of fake volume")?;
        buffer.copy_from_slice(part);
        Ok(())
    };
    scan_volume(&mut read, &Options::new("C:", exclusions))
}

/// The $MFT's own entry sits in the root: it is a file like any other.
fn without_system(tree: &Tree) -> Vec<&str> {
    names(&tree.root).into_iter().filter(|n| !n.starts_with('$')).collect()
}

#[test]
fn a_tree_comes_from_the_file_table_alone() {
    let fake = Fake::new(&[
        (10, folder("Games", 5)),
        (11, file("save.dat", 10, 500)),
        (12, folder("art", 10)),
        (13, file("big.bin", 12, 6_000_000_000)),
        (14, folder("Users", 5)),
    ]);
    let (tree, stats) = fake.scan();
    assert_eq!(without_system(&tree), ["Games", "Users"]);
    let games = tree.root.child("Games").unwrap();
    assert_eq!((games.size, games.child("art").unwrap().size), (6_000_000_500, 6_000_000_000));
    assert_eq!(stats.records_read, 7);
    assert_eq!((stats.volume_bytes, stats.complete, stats.bitmap_used), (256 * C, true, None));
    assert_eq!((stats.total_bytes, stats.allocated_bytes), (tree.root.size, tree.root.allocated.unwrap()));
}

/// On a real drive 290 GB of files keep their size in an extension record.
#[test]
fn a_size_that_moved_to_an_extension_record_is_found() {
    let fake = Fake::new(&[
        (10, entry(false, "big.pak", 5, &[])),
        (11, extension(10, 3 * C, 0, 2)),
        (12, extension(10, 3 * C, 2, 1)),
        // One that has its own size keeps it, and adds the clusters.
        (13, file("own.pak", 5, 100)),
        (14, extension(13, 9999, 0, 1)),
        // A record of a file that is not there belongs to nothing.
        (15, extension(99_999, 5, 0, 1)),
    ]);
    let (tree, stats) = fake.scan();
    let big = tree.root.child("big.pak").unwrap();
    assert_eq!((big.size, big.allocated), (3 * C, Some(3 * C)));
    let own = tree.root.child("own.pak").unwrap();
    assert_eq!((own.size, own.allocated), (100, Some(2 * C)));
    assert_eq!((stats.completed_from_extensions, stats.records_read), (1, 4));
}

#[test]
fn a_table_that_goes_on_elsewhere_is_said_to_be_incomplete() {
    let mut fake = Fake::new(&[(30, file("far.bin", 5, 1))]);
    fake.mft_clusters = Some(2);
    let (tree, stats) = fake.scan();
    assert!(!stats.complete);
    assert_eq!(tree.root.child("far.bin"), None);
}

#[test]
fn a_volume_that_is_not_what_it_seems_is_an_error() {
    let none = Exclusions::default();
    assert!(scan_bytes(&vec![0; 1 << 20], &none).unwrap_err().contains("Not an NTFS volume"));
    let mut wiped = Fake::new(&[]).bytes();
    wiped[(MFT_CLUSTER * C) as usize] = 0;
    assert!(scan_bytes(&wiped, &none).unwrap_err().contains("does not start with a FILE record"));
    // Runs that lead outside the drive.
    let mut fake = Fake::new(&[]);
    fake.mft_clusters = Some(1 << 40);
    assert!(fake.scan_with(&none).unwrap_err().contains("own $DATA"));
}

#[test]
fn the_volumes_own_count_of_used_space_is_read_from_its_bitmap() {
    let mut fake = Fake::new(&[]);
    fake.used = Some(77);
    assert_eq!(fake.scan().1.bitmap_used, Some(77 * C));
}

#[test]
fn dates_streams_and_links_reach_the_tree() {
    let two_names = [
        name_in("shared.dll", 5, 1),
        name_in("other.dll", 5, 1),
        stream(Stream { size: 6000, runs: &[(2, Some(20))], ..DATA }),
    ];
    let index = stream(Stream { kind: 0xa0, name: "$I30", runs: &[(4, Some(30))], ..DATA });
    let zone = stream(Stream { name: "Zone.Identifier", size: 9, runs: &[(1, Some(50))], ..DATA });
    let fake = Fake::new(&[
        (10, record(1, 0, 2, &two_names)),
        (11, entry(true, "Big", 5, &[index])),
        (12, entry(false, "doc.txt", 11, &[resident(0x80, &[0; 10]), zone])),
        (13, record(1, 0, 1, &[dates(WHEN), name_in("dated.txt", 5, 1)])),
    ]);
    let (tree, stats) = fake.scan();
    assert_eq!(tree.root.child("shared.dll").unwrap().links, Some(2));
    assert_eq!((stats.hard_linked_files, stats.hard_link_extra_names), (1, 1));
    assert_eq!((stats.index_allocated, stats.stream_allocated), (4 * C, C));
    assert_eq!(tree.root.child("Big").unwrap().allocated, Some(5 * C));
    assert_eq!(tree.root.child("dated.txt").unwrap().modified, Some(WHEN));
    assert_eq!(tree.root.child("shared.dll").unwrap().modified, None);
}

#[test]
fn exclusions_reach_a_whole_volume_scan() {
    let fake = Fake::new(&[(10, folder("Games", 5)), (11, file("pak0.ucas", 10, 8192)), (12, file("a.iso", 5, 100))]);
    let without = Exclusions::new(&[r"C:\Games".into()], &[".iso".into()]);
    let (_, stats) = fake.scan_with(&without).unwrap();
    assert_eq!((stats.left_out.excluded_items, stats.left_out.excluded_bytes), (3, 8292));
    assert_eq!(stats.left_out.excluded_allocated, 3 * C);
}

// ------------------------------------------- the answer of the elevated copy

#[test]
fn a_tree_survives_the_trip_from_the_elevated_copy() {
    let dir = std::env::temp_dir().join(format!("prune-disk-fast-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir(&dir).unwrap();
    let (tree, stats) = Fake::new(&[(10, folder("Games", 5)), (11, file("λ save.dat", 10, 500))]).scan();
    write_tree(&tree_file(&dir, 'C'), &tree).unwrap();
    assert!(write_tree(&tree_file(&dir, 'C'), &tree).is_err(), "never over a file that is there");

    let answers = vec![
        Answer { letter: 'D', stats: None, error: Some("no".into()) },
        Answer { letter: 'C', stats: Some(stats), error: None },
        // Says it worked, but left no file.
        Answer { letter: 'E', stats: Some(stats), error: None },
    ];
    let json = serde_json::to_string(&answers).unwrap();
    let drives = read_answers(&['C', 'D', 'E', 'F'], serde_json::from_str(&json).unwrap(), &dir);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(drives.iter().map(|d| d.letter).collect::<String>(), "CDEF");
    assert_eq!(drives[0].result, Ok((tree, stats)));
    assert_eq!(drives[1].result, Err("no".into()));
    assert!(drives[2].result.is_err());
    assert_eq!(drives[3].result, Err("The drive was not part of the scan.".into()));
}

/// Lists that only one or three things are in, as most folders are: room for
/// more stays empty for as long as the app is open, and on a real drive that
/// was as much memory again as the scan.
#[test]
fn a_scan_that_is_read_back_takes_no_more_room_than_it_needs() {
    let files = |n: usize| (0..n).map(|i| Node::file(format!("{i}.bin"), 1)).collect::<Vec<_>>();
    let folders = (1..8).map(|n| Node::folder(format!("{n}"), files(n))).collect();
    let tree = Tree { root: Node::folder("C:", folders), ..Tree::default() };
    let read: Tree = serde_json::from_slice(&serde_json::to_vec(&tree).unwrap()).unwrap();
    assert_eq!(read, tree);
    fn spare(n: &Node) -> usize {
        n.children.iter().map(|c| c.capacity() - c.len() + c.iter().map(spare).sum::<usize>()).sum()
    }
    assert_eq!(spare(&read.root), 0);
}
