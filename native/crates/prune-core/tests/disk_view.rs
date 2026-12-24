//! What the Disk Map works out from a scan (3.x `folderTable.test.js`,
//! `sortFolderRows.test.js`, `extensionBreakdown.test.js`, `largestFiles.test.js`,
//! `limitCells.test.js`, `unscannedRemainder.test.js`, `searchFilter.test.js`,
//! `exportCsv.test.js`, `breadcrumbTrail.test.js`, `mftSubtree.test.js`).
use prune_core::disk::colors::{self, PALETTE, TypeColors, contrast, ink};
use prune_core::disk::edit::{put_back, take_out};
use prune_core::disk::export::{csv, field, file_name};
use prune_core::disk::fold::extension_of;
use prune_core::disk::paths::{breadcrumbs, drive_letter_of, drive_root_letter, folder_at, parent};
use prune_core::disk::search::Filter;
use prune_core::disk::treemap::{Rect, layout};
use prune_core::disk::view::{
    Column, MAX_CELLS, Row, Sort, What, breakdown, cells, coverage, largest_files, remainder, rows, sort_files,
    sort_rows,
};
use prune_core::disk::{Counts, Folded, Mark, Node, Tree};

fn marked(name: &str, mark: Mark) -> Node {
    Node { mark, ..Node::folder(name, Vec::new()) }
}

fn folded(mut node: Node, count: u64, size: u64, exts: &[(&str, u64, u64)]) -> Node {
    let exts = exts.iter().map(|(e, b, n)| ((*e).into(), *b, *n)).collect();
    node.folded = Some(Box::new(Folded { count, size, allocated: None, exts }));
    node.size += size;
    node
}

fn sample() -> Node {
    Node::folder(
        "C:",
        vec![
            Node::folder("Games", vec![Node::file("a.pak", 600), Node::folder("sub", vec![Node::file("b.PAK", 200)])]),
            Node::file("page.sys", 100),
            Node::file("readme", 60),
            marked("Locked", Mark::Unreadable),
            marked("Later", Mark::Unscanned),
        ],
    )
}

fn row<'a>(rows: &'a [Row], name: &str) -> &'a Row {
    rows.iter().find(|r| r.name == name).unwrap()
}

fn counts(files: u64, folders: u64) -> Option<Counts> {
    Some(Counts { files, folders })
}

#[test]
fn each_thing_in_a_folder_is_a_row() {
    let list = rows(&sample(), None);
    assert_eq!(list.len(), 5);
    let games = row(&list, "Games");
    assert_eq!((games.what, games.counts, games.items(), games.size), (What::Folder, counts(2, 1), Some(3), 800));
    assert!((games.percent - 800.0 / 960.0 * 100.0).abs() < 1e-9, "of this folder");
    assert_eq!(row(&list, "page.sys").counts, counts(1, 0));
    // Nobody looked inside these: not known, which is not zero.
    assert_eq!((row(&list, "Locked").counts, row(&list, "Later").counts), (None, None));
    let mut capped = Node::folder("Capped", Vec::new());
    capped.children = None;
    let within = rows(&Node::folder("x", vec![capped, Node::folder("Empty", Vec::new()), sample()]), None);
    assert_eq!((row(&within, "Capped").counts, row(&within, "Empty").counts), (None, counts(0, 0)));
    // Games, its sub and Locked; Later was never reached.
    assert_eq!(row(&within, "C:").counts, counts(4, 3));
    assert!(rows(&Node::file("x", 1), None).is_empty());
}

#[test]
fn size_on_disk_is_zero_for_a_file_only_where_it_was_measured() {
    let mut measured = sample();
    assert_eq!(row(&rows(&measured, None), "page.sys").allocated, None);
    measured.allocated = Some(1);
    let list = rows(&measured, None);
    assert_eq!((row(&list, "page.sys").allocated, row(&list, "Games").allocated), (Some(0), None));
}

#[test]
fn the_small_files_and_the_unread_part_have_rows_of_their_own() {
    let node = folded(sample(), 40, 90, &[]);
    let list = rows(&node, Some(500));
    assert_eq!((list[2].what, list[2].counts), (What::SmallerFiles(40), counts(40, 0)), "in its place by size");
    let last = list.last().unwrap();
    assert_eq!((last.what, last.size, last.counts, last.is_entry()), (What::NotScanned, 500, None, false));
    assert!((list.iter().map(|r| r.percent).sum::<f64>() - 100.0).abs() < 1e-9);
}

