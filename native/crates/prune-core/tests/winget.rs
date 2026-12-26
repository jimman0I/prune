//! The Installer's side of winget: what it asks for and how it reads what
//! comes back. No test starts winget.
use std::cell::RefCell;
use std::path::Path;

use prune_core::winget::{self, Outcome, Package, Ran, Source};

/// Captured from winget 1.30: CRLF, columns padded by screen width, so that a
/// Chinese name counts double.
const SEARCH: &str = "Name           Id                     Version      Match\r\n\
---------------------------------------------------------\r\n\
MDX Notes      maqibin.MDXNotes       1.0.3        Tag: x\r\n\
企业微信       Tencent.WeCom          5.0.16.6016  Tag: x\r\n\
微信开发者工具 Tencent.WeixinDevTools 2.02.2612010 Tag: x\r\n\
<additional entries truncated due to result limit>\r\n";

const SHOW: &str = "Found 7-Zip [7zip.7zip]\r\n\
Version: 26.06\r\n\
Publisher: Igor Pavlov\r\n\
Publisher Url: https://7-zip.org/\r\n\
Author: Igor Pavlov\r\n";

const LIST: &str = r#"{
  "$schema" : "https://aka.ms/winget-packages.schema.2.0.json",
  "Sources" : [
    { "Packages" : [ { "PackageIdentifier" : "7zip.7zip", "Version" : "26.06" },
                     { "PackageIdentifier" : "7zip.7zip" },
                     { "PackageIdentifier" : "--override" },
                     { "PackageIdentifier" : "Git.Git" } ],
      "SourceDetails" : { "Argument" : "https://cdn.winget.microsoft.com/cache", "Name" : "winget" } },
    { "Packages" : [ { "PackageIdentifier" : "9NBLGGH4NNS1" } ],
      "SourceDetails" : { "Name" : "msstore" } },
    { "Packages" : [ { "PackageIdentifier" : "Evil.App" } ],
      "SourceDetails" : { "Argument" : "https://example.invalid", "Name" : "somewhere" } }
  ],
  "WinGetVersion" : "1.30.320"
}"#;

/// The shape of `winget upgrade --source winget`, with made-up apps.
const UPGRADE: &str = "Name                    Id                    Version      Available\r\n\
----------------------------------------------------------------------\r\n\
Sample Editor (x64)     Sample.Editor         2.0.19       2.0.35\r\n\
Sample Player           Sample.Player         25.01        26.06\r\n\
Sample Launcher         Sample.Launcher       < 3.14.7     3.15.3\r\n\
Sample Player (old)     Sample.Player         24.00        26.06\r\n\
4 upgrades available.\r\n\
1 package(s) have version numbers that cannot be determined. Use --include-unknown to see all results.\r\n\
\r\n\
The following packages have an upgrade available, but require explicit targeting for upgrade:\r\n\
Name                    Id                    Version      Available\r\n\
----------------------------------------------------------------------\r\n\
Sample Chat             Sample.Chat           1.0          2.0\r\n";

fn package(id: &str, name: &str, version: &str, source: Source) -> Package {
    Package { id: id.into(), name: name.into(), version: version.into(), source }
}

#[test]
fn a_search_is_read_by_where_the_columns_stand() {
    assert_eq!(
        winget::parse_search(SEARCH),
        [
            package("maqibin.MDXNotes", "MDX Notes", "1.0.3", Source::Winget),
            package("Tencent.WeCom", "企业微信", "5.0.16.6016", Source::Winget),
            package("Tencent.WeixinDevTools", "微信开发者工具", "2.02.2612010", Source::Winget),
        ]
    );
}

/// The words of the header are Windows' language; only their places are used.
#[test]
fn a_search_in_another_language_reads_the_same() {
    let said = "  \r-\r   \rNom   ID      Version\r\n---------------------\r\nGit   Git.Git 2.1\r\n";
    assert_eq!(winget::parse_search(said), [package("Git.Git", "Git", "2.1", Source::Winget)]);
    assert!(winget::parse_search("No package found matching input criteria.\r\n").is_empty());
}

