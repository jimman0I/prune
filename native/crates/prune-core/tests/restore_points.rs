//! Restore points and the space they take: what WMI's answers mean and which
//! may be deleted. Nothing here touches System Restore.
use prune_core::restore_points::{self, Point};
use prune_core::wmi::Cell;

fn text(t: &str) -> Cell {
    Cell::Text(t.into())
}

fn row(sequence: i64, description: &str, time: &str) -> Vec<Cell> {
    vec![Cell::Number(sequence), text(description), text(time)]
}

#[test]
fn points_are_read_newest_first_and_a_row_without_a_number_is_left_out() {
    let rows = vec![
        row(4, "Windows Update", "20260101120000.000000-000"),
        row(9, "Sample Setup", "20260301120000.000000+120"),
        vec![Cell::Blank, text("broken"), Cell::Blank],
    ];
    let points = restore_points::points_from(&rows);
    assert_eq!(points.iter().map(|p| p.sequence).collect::<Vec<_>>(), [9, 4]);
    assert_eq!(points[0].description, "Sample Setup");
    assert_eq!(points[1].created, Some(1_767_268_800));
    assert_eq!(points[0].created, Some(1_772_359_200), "the offset is taken off");
}

#[test]
fn each_drives_space_is_named_by_its_letter() {
    let reference = |id: &str| text(&format!(r#"Win32_Volume.DeviceID="\\\\?\\Volume{{{id}}}\\""#));
    let storage = vec![
        vec![reference("aaa"), text("100"), text("200"), text("1000")],
        vec![reference("bbb"), text("5"), text("6"), text("18446744073709551615")],
    ];
    let volumes = vec![vec![text(r"\\?\Volume{aaa}\"), text("C:")]];
    let read = restore_points::storage_from(&storage, &volumes);
    assert_eq!((read[0].drive.as_str(), read[0].used, read[0].max), ("C:", 100, Some(1000)));
    assert_eq!((read[1].drive.as_str(), read[1].max), ("", None), "no letter, and no limit");
}

fn point(sequence: u32) -> Point {
    Point { sequence, description: String::new(), created: None }
}

/// Only what is in the list is asked of Windows, and what it refuses is said.
#[test]
fn only_points_that_exist_are_deleted() {
    let asked = std::cell::RefCell::new(Vec::new());
    let remove = |n: u32| {
        asked.borrow_mut().push(n);
        u32::from(n == 2) * 5
    };
    let failed = restore_points::delete_with(&[1, 2, 7], &[point(1), point(2), point(3)], &remove);
    assert_eq!(*asked.borrow(), [1, 2]);
    assert_eq!(failed, [2]);
}
