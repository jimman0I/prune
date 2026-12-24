//! What a bug report carries (3.x `bugReport.test.js`). No test opens a page.
use prune_core::bug_report::*;

fn info() -> Info {
    Info { version: "4.0.0".into(), windows: "Windows 11 (build 26100)".into(), arch: "x64".into() }
}

fn decode(text: &str) -> String {
    let (bytes, mut out, mut i) = (text.as_bytes(), Vec::new(), 0);
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                out.push(u8::from_str_radix(&text[i + 1..i + 3], 16).unwrap());
                i += 2;
            }
            b'+' => out.push(b' '),
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8(out).unwrap()
}

/// The title and body the page would show.
fn read(url: &str) -> (String, String) {
    let query = url.strip_prefix(ISSUE_BASE).expect("Prune's own new-issue page");
    let (title, body) = query.split_once('&').unwrap();
    assert!(!body.contains('&') && !url.contains(['#', '\n', ' ']), "nothing leaks into the address: {url}");
    (decode(title.strip_prefix("title=").unwrap()), decode(body.strip_prefix("body=").unwrap()))
}

#[test]
fn a_build_has_the_name_people_know() {
    assert_eq!(windows_name(Some(22000)), "Windows 11 (build 22000)");
    assert_eq!(windows_name(Some(19045)), "Windows 10 (build 19045)");
    assert_eq!(windows_name(None), "Windows");
    assert_eq!((arch_name("x86_64"), arch_name("aarch64")), ("x64", "arm64"));
}

#[test]
fn this_pc_is_read_as_a_build_and_nothing_else() {
    let i = info_of_this_pc();
    assert_eq!(i.version, "4.0.0");
    let build = i.windows.strip_suffix(')').and_then(|w| w.rsplit_once("(build ")).expect("a build").1;
    assert!(build.parse::<u32>().unwrap() > 10000, "{}", i.windows);
}

fn info_of_this_pc() -> Info {
    prune_core::bug_report::info("4.0.0")
}

#[test]
fn the_words_come_first_and_the_system_after_them() {
    let (title, body) = read(&issue_url(" A title ", " It broke ", &info(), None).unwrap());
    assert_eq!(title, "A title");
    assert_eq!(body, "It broke\n\n---\nPrune 4.0.0 · Windows 11 (build 26100) · x64");
    let (title, body) = read(&issue_url("", "x", &info(), Some(0)).unwrap());
    assert_eq!(title, "");
    assert!(body.ends_with("x64 · Programs found: 0"), "{body}");
}

#[test]
fn signs_and_other_alphabets_arrive_as_written() {
    let text = "a & b # c = d + e % f\n\"γ\" 日本語 🙂";
    let (title, body) = read(&issue_url(text, text, &info(), None).unwrap());
    assert_eq!(title, text);
    assert_eq!(body.split("\n\n---\n").next(), Some(text));
}

#[test]
fn nothing_described_is_no_report() {
    assert_eq!(issue_url("A title", " \n ", &info(), None), None);
}

#[test]
fn too_much_is_cut_and_the_address_stays_short_enough() {
    let (title, body) = read(&issue_url(&"t".repeat(200), &"d".repeat(5000), &info(), None).unwrap());
    assert_eq!(title.len(), MAX_TITLE);
    assert_eq!(body.split("\n\n---\n").next().unwrap().len(), MAX_DESCRIPTION);
    // Nine characters of address for each of these.
    let url = issue_url(&"語".repeat(120), &"語".repeat(4000), &info(), Some(312)).unwrap();
    assert!(url.len() <= MAX_URL && url.len() > MAX_URL - 20, "{}", url.len());
    let (_, body) = read(&url);
    assert!(body.contains("語…\n\n---\nPrune 4.0.0") && body.ends_with("312"));
}

#[test]
fn only_prunes_own_page_is_opened() {
    for url in ["https://example.com/", "https://github.com/other/prune/issues/new?", "calc.exe", ""] {
        assert!(open(url).is_err(), "{url}");
    }
}