#[test]
fn the_publisher_and_version_are_the_two_lines_after_the_name() {
    let details = winget::parse_show(SHOW, "7zip.7zip");
    assert_eq!(details.publisher.as_deref(), Some("Igor Pavlov"));
    assert_eq!(details.version.as_deref(), Some("26.06"));
    let other = "Gefunden X [a.b]\r\nVersion： 2\r\nHerausgeber： Jemand\r\n";
    assert_eq!(winget::parse_show(other, "a.b").publisher.as_deref(), Some("Jemand"));
    let nothing = winget::parse_show("No package found matching input criteria.", "a.b");
    assert_eq!((nothing.publisher, nothing.version), (None, None));
}

/// A saved list is a file from anywhere: only ids that look like ids, and only
/// winget's own two sources, whatever address the file gives for them.
#[test]
fn a_saved_list_gives_only_what_is_safe_to_ask_winget_for() {
    let list = winget::parse_list(LIST).expect("reads");
    let ids: Vec<(&str, Source)> = list.iter().map(|p| (p.id.as_str(), p.source)).collect();
    assert_eq!(ids, [("7zip.7zip", Source::Winget), ("Git.Git", Source::Winget), ("9NBLGGH4NNS1", Source::MsStore)]);
    assert_eq!(list[0].version, "26.06");
    // winget writes a byte order mark.
    assert_eq!(winget::parse_list(&format!("\u{feff}{LIST}")).expect("reads").len(), 3);
    assert!(winget::parse_list("{}").is_err());
    assert!(winget::parse_list("not a list").is_err());
}

#[test]
fn an_id_cannot_be_an_option() {
    for id in ["7zip.7zip", "Notepad++.Notepad++", "Microsoft.VCRedist.2015+.x64", "9NBLGGH4NNS1"] {
        assert!(winget::valid_id(id), "{id}");
    }
    for id in ["", "-h", "--override", "a b", "a\"b", "a&b", "..", "a/b"] {
        assert!(!winget::valid_id(id), "{id}");
    }
}

#[test]
fn what_winget_is_asked() {
    let store = package("9NBLGGH4NNS1", "x", "", Source::MsStore);
    let app = package("7zip.7zip", "7-Zip", "26.06", Source::Winget);
    assert_eq!(
        winget::install_args(&app).join(" "),
        "install --id 7zip.7zip --exact --source winget --silent --accept-package-agreements --disable-interactivity"
    );
    assert!(winget::install_args(&store).contains(&"--accept-source-agreements".to_owned()));
    assert_eq!(
        winget::show_args(&app).join(" "),
        "show --id 7zip.7zip --exact --source winget --disable-interactivity"
    );
    assert_eq!(
        winget::search_args("--vlc").join(" "),
        "search --query vlc --source winget --count 30 --disable-interactivity"
    );
}

#[test]
fn a_search_that_finds_nothing_is_not_a_failure() {
    let none = |_: &[String]| Ok(Ran { code: winget::NOTHING_FOUND, out: "No package found.".into() });
    assert_eq!(winget::search(&none, "zzz"), Ok(Vec::new()));
    let broken = |_: &[String]| Ok(Ran { code: 1, out: "  \r\nThe source is broken.\r\n".into() });
    assert_eq!(winget::search(&broken, "vlc"), Err("The source is broken.".to_owned()));
    let found = |_: &[String]| Ok(Ran { code: 0, out: SEARCH.into() });
    assert_eq!(winget::search(&found, "x").expect("found").len(), 3);
}

#[test]
fn how_an_install_ended() {
    assert_eq!(winget::outcome(0, "Successfully installed"), Outcome::Installed);
    for code in [0x8A15002B_u32, 0x8A150061, 0x8A15010D] {
        assert_eq!(winget::outcome(code as i32, "..."), Outcome::Already);
    }
    assert_eq!(winget::outcome(1603, "Downloading\r\nInstaller failed with exit code: 1603\r\n\r\n"), {
        Outcome::Failed("Installer failed with exit code: 1603".into())
    });
    assert_eq!(winget::outcome(5, "  \r\n"), Outcome::Failed("0x00000005".into()));
}