#[test]
fn unknown_figures_sink_whichever_way_the_list_runs() {
    let mut list = rows(&sample(), None);
    let order = |list: &[Row]| list.iter().map(|r| r.name.clone()).collect::<Vec<_>>();
    let by_items = Sort::default().pressed(Column::Items);
    assert!(!by_items.ascending);
    sort_rows(&mut list, by_items);
    assert_eq!(order(&list), ["Games", "page.sys", "readme", "Later", "Locked"]);
    sort_rows(&mut list, by_items.pressed(Column::Items));
    assert_eq!(order(&list), ["page.sys", "readme", "Games", "Later", "Locked"]);

    let by_name = by_items.pressed(Column::Name);
    assert!(by_name.ascending, "names start at A");
    let named = ["file10", "File2", "file1"].map(|n| Node::file(n, 1)).to_vec();
    let mut list = rows(&Node::folder("x", named), None);
    sort_rows(&mut list, by_name);
    assert_eq!(order(&list), ["file1", "File2", "file10"]);
}

#[test]
fn the_largest_files_are_found_at_any_depth() {
    let all = Filter::default();
    let found = largest_files(&sample(), r"C:\", &all, 2);
    let shown: Vec<(&str, u64)> = found.iter().map(|f| (f.path.as_str(), f.size)).collect();
    assert_eq!(shown, [(r"C:\Games\a.pak", 600), (r"C:\Games\sub\b.PAK", 200)]);
    let pak = Filter::new("*.pak").unwrap();
    assert_eq!(largest_files(&sample(), r"C:\", &pak, 60).len(), 2);
    assert!(largest_files(&sample(), "C:", &all, 0).is_empty());
    // Against the plain way of doing it.
    let many = Node::folder("x", (0..500u64).map(|i| Node::file(format!("f{i}"), i * 7919 % 1009)).collect());
    let mut sizes: Vec<u64> = many.children.iter().flatten().map(|c| c.size).collect();
    sizes.sort_by_key(|s| std::cmp::Reverse(*s));
    let best: Vec<u64> = largest_files(&many, "x", &all, 60).iter().map(|f| f.size).collect();
    assert_eq!(best, sizes[..60]);
    let mut files = found;
    sort_files(&mut files, Sort { column: Column::Name, ascending: false });
    assert_eq!(files[0].name, "b.PAK");
}

#[test]
fn space_is_shared_out_by_type() {
    let b = breakdown(&sample(), None);
    let shown: Vec<(&str, u64, u64)> = b.rows.iter().map(|r| (r.extension.as_str(), r.bytes, r.files)).collect();
    assert_eq!(shown, [(".pak", 800, 2), (".sys", 100, 1), ("", 60, 1)]);
    assert_eq!((b.bytes, b.files, b.unopened_bytes), (960, 4, 0));
    assert!((b.rows[0].percent - 800.0 / 960.0 * 100.0).abs() < 1e-9);
    // Bytes in a folder whose list was not kept have no type.
    let mut capped = Node::folder("Capped", Vec::new());
    (capped.size, capped.children) = (40, None);
    assert_eq!(breakdown(&Node::folder("x", vec![capped]), None).unopened_bytes, 40);
}

#[test]
fn folded_files_keep_their_types_once() {
    let node = folded(sample(), 40, 90, &[(".pak", 80, 30), ("", 10, 10)]);
    let of = |whole: Option<&[prune_core::disk::ExtRow]>| {
        let b = breakdown(&node, whole);
        (b.rows[0].bytes, b.files, b.unopened_bytes)
    };
    assert_eq!(of(None), (880, 44, 0));
    // The whole tree's list stands in for the blocks', and is not added to them.
    assert_eq!(of(Some(&[(".pak".into(), 85, 35), ("".into(), 5, 5)])), (885, 44, 0));
}

#[test]
fn a_type_is_a_short_last_part_with_a_letter_in_it() {
    for (name, ext) in [("a.TXT", ".txt"), ("x.tar.gz", ".gz"), ("a.7z", ".7z"), (".gitignore", ".gitignore")] {
        assert_eq!(extension_of(name).as_deref(), Some(ext));
    }
    for name in ["readme", "lib.so.7", "v1.2.3", "a.", "x.much-too-long-to-be", "a.b c", "α.βγ"] {
        assert_eq!(extension_of(name), None, "{name}");
    }
}

#[test]
fn too_many_blocks_become_one() {
    let of = |n: u64| cells(&rows(&Node::folder("x", (1..=n).map(|i| Node::file("f", i)).collect()), None), None);
    assert_eq!(of(121).len(), 121, "one left over is shown as itself");
    let many = of(500);
    assert_eq!((many.len(), many[0].size), (MAX_CELLS + 1, 500));
    let last = many.last().unwrap();
    assert_eq!((last.what, last.is_entry()), (What::SmallerItems(380), false));
    assert_eq!(many.iter().map(|c| c.size).sum::<u64>(), 500 * 501 / 2);
    let with_free = cells(&rows(&sample(), None), Some(1000));
    assert_eq!((with_free[0].what, with_free.len()), (What::FreeSpace, 4), "and nothing of no size");
}

#[test]
fn what_a_stopped_scan_never_reached_is_worked_out_from_the_drive() {
    let tree = |size, truncated| Tree { root: Node { size, ..Node::default() }, truncated, ..Tree::default() };
    assert_eq!(remainder(&tree(300, true), Some(1000)), Some(700));
    let c = coverage(&tree(300, true), Some(1000)).unwrap();
    assert_eq!((c.used, c.measured, c.percent), (1000, 300, 30));
    assert_eq!(coverage(&tree(1, true), Some(1_000_000)).unwrap().percent, 1, "something is never 0%");
    for (tree, used) in [
        (tree(300, false), Some(1000)),
        (tree(300, true), None),
        (tree(300, true), Some(0)),
        (tree(990, true), Some(1000)),
        (tree(2000, true), Some(1000)),
    ] {
        assert_eq!((remainder(&tree, used), coverage(&tree, used)), (None, None));
    }
}

// ------------------------------------------------------------------- colours

#[test]
fn the_biggest_types_have_colours_of_their_own() {
    let exts: Vec<String> = (0..20).map(|i| format!(".e{i}")).collect();
    let files = exts.iter().zip(1u64..).map(|(e, i)| Node::file(format!("x{e}"), 100 - i)).collect();
    let colors = TypeColors::new(&breakdown(&Node::folder("x", files), None).rows);
    assert_eq!((colors.of(".e0"), colors.of(".e15")), (PALETTE[0], PALETTE[15]));
    assert_eq!(colors.of(".e17"), TypeColors::default().of(".e17"), "the rest always the same one");
    assert_eq!(colors.of(""), colors::NO_EXTENSION);
    let list = rows(&sample(), Some(1));
    assert_eq!(colors.of_row(row(&list, "Games")), colors::FOLDER);
    assert_eq!(colors.of_row(list.last().unwrap()), colors::UNSCANNED);
}

#[test]
fn a_label_can_be_read_on_every_colour() {
    for fill in PALETTE.into_iter().chain([colors::NO_EXTENSION, colors::FOLDER, colors::UNSCANNED]) {
        assert!(contrast(ink(fill), fill) >= 4.5, "{fill:?}: {}", contrast(ink(fill), fill));
    }
    assert!((contrast([0; 3], [255; 3]) - 21.0).abs() < 0.01);
}

// -------------------------------------------------------------------- layout

#[test]
fn blocks_fill_the_map_each_with_its_share() {
    let sizes = [6000u64, 6000, 4000, 3000, 2000, 2000, 1000, 10, 0];
    for (w, h) in [(600.0f32, 400.0f32), (300.0, 900.0), (1200.0, 40.0)] {
        let rects = layout(&sizes, w, h);
        let total: u64 = sizes.iter().sum();
        for (r, size) in rects.iter().zip(sizes) {
            let share = size as f32 / total as f32 * w * h;
            assert!((r.width * r.height - share).abs() < 1.0, "{r:?} is not {share}");
            assert!(r.x >= 0.0 && r.y >= 0.0 && r.x + r.width <= w + 0.01 && r.y + r.height <= h + 0.01, "{r:?}");
        }
        for (i, a) in rects.iter().enumerate() {
            for b in &rects[i + 1..] {
                let apart = a.x + a.width <= b.x + 0.01
                    || b.x + b.width <= a.x + 0.01
                    || a.y + a.height <= b.y + 0.01
                    || b.y + b.height <= a.y + 0.01;
                assert!(apart || b.width * b.height < 0.01, "{a:?} over {b:?}");
            }
        }
    }
    // Close to square where it can be.
    let r = layout(&sizes, 600.0, 400.0)[0];
    assert!((r.width / r.height).max(r.height / r.width) < 2.0, "{r:?}");
    assert_eq!(layout(&[0, 0], 9.0, 9.0), [Rect::default(); 2]);
    assert!(layout(&[], 9.0, 9.0).is_empty() && layout(&[5], 0.0, 9.0)[0] == Rect::default());
}

// -------------------------------------------------------------------- search

fn hits(pattern: &str, name: &str) -> bool {
    Filter::new(pattern).unwrap().matches(name, &format!(r"C:\Games\{name}"))
}

#[test]
fn plain_text_is_found_anywhere_in_a_name() {
    assert!(!Filter::new("  ").unwrap().is_active() && hits("", "anything"));
    assert!(hits("SAVE", "my save.dat") && hits("  save ", "my save.dat") && !hits("save", "sav.dat"));
    assert!(hits("a.b(c", "xa.b(c") && !hits("a.b", "axb"));
    assert!(hits("ΆΛΦΑ", "άλφα.txt"));
    // With a slash it is about where the file is.
    assert!(hits(r"games\my", "my save.dat") && !hits("games", "my save.dat"));
}

#[test]
fn wildcards_cover_the_whole_name() {
    assert!(hits("*.PAK", "a.pak") && !hits("*.pak", "a.pak.bak") && hits("*pak*", "a.pak.bak"));
    assert!(hits("f?.txt", "f1.txt") && !hits("f?.txt", "f10.txt"));
    assert!(hits("a+(b)*", "A+(B).txt") && !hits("a+(b)*", "aab"));
    assert!(hits(r"C:\Games\*.pak", "a.pak"));
}

#[test]
fn a_regular_expression_goes_between_slashes() {
    assert!(hits(r"/^save\d+\.dat$/", "SAVE12.dat") && !hits(r"/^save\d+$/", "save12.dat"));
    assert!(hits("/^Save/s", "Save") && !hits("/^save/s", "Save"), "flags without i mind the case");
    assert!(Filter::new("/(/").is_err_and(|why| !why.is_empty() && !why.contains('\n')));
    assert_eq!(Filter::new("/a/g").unwrap_err(), "Unknown flag \"g\".");
    assert!(!hits("/", "a") && !hits("/a", "a"), "half of one is text");
}

// -------------------------------------------------------------------- export

#[test]
fn the_table_is_written_for_a_spreadsheet() {
    let mut node = sample();
    node.children.as_mut().unwrap()[1].modified = Some(1_700_000_000_000);
    node.children.as_mut().unwrap()[2].name = "Φάκελος, 日本".into();
    let text = csv(r"C:\", &rows(&node, Some(5)), |_| "Not scanned".into());
    let lines: Vec<&str> = text.split("\r\n").collect();
    assert_eq!(lines[0], "\u{feff}path,size,allocated,files,folders,modified");
    assert_eq!(lines[1], r"C:\Games,800,,2,1,");
    assert_eq!(lines[2], r"C:\page.sys,100,,1,0,2023-11-14T22:13:20.000Z");
    assert_eq!(lines[3], "\"C:\\Φάκελος, 日本\",60,,1,0,");
    assert_eq!((lines[6], lines[7], lines.len()), ("Not scanned,5,,,,", "", 8));
}

/// A file named like a formula must stay a name.
#[test]
fn nothing_written_can_run_as_a_formula() {
    for (text, written) in [
        ("plain", "plain"),
        ("a,b", "\"a,b\""),
        ("say \"hi\"", "\"say \"\"hi\"\"\""),
        ("two\nlines", "\"two\nlines\""),
        ("=1+1", "'=1+1"),
        ("@x", "'@x"),
        ("-x,y", "\"'-x,y\""),
    ] {
        assert_eq!(field(text), written);
    }
}

#[test]
fn an_exported_file_is_named_after_the_folder_and_the_day() {
    let name = |path| file_name(path, "csv", 1_700_000_000_000);
    assert_eq!(name(r"C:\Games\"), "prune-Games-2023-11-14.csv");
    assert_eq!((name(r"C:\"), name("")), ("prune-C-2023-11-14.csv".into(), "prune-diskmap-2023-11-14.csv".into()));
    assert_eq!(name(r"C:\a|b"), "prune-a_b-2023-11-14.csv");
}

// --------------------------------------------------------------------- paths

fn trail(path: &str) -> Vec<(String, String)> {
    breadcrumbs(path).into_iter().map(|c| (c.label, c.path)).collect()
}

#[test]
fn a_path_is_steps_that_can_each_be_opened() {
    let s = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    let expected = [s("C:", r"C:\"), s("Games", r"C:\Games"), s("Big", r"C:\Games\Big")];
    for path in [r"C:\Games\Big", r"C:\Games\Big\", r"C:\\Games\Big", "C:/Games/Big"] {
        assert_eq!(trail(path), expected, "{path}");
    }
    assert_eq!(trail(r"C:\"), [s("C:", r"C:\")]);
    assert_eq!(trail(r"\\nas\media\films"), [s(r"\\nas\media", r"\\nas\media"), s("films", r"\\nas\media\films")]);
    assert!(trail("  ").is_empty());
    assert_eq!((parent(r"C:\Games\Big"), parent(r"C:\Games")), (Some(r"C:\Games".into()), Some(r"C:\".into())));
    assert_eq!(parent(r"C:\"), None);
}

#[test]
fn a_drive_is_its_letter_and_nothing_after() {
    assert_eq!(
        [r"c:\", "C:", r"C:\x", r"\\nas\x", "Cx:", "", "1:"].map(drive_letter_of),
        [Some('C'), Some('C'), Some('C'), None, None, None, None]
    );
    assert_eq!([r"c:\", "C:", r"C:\x"].map(drive_root_letter), [Some('C'), Some('C'), None]);
}

#[test]
fn a_folder_is_found_in_a_scan_only_if_its_list_is_there() {
    let mut root = sample();
    let mut capped = Node::folder("Capped", Vec::new());
    capped.children = None;
    root.children.as_mut().unwrap().push(capped);
    let tree = Tree { root, ..Tree::default() };
    let find = |path: &str| folder_at(&tree, r"C:\", path).map(|n| n.name.to_string());
    assert_eq!(find(r"C:\"), Some("C:".into()));
    assert_eq!((find(r"c:\GAMES\SUB\"), find(r"C:\Games")), (Some("sub".into()), Some("Games".into())));
    for path in [r"C:\Capped", r"C:\Nope", r"D:\Games", r"C:\page.sys"] {
        assert_eq!(find(path), None, "{path}");
    }
    assert_eq!(folder_at(&tree, r"D:\Stuff", r"d:\stuff\Games").unwrap().size, 800);
    assert_eq!(folder_at(&tree, r"D:\Stuff", r"D:\"), None);
}

#[test]
fn what_is_taken_out_of_a_scan_can_be_put_back_as_it_was() {
    let mut tree = Tree { root: sample(), ..Tree::default() };
    tree.root.counts = Some(Box::new(Counts { files: 4, folders: 4 }));
    let whole = tree.clone();
    let taken = take_out(&mut tree, r"C:\", r"c:\games\SUB").expect("letter case does not matter");
    assert_eq!((tree.root.size, tree.root.child("Games").unwrap().size), (760, 600));
    assert!(tree.root.child("Games").unwrap().child("sub").is_none());
    assert_eq!(tree.root.counts.as_ref().unwrap().folders, 3);
    assert!(take_out(&mut tree, r"C:\", r"C:\Games\sub").is_none(), "it is gone");
    assert!(put_back(&mut tree, r"C:\", &taken));
    assert_eq!((tree.root.size, tree.root.counts.clone()), (whole.root.size, whole.root.counts.clone()));
    assert_eq!(tree.root.children, whole.root.children, "and in its place");
    assert!(!put_back(&mut tree, r"C:\", &taken), "there already");
}

#[test]
fn only_what_a_scan_covers_is_taken_out_of_it() {
    let mut tree = Tree { root: sample(), ..Tree::default() };
    for path in [r"C:\", r"D:\Games", r"C:\Nothing", r"C:\Games\a.pak\inside", ""] {
        assert!(take_out(&mut tree, r"C:\", path).is_none(), "{path}");
    }
    assert_eq!(tree.root, sample());
    // A walk of one folder: its own path is above everything in it.
    let mut games = Tree { root: sample().child("Games").unwrap().clone(), ..Tree::default() };
    assert!(take_out(&mut games, r"C:\Games", r"C:\Games\a.pak").is_some());
    assert_eq!(games.root.size, 200);
}
