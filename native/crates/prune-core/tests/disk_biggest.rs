//! The ten biggest folders, as Simple mode lists them.
use prune_core::disk::biggest::folders;
use prune_core::disk::{Node, Tree};

fn file(size: u64) -> Node {
    Node::file("f.bin", size)
}

fn dir(name: &str, children: Vec<Node>) -> Node {
    Node::folder(name, children)
}

fn found(root: Node, n: usize) -> Vec<(String, u64)> {
    let tree = Tree { root, ..Tree::default() };
    folders(&tree, r"C:\", n).into_iter().map(|f| (f.path, f.size)).collect()
}

fn names(root: Node) -> Vec<String> {
    found(root, 10).into_iter().map(|(path, _)| path).collect()
}

/// "Users" and "Program Files" are where things are kept, not things: what is
/// in them is listed instead.
#[test]
fn the_folders_that_only_hold_other_folders_are_opened() {
    let tree = dir(
        "C:",
        vec![
            dir(
                "Users",
                vec![dir(
                    "Alex",
                    vec![
                        dir("Videos", vec![file(80)]),
                        dir("AppData", vec![dir("Local", vec![dir("Temp", vec![file(30)])])]),
                    ],
                )],
            ),
            dir("Program Files (x86)", vec![dir("Steam", vec![dir("steamapps", vec![file(900)])])]),
            dir("Windows", vec![dir("WinSxS", vec![file(50)])]),
        ],
    );
    assert_eq!(
        names(tree),
        [r"C:\Program Files (x86)\Steam", r"C:\Users\Alex\Videos", r"C:\Windows", r"C:\Users\Alex\AppData\Local\Temp",]
    );
}

#[test]
fn the_names_are_matched_however_windows_spells_them() {
    let tree = dir("C:", vec![dir("PROGRAMDATA", vec![dir("Vendor", vec![file(5)])])]);
    assert_eq!(names(tree), [r"C:\PROGRAMDATA\Vendor"]);
}

#[test]
fn only_folders_with_something_in_them_largest_first_and_no_more_than_asked() {
    let many: Vec<Node> = (0..15u64).map(|i| dir(&format!("d{i:02}"), vec![file(i)])).collect();
    let mut all = many;
    all.push(file(10_000));
    let got = found(dir("C:", all), 10);
    assert_eq!(got.len(), 10);
    assert_eq!(got[0], (r"C:\d14".to_owned(), 14));
    assert_eq!(got[9], (r"C:\d05".to_owned(), 5));
    assert!(got.iter().all(|(_, size)| *size > 0));
}

/// A program called "Local" inside an ordinary folder is just a folder.
#[test]
fn a_container_name_elsewhere_is_an_ordinary_folder() {
    let tree = dir("C:", vec![dir("Games", vec![dir("Users", vec![dir("Saves", vec![file(7)])])])]);
    assert_eq!(names(tree), [r"C:\Games"]);
}