/// Saving is winget's own export; the count is read back from the file.
#[test]
fn saving_counts_what_winget_wrote() {
    let dir = std::env::temp_dir().join(format!("prune-winget-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("apps.json");
    let asked = RefCell::new(String::new());
    let writes = |args: &[String]| {
        *asked.borrow_mut() = args.join(" ");
        std::fs::write(&args[2], LIST)?;
        Ok(Ran { code: 0, out: String::new() })
    };
    assert_eq!(winget::save(&writes, &file), Ok(3));
    let path = file.display();
    assert_eq!(*asked.borrow(), format!("export --output {path} --include-versions --disable-interactivity"));
    let fails = |_: &[String]| Ok(Ran { code: 1, out: "No access.".into() });
    assert_eq!(winget::save(&fails, Path::new(&dir.join("none.json"))), Err("No access.".to_owned()));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_upgrade_table_gives_what_is_installed_and_what_is_newer() {
    let read: Vec<(String, String, String)> =
        winget::parse_upgrade(UPGRADE).into_iter().map(|(p, from)| (p.id, from, p.version)).collect();
    let row = |id: &str, from: &str, to: &str| (id.to_owned(), from.to_owned(), to.to_owned());
    // One row an app, and the table ends where its rows do: the count, the
    // remarks and the packages winget leaves to be named are not in it.
    assert_eq!(
        read,
        [
            row("Sample.Editor", "2.0.19", "2.0.35"),
            row("Sample.Player", "25.01", "26.06"),
            row("Sample.Launcher", "< 3.14.7", "3.15.3"),
        ]
    );
    assert_eq!(winget::parse_upgrade(UPGRADE)[0].0.name, "Sample Editor (x64)");
}

/// A header word of two, where winget's language has one, is not two columns.
#[test]
fn a_header_of_two_words_does_not_split_a_column() {
    let said = "Nom             Numero exact   Version      Disponible\r\n\
------------------------------------------------------\r\n\
Sample          Sample.Longest 1.0          1.1\r\n";
    let read = winget::parse_upgrade(said);
    assert_eq!(read.len(), 1);
    assert_eq!(
        (read[0].0.id.as_str(), read[0].1.as_str(), read[0].0.version.as_str()),
        ("Sample.Longest", "1.0", "1.1")
    );
    assert!(winget::parse_upgrade("No installed package found matching input criteria.\r\n").is_empty());
}

#[test]
fn what_winget_is_asked_about_newer_versions() {
    assert_eq!(winget::upgrades_args(), ["upgrade", "--source", "winget", "--disable-interactivity"]);
    let p = package("Sample.Editor", "Sample Editor", "2.0.35", Source::Winget);
    assert_eq!(
        winget::upgrade_args(&p),
        [
            "upgrade",
            "--id",
            "Sample.Editor",
            "--exact",
            "--source",
            "winget",
            "--silent",
            "--accept-package-agreements",
            "--disable-interactivity"
        ]
    );
}

#[test]
fn nothing_newer_is_not_a_failure() {
    for code in [0, winget::NOTHING_FOUND] {
        let run = |_: &[String]| Ok(Ran { code, out: "No applicable upgrade found.\r\n".into() });
        assert_eq!(winget::upgrades(&run), Ok(Vec::new()));
    }
    let run = |_: &[String]| Ok(Ran { code: 1, out: "The source is broken.\r\n".into() });
    assert_eq!(winget::upgrades(&run), Err("The source is broken.".into()));
}

/// The same first number is a small step; anything Prune cannot read is not.
#[test]
fn a_small_update_is_one_with_the_same_main_version() {
    assert!(winget::small_update("2.0.19", "2.0.35"));
    assert!(winget::small_update("v1.4", "1.19.1"));
    for (from, to) in [("25.01", "26.06"), ("289", "291"), ("< 1.34.84", "1.34.84"), ("beta", "beta 2")] {
        assert!(!winget::small_update(from, to), "{from} to {to}");
    }
}
