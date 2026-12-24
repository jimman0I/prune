//! The person's own rules (3.x `xmlParse`, the importer's tests, `userRules`,
//! `customLocations`, `customCleaners` and `cleanerRules.userRules`).
//!
//! Everything is in a temp folder; nothing under Windows is ever removed.
#![cfg(windows)]

use std::path::PathBuf;

use prune_core::clean::actions::Hooks;
use prune_core::clean::actions::wipe::{Progress, WipeError, Wiped};
use prune_core::clean::cancel::Cancel;
use prune_core::clean::cleaner_import::{Imported, MAX_XML_BYTES, Skip, Tally, import, import_file};
use prune_core::clean::custom_locations::{self as custom, CUSTOM_RULE_ID, LocationRefusal, MAX_CUSTOM_LOCATIONS};
use prune_core::clean::engine::{RuleResult, RuleScan, execute_rule, scan_rule};
use prune_core::clean::expand::expand_with;
use prune_core::clean::guards::{CleanGuards, Removal};
use prune_core::clean::jobs::elevatable;
use prune_core::clean::path_guard::PathGuard;
use prune_core::clean::rules::{Action, Rule, parse_rules};
use prune_core::clean::user_rules::{list_imported_in, remove_imported_in, save_imported_in, user_rules};
use prune_core::clean::xml::{self, Limits, XmlError};
use prune_core::removal::permanent::Candidate;
use prune_core::removal::quarantine::Store;
use serde_json::{Value, json};

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Tree {
        let dir = std::env::temp_dir().join(format!("PruneTest-{}-user-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Tree(dir)
    }
    fn p(&self, rel: &str) -> String {
        format!(r"{}\{rel}", self.0.display())
    }
    fn file(&self, rel: &str, body: &str) {
        let path = PathBuf::from(self.p(rel));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }
    fn exists(&self, rel: &str) -> bool {
        PathBuf::from(self.p(rel)).exists()
    }
    fn dir(&self) -> PathBuf {
        self.0.join("imported-cleaners")
    }
    fn store(&self) -> Store {
        Store { root: self.0.join("quarantine"), stats: self.0.join("stats.json") }
    }
    fn files_in(&self, dir: &PathBuf) -> Vec<String> {
        std::fs::read_dir(dir)
            .map_or(Vec::new(), |l| l.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect())
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn no_wipe(_: &CleanGuards, _: &Cancel, _: &mut dyn FnMut(&Progress)) -> Result<Wiped, WipeError> {
    panic!("nothing here wipes a drive")
}

fn run(tree: &Tree, rule: &Rule, guards: &CleanGuards) -> RuleResult {
    let store = tree.store();
    let mut hooks = Hooks::new(&store);
    hooks.wipe = &no_wipe;
    execute_rule(rule, guards, &hooks, &Cancel::new(), &mut |_| {})
}

fn scanned(rule: &Rule, guards: &CleanGuards) -> RuleScan {
    scan_rule(rule, guards, &Cancel::new(), &mut |_| {}).unwrap().unwrap()
}

// ------------------------------------------------------------------------ xml

#[test]
fn it_parses_a_nested_document() {
    let root = xml::parse(r#"<a x="1"><b>hello</b><c/></a>"#).unwrap();
    assert_eq!((root.name.as_str(), root.attr("x")), ("a", Some("1")));
    let names: Vec<&str> = root.children.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["b", "c"]);
    assert_eq!(root.children[0].text, "hello");
    assert!(root.children[1].children.is_empty());
}

#[test]
fn attributes_take_either_quote_and_any_space_and_keep_their_contents() {
    let root = xml::parse("<a  p = 'one'\n\tq=\"two\" />").unwrap();
    assert_eq!((root.attr("p"), root.attr("q")), (Some("one"), Some("two")));
    assert_eq!(xml::parse(r#"<a p="x > y"/>"#).unwrap().attr("p"), Some("x > y"));
    let path = r"%LocalAppData%\Foo\$$base$$/Bar";
    assert_eq!(xml::parse(&format!(r#"<action path="{path}"/>"#)).unwrap().attr("path"), Some(path));
    assert_eq!(xml::parse(r#"<ns:a b.c-d="1"/>"#).unwrap().attr("b.c-d"), Some("1"));
}

#[test]
fn text_is_joined_decoded_and_cdata_is_literal() {
    let root = xml::parse("<a>\n  <b>one</b>\n  <b>two</b>\n</a>").unwrap();
    assert_eq!(root.text.trim(), "");
    let texts: Vec<&str> = root.children.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(texts, ["one", "two"]);
    assert_eq!(xml::parse("<a>&lt;&gt;&amp;&quot;&apos; &#65;&#x42;</a>").unwrap().text, "<>&\"' AB");
    assert_eq!(xml::parse(r#"<a p="&lt;&amp;&#x43;"/>"#).unwrap().attr("p"), Some("<&C"));
    assert_eq!(xml::parse("<a><![CDATA[<not> & markup]]></a>").unwrap().text, "<not> & markup");
    assert_eq!(xml::parse("<a>  hello \n  world </a>").unwrap().collapsed_text(), "hello world");
}

#[test]
fn an_unknown_entity_or_a_bad_reference_is_an_error() {
    for text in ["<a>&nbsp;</a>", "<a>&#xZZ;</a>", "<a>&amp</a>", "<a>&#x110000;</a>", "<a>&#xD800;</a>", "<a>&#0;</a>"]
    {
        assert!(xml::parse(text).is_err(), "{text}");
    }
}

#[test]
fn declarations_comments_a_bom_and_a_plain_doctype_are_skipped() {
    let root = xml::parse(
        "<?xml version=\"1.0\"?>\n<!-- with <tags> and -dashes- -->\n<?pi data?>\n<a><!-- inside --><b/></a>\n<!-- after -->",
    )
    .unwrap();
    assert_eq!((root.name.as_str(), root.children.len()), ("a", 1));
    assert_eq!(xml::parse("\u{feff}<a/>").unwrap().name, "a");
    let typed = r#"<!DOCTYPE cleaner SYSTEM "cleaner.dtd"><cleaner/>"#;
    assert_eq!(xml::parse(typed).unwrap().name, "cleaner");
}

#[test]
fn a_doctype_with_an_internal_subset_is_refused() {
    let bomb = r#"<?xml version="1.0"?><!DOCTYPE lolz [<!ENTITY lol "lol">]><lolz>&lol;</lolz>"#;
    assert!(xml::parse(bomb).unwrap_err().message.contains("internal"));
}

#[test]
fn malformed_input_is_an_error() {
    for (name, text) in [
        ("empty", ""),
        ("only whitespace", "   \n "),
        ("text and no element", "hello"),
        ("unclosed element", "<a><b></a>"),
        ("never closed", "<a>"),
        ("mismatched close", "<a></b>"),
        ("two roots", "<a/><b/>"),
        ("two roots, the first closed", "<a></a><b></b>"),
        ("text after the root", "<a/>junk"),
        ("attribute with no value", "<a p/>"),
        ("unquoted attribute", "<a p=1/>"),
        ("unterminated attribute", "<a p=\"x/>"),
        ("duplicate attribute", "<a p=\"1\" p=\"2\"/>"),
        ("< in an attribute value", "<a p=\"<\"/>"),
        ("unterminated comment", "<a><!-- never ends</a>"),
        ("unterminated CDATA", "<a><![CDATA[ never ends</a>"),
        ("bad tag name", "<1a/>"),
        ("stray ampersand", "<a>x & y</a>"),
        ("unterminated tag", "<a"),
        ("close with attributes", "<a></a x=\"1\">"),
    ] {
        assert!(xml::parse(text).is_err(), "{name}");
    }
}

#[test]
fn an_error_says_where() {
    let XmlError { line, .. } = xml::parse("<a>\n  <b>\n</a>").unwrap_err();
    assert_eq!(line, 3);
    assert!(xml::parse("<a>\n  <b>\n</a>").unwrap_err().to_string().contains("line 3"));
}

#[test]
fn depth_and_element_count_are_capped_without_recursion() {
    let deep = format!("{}{}", "<a>".repeat(70), "</a>".repeat(70));
    assert!(xml::parse(&deep).unwrap_err().message.contains("deep"));
    assert!(xml::parse_with(&deep, Limits { max_depth: 100, ..xml::DEFAULT_LIMITS }).is_ok());
    let wide = format!("<a>{}</a>", "<b/>".repeat(60));
    let few = Limits { max_nodes: 50, ..xml::DEFAULT_LIMITS };
    assert!(xml::parse_with(&wide, few).unwrap_err().message.contains("elements"));
    let large = format!("<a>{}</a>", r#"<b p="1">t</b>"#.repeat(20_000));
    assert_eq!(xml::parse_with(&large, Limits { max_nodes: 100_000, ..few }).unwrap().children.len(), 20_000);
}

#[test]
fn children_are_found_by_name() {
    let root = xml::parse(r#"<a><b id="1"/><c/><b id="2"/></a>"#).unwrap();
    let ids: Vec<_> = root.children_named("b").filter_map(|b| b.attr("id")).collect();
    assert_eq!(ids, ["1", "2"]);
    assert_eq!(root.first_child("b").and_then(|b| b.attr("id")), Some("1"));
    assert!(root.first_child("zzz").is_none());
}

// ------------------------------------------------------------------- importer

fn cleaner(body: &str) -> Imported {
    import(&format!(
        "<?xml version=\"1.0\"?>\n<cleaner id=\"demo\">\n<label>Demo app</label>\n<description>A demo</description>\n{body}\n</cleaner>"
    ))
    .unwrap()
}

fn option(actions: &str) -> Imported {
    cleaner(&format!(r#"<option id="a"><label>A</label>{actions}</option>"#))
}

fn delete(search: &str, path: &str) -> String {
    format!(r#"<action command="delete" search="{search}" path="{path}"/>"#)
}

/// The paths of a rule's action that takes files only, or whole trees.
fn paths(rule: &Rule, files: bool) -> Vec<String> {
    rule.actions
        .iter()
        .filter_map(|a| match a {
            Action::Delete { paths, files_only, user_defined, .. } if *files_only == files => {
                assert!(*user_defined, "every imported delete is kept out of the protected places");
                Some(paths.clone())
            }
            _ => None,
        })
        .flatten()
        .collect()
}

fn skips(imported: &Imported) -> Vec<(&str, &str, u64)> {
    imported
        .report
        .skipped
        .iter()
        .map(|Skip { kind, detail, count }| (kind.as_str(), detail.as_str(), *count))
        .collect()
}

fn tally(total: u64, imported: u64, skipped: u64) -> Tally {
    Tally { total, imported, skipped }
}

#[test]
fn a_delete_option_becomes_a_rule_never_ticked_and_never_safe() {
    let got = cleaner(
        r#"<option id="cache"><label>Cache</label><description>Cached pages</description>
           <action command="delete" search="walk.all" path="%LocalAppData%\Demo\Cache"/></option>"#,
    );
    assert_eq!((got.id.as_str(), got.label.as_str(), got.description.as_str()), ("demo", "Demo app", "A demo"));
    let [rule] = got.rules.as_slice() else { panic!("{:?}", got.rules) };
    assert_eq!(
        (rule.id.as_str(), rule.category.as_str(), rule.name.as_str(), rule.description.as_str()),
        ("imp_demo_cache", "Demo app", "Cache", "Cached pages")
    );
    assert!(!rule.recommended && !rule.is_safe && !rule.risky && rule.imported);
    assert_eq!(paths(rule, false), [r"%LocalAppData%\Demo\Cache"]);
    assert_eq!((got.report.options, got.report.actions), (tally(1, 1, 0), tally(1, 1, 0)));
    assert!(got.report.skipped.is_empty());
}

#[test]
fn file_and_glob_take_files_only_and_the_walks_take_everything() {
    for (search, files) in [("file", true), ("glob", true), ("walk.files", false), ("walk.all", false)] {
        let got = option(&delete(search, r"%AppData%\Demo\x"));
        assert_eq!(paths(&got.rules[0], files).len(), 1, "{search}");
        assert_eq!(paths(&got.rules[0], !files).len(), 0, "{search}");
    }
}

#[test]
fn walk_top_and_deep_are_not_supported_and_are_counted() {
    for search in ["walk.top", "deep"] {
        let got = option(&delete(search, r"%AppData%\Demo\x"));
        assert!(got.rules.is_empty());
        assert_eq!((got.report.actions, got.report.options), (tally(1, 0, 1), tally(1, 0, 1)));
        assert_eq!(skips(&got), [("search", search, 1)]);
    }
}

#[test]
fn actions_of_a_kind_are_grouped_into_one() {
    let got = option(
        &[("walk.all", "one"), ("file", "f1"), ("walk.all", "two"), ("file", "f2"), ("file", "f2")]
            .map(|(s, n)| delete(s, &format!(r"%AppData%\D\{n}")))
            .concat(),
    );
    assert_eq!(got.rules[0].actions.len(), 2);
    assert_eq!(paths(&got.rules[0], true), [r"%AppData%\D\f1", r"%AppData%\D\f2"]);
    assert_eq!(paths(&got.rules[0], false), [r"%AppData%\D\one", r"%AppData%\D\two"]);
}

#[test]
fn unsupported_commands_are_counted_by_name() {
    let got = option(&format!(
        r#"{}<action command="winreg" path="HKCU\Software\D"/><action command="winreg" path="HKCU\Software\E"/>
           <action command="sqlite.vacuum" search="file" path="%AppData%\D\db"/>
           <action command="shred" search="file" path="%AppData%\D\y"/>"#,
        delete("file", r"%AppData%\D\x")
    ));
    assert_eq!(got.rules.len(), 1);
    assert_eq!((got.report.actions, got.report.options), (tally(5, 1, 4), tally(1, 1, 0)));
    assert_eq!(skips(&got), [("command", "winreg", 2), ("command", "sqlite.vacuum", 1), ("command", "shred", 1)]);
}

#[test]
fn an_option_with_nothing_importable_is_skipped_whole() {
    let got = cleaner(
        r#"<option id="vacuum"><label>Vacuum</label><action command="sqlite.vacuum" path="%AppData%\D\db"/></option>
           <option id="cache"><label>Cache</label><action command="delete" search="file" path="%AppData%\D\c"/></option>"#,
    );
    assert_eq!(got.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["imp_demo_cache"]);
    assert_eq!(got.report.options, tally(2, 1, 1));
}

#[test]
fn a_regular_expression_filter_skips_the_action() {
    let got = option(
        &["regex", "nregex", "wholeregex", "nwholeregex"]
            .map(|f| format!(r#"<action command="delete" search="walk.files" path="%AppData%\D" {f}="x"/>"#))
            .concat(),
    );
    assert!(got.rules.is_empty());
    assert_eq!(skips(&got), [("filter", "regex", 4)]);
}

#[test]
fn actions_for_another_system_are_skipped() {
    let got = option(
        r#"<action command="delete" search="file" path="~/.config/x" os="linux"/>
           <action command="delete" search="file" path="%AppData%\x" os="windows"/>"#,
    );
    assert_eq!(got.report.actions, tally(2, 1, 1));
    assert_eq!(skips(&got), [("os", "linux", 1)]);

    let linux = import(&format!(
        r#"<cleaner id="linuxonly" os="linux"><option id="a">{}{}</option></cleaner>"#,
        delete("file", "~/.config/x"),
        delete("file", "~/.cache/y")
    ))
    .unwrap();
    assert!(linux.rules.is_empty());
    assert_eq!((linux.report.options, linux.report.actions), (tally(1, 0, 1), tally(2, 0, 2)));
    assert_eq!(skips(&linux), [("os", "linux", 2)]);
}

#[test]
fn a_variable_it_cannot_resolve_is_named() {
    let got = option(&(delete("file", "$$nope$$/x") + &delete("file", r"%MadeUp%\x")));
    assert_eq!(skips(&got), [("variable", "$$nope$$", 1), ("variable", "%MadeUp%", 1)]);
}

#[test]
fn relative_climbing_and_missing_paths_are_skipped() {
    for path in [r"relative\dir\x", r"%AppData%\..\..\Windows", "", "  "] {
        let got = option(&delete("file", path));
        assert!(got.rules.is_empty(), "{path}");
        assert_eq!(skips(&got), [("path", "", 1)], "{path}");
    }
}

#[test]
fn a_wildcard_near_the_top_of_a_drive_is_skipped() {
    let got = option(&(delete("walk.all", r"C:\*") + &delete("walk.all", r"C:\Users\*")));
    assert_eq!(skips(&got), [("path", "", 2)]);
}

#[test]
fn a_cleaners_own_variables_are_substituted_with_the_windows_value() {
    let got = cleaner(
        r#"<var name="base"><value os="windows">%UserProfile%\AppData\Roaming\Slack</value><value os="linux">~/.config/Slack</value></var>
           <option id="c"><label>C</label><action command="delete" search="walk.all" path="$$base$$/Cache"/></option>"#,
    );
    assert_eq!(paths(&got.rules[0], false), [r"%UserProfile%\AppData\Roaming\Slack\Cache"]);
}

#[test]
fn several_windows_values_give_a_path_each() {
    let got = cleaner(
        r#"<var name="ie"><value>%UserProfile%\Local Settings</value><value>%UserProfile%\Ustawienia lokalne</value></var>
           <option id="c"><label>C</label><action command="delete" search="walk.files" path="$$ie$$\Temp"/></option>"#,
    );
    assert_eq!(
        paths(&got.rules[0], false),
        [r"%UserProfile%\Local Settings\Temp", r"%UserProfile%\Ustawienia lokalne\Temp"]
    );
}

#[test]
fn a_variable_may_use_another_and_a_loop_does_not_hang() {
    let got = cleaner(
        r#"<var name="a"><value>%AppData%\$$b$$</value></var><var name="b"><value>Deep</value></var>
           <var name="x"><value>$$y$$</value></var><var name="y"><value>$$x$$</value></var>
           <option id="ok"><label>OK</label><action command="delete" search="file" path="$$a$$\f"/></option>
           <option id="loop"><label>Loop</label><action command="delete" search="file" path="$$x$$\f"/></option>"#,
    );
    assert_eq!(got.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["imp_demo_ok"]);
    assert_eq!(paths(&got.rules[0], true), [r"%AppData%\Deep\f"]);
    assert_eq!(skips(&got), [("variable", "$$x$$", 1)]);
}

#[test]
fn a_variable_that_multiplies_stops() {
    let values: String = (0..40).map(|i| format!("<value>v{i}</value>")).collect();
    let got = cleaner(&format!(
        r#"<var name="m">{values}</var><option id="a"><action command="delete" search="file" path="C:\a\$$m$$\$$m$$"/></option>"#
    ));
    assert_eq!(skips(&got), [("variable", "(too many combinations)", 1)]);
}

#[test]
fn slashes_become_backslashes_and_a_tilde_is_kept() {
    let got = option(&delete("walk.all", "~/a/b/"));
    assert_eq!(paths(&got.rules[0], false), [r"~\a\b"]);
}

#[test]
fn it_knows_the_windows_variables_cleaner_files_use() {
    for v in [
        "%LocalAppData%",
        "%AppData%",
        "%UserProfile%",
        "%Temp%",
        "%WinDir%",
        "%ProgramFiles%",
        "%CommonAppData%",
        "%LocalAppDataLow%",
        "%WindowsSystem%",
    ] {
        assert_eq!(option(&delete("file", &format!(r"{v}\Demo\f"))).rules.len(), 1, "{v}");
    }
}

#[test]
fn a_warning_marks_the_rule_as_losing_data() {
    let got = cleaner(
        r#"<option id="p"><label>Passwords</label><description>Saved logins</description>
           <warning>This option will delete your saved passwords.</warning>
           <action command="delete" search="file" path="%AppData%\D\Login Data"/></option>"#,
    );
    assert!(got.rules[0].risky);
    assert_eq!(got.rules[0].description, "Saved logins This option will delete your saved passwords.");
}

#[test]
fn missing_labels_fall_back_to_ids_made_safe() {
    let got = import(&format!(
        r#"<cleaner id="My App!"><option id="Cache Files">{}</option><option>{}</option></cleaner>"#,
        delete("file", r"%AppData%\x"),
        delete("file", r"%AppData%\y")
    ))
    .unwrap();
    assert_eq!((got.id.as_str(), got.label.as_str()), ("my_app", "My App!"));
    assert_eq!((got.rules[0].id.as_str(), got.rules[0].name.as_str()), ("imp_my_app_cache_files", "Cache Files"));
    assert_eq!((got.rules[1].id.as_str(), got.rules[1].name.as_str()), ("imp_my_app_option2", "Option 2"));
}

#[test]
fn a_file_that_cannot_be_imported_says_which_way() {
    let code = |text: &str| import(text).unwrap_err().code;
    let big = format!(r#"<cleaner id="big">{}</cleaner>"#, " ".repeat(MAX_XML_BYTES));
    assert_eq!(code(&big), "tooLarge");
    assert_eq!(code(r#"{"json": true}"#), "notXml");
    assert_eq!(code(""), "notXml");
    assert_eq!(code("<html><body/></html>"), "notCleaner");
    assert_eq!(code(r#"<cleaner><option id="a"/></cleaner>"#), "noId");
    assert_eq!(code(r#"<!DOCTYPE c [<!ENTITY a "aaaa">]><cleaner id="x">&a;</cleaner>"#), "notXml");
    let actions = delete("file", r"%AppData%\x").repeat(5001);
    assert_eq!(code(&format!(r#"<cleaner id="x"><option id="a">{actions}</option></cleaner>"#)), "tooLarge");
    let options = r#"<option id="a"/>"#.repeat(201);
    assert_eq!(code(&format!(r#"<cleaner id="x">{options}</cleaner>"#)), "tooLarge");
}

#[test]
fn a_file_on_disk_is_refused_by_its_size_before_it_is_read() {
    let t = Tree::new("size");
    t.file("big.xml", &"x".repeat(MAX_XML_BYTES + 1));
    t.file("ok.xml", r#"<cleaner id="ok"/>"#);
    assert_eq!(import_file(t.p("big.xml").as_ref()).unwrap_err().code, "tooLarge");
    assert_eq!(import_file(t.p("ok.xml").as_ref()).unwrap().id, "ok");
    assert_eq!(import_file(t.p("none.xml").as_ref()).unwrap_err().code, "unreadable");
}

#[test]
fn a_command_that_looks_like_a_shell_command_is_only_a_name() {
    let got = option(
        r#"<action command="process" path="powershell -c calc"/>
           <action command="delete&amp;calc" search="file" path="%AppData%\x"/>"#,
    );
    assert!(got.rules.is_empty());
    assert_eq!(got.report.skipped.iter().map(|s| s.kind.as_str()).collect::<Vec<_>>(), ["command", "command"]);
}

/// Every cleaner file of this format on this machine, read only. Skipped unless
/// `PRUNE_REFERENCE_CLEANERS_DIR` names a folder of them.
#[test]
fn real_cleaner_files_import_or_are_refused_and_their_reports_add_up() {
    let Some(dir) = std::env::var_os("PRUNE_REFERENCE_CLEANERS_DIR") else { return };
    let mut seen = 0;
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        if entry.path().extension().is_none_or(|e| e != "xml") {
            continue;
        }
        seen += 1;
        let got = import_file(&entry.path()).unwrap();
        let r = &got.report;
        assert_eq!(r.actions.imported + r.actions.skipped, r.actions.total);
        assert_eq!(r.options.imported + r.options.skipped, r.options.total);
        assert_eq!(r.options.imported as usize, got.rules.len());
        assert_eq!(r.skipped.iter().map(|s| s.count).sum::<u64>(), r.actions.skipped);
        for rule in &got.rules {
            for p in paths(rule, true).into_iter().chain(paths(rule, false)) {
                assert!(!p.contains("..") && !p.contains("$$"), "{p}");
            }
        }
    }
    assert!(seen > 20);
}

// ----------------------------------------------------------- custom locations

fn lookup(name: &str) -> Option<String> {
    match name {
        "LOCALAPPDATA" => Some(r"C:\Users\me\AppData\Local".into()),
        "USERPROFILE" => Some(r"C:\Users\me".into()),
        _ => None,
    }
}

fn expand(raw: &str) -> String {
    expand_with(raw, &lookup)
}

fn location(raw: &str) -> Result<String, LocationRefusal> {
    custom::validate_with(raw, &expand, &PathGuard::for_tests())
}

#[test]
fn ordinary_locations_are_accepted_as_written() {
    for path in [
        r"D:\Games\Cache",
        r"D:\Games\Cache\*.tmp",
        r"C:\Users\me\Downloads\old\*",
        r"%LOCALAPPDATA%\MyApp\logs",
        r"~\Scratch",
        r"\\server\share\scratch\*.bak",
    ] {
        assert_eq!(location(path), Ok(path.to_owned()));
    }
    assert_eq!(location("  D:/Games/Cache/  "), Ok(r"D:\Games\Cache".into()));
}

#[test]
fn what_cannot_be_saved_says_why() {
    for (path, why) in [
        ("", "empty"),
        ("   ", "empty"),
        (r"relative\folder", "relative"),
        ("Cache", "relative"),
        (r".\here", "relative"),
        (r"D:\Games\..\..\Windows", "climb"),
        (r"C:\", "protected"),
        ("C:", "protected"),
        (r"C:\Windows", "protected"),
        (r"C:\Windows\System32\*.dll", "protected"),
        (r"C:\Program Files\Something", "protected"),
        (r"C:\Users", "protected"),
        (r"C:\Users\me", "protected"),
        (r"C:\*", "wildcard"),
        (r"D:\*", "wildcard"),
        (r"D:\Games\*", "wildcard"),
        // A variable that is not set leaves nothing absolute.
        (r"%APPDATA%\x", "relative"),
    ] {
        assert_eq!(location(path).map_err(LocationRefusal::code), Err(why), "{path}");
    }
    assert_eq!(location(&format!(r"D:\{}", "a".repeat(600))), Err(LocationRefusal::Long));
}

fn saved(value: Value) -> Vec<String> {
    custom::normalize_with(Some(&value), &expand, &PathGuard::for_tests())
}

#[test]
fn the_saved_list_keeps_the_valid_ones_without_duplicates_and_capped() {
    assert_eq!(saved(json!([r"D:\A", "nope", r"d:\a", "D:/B/", r"C:\Windows", "", 5])), [r"D:\A", r"D:\B"]);
    for bad in [json!(null), json!("D:\\A"), json!(5), json!({})] {
        assert!(saved(bad).is_empty());
    }
    let many: Vec<String> = (0..MAX_CUSTOM_LOCATIONS + 20).map(|i| format!(r"D:\Dir{i}")).collect();
    assert_eq!(saved(json!(many)).len(), MAX_CUSTOM_LOCATIONS);
}

#[test]
fn the_locations_are_one_rule_never_ticked_and_kept_from_protected_places() {
    assert_eq!(custom::rule(&[]), None);
    let rule = custom::rule(&[r"D:\A".into(), r"D:\B\*.tmp".into()]).unwrap();
    assert_eq!(
        (rule.id.as_str(), rule.category.as_str(), rule.name.as_str()),
        (CUSTOM_RULE_ID, "Custom", "Custom locations")
    );
    assert!(!rule.recommended && !rule.is_safe && !rule.risky && !rule.confirm_every_time && rule.user_defined);
    assert!(matches!(
        rule.actions.as_slice(),
        [Action::Delete { paths, user_defined: true, files_only: false, .. }] if paths.len() == 2
    ));
}

// ------------------------------------------------------------- stored cleaners

fn demo() -> Imported {
    import(
        r#"<cleaner id="demo"><label>Demo demo</label><option id="cache"><label>Cache</label>
           <action command="delete" search="walk.all" path="%AppData%\Demo\Cache"/>
           <action command="winreg" path="HKCU\Software\Demo"/></option></cleaner>"#,
    )
    .unwrap()
}

#[test]
fn each_cleaner_is_one_file_listed_with_its_report() {
    let t = Tree::new("store");
    assert!(list_imported_in(&t.dir()).is_empty());
    save_imported_in(&t.dir(), &demo(), "demo.xml", 1_700_000_000_000).unwrap();
    assert_eq!(t.files_in(&t.dir()), ["demo.json"]);
    let [entry] = list_imported_in(&t.dir()).try_into().unwrap();
    assert_eq!(
        (entry.id.as_str(), entry.label.as_str(), entry.source.as_str(), entry.imported_at, entry.rule_count),
        ("demo", "Demo demo", "demo.xml", 1_700_000_000_000, 1)
    );
    let report = entry.report.unwrap();
    assert_eq!((report.skipped[0].kind.as_str(), report.skipped[0].detail.as_str()), ("command", "winreg"));
    save_imported_in(&t.dir(), &demo(), "again.xml", 1).unwrap();
    assert_eq!(list_imported_in(&t.dir()).len(), 1);
    assert_eq!(list_imported_in(&t.dir())[0].source, "again.xml");
}

#[test]
fn the_stored_file_is_one_3x_can_read() {
    let t = Tree::new("shape");
    save_imported_in(&t.dir(), &demo(), "demo.xml", 1).unwrap();
    let stored: Value = serde_json::from_str(&std::fs::read_to_string(t.dir().join("demo.json")).unwrap()).unwrap();
    let rule = &stored["rules"][0];
    assert_eq!(
        (&rule["id"], &rule["importedFrom"], &rule["imported"]),
        (&json!("imp_demo_cache"), &json!("demo"), &json!(true))
    );
    assert_eq!((&rule["actions"][0]["type"], &rule["actions"][0]["userDefined"]), (&json!("delete"), &json!(true)));
}

#[test]
fn a_file_that_is_not_a_stored_cleaner_is_skipped() {
    let t = Tree::new("broken");
    t.file(r"imported-cleaners\broken.json", "{ nope");
    t.file(r"imported-cleaners\odd.json", r#"{"hello":1}"#);
    t.file(r"imported-cleaners\notes.txt", "ignored");
    assert!(list_imported_in(&t.dir()).is_empty());
}

#[test]
fn a_cleaner_is_removed_once_and_an_id_never_names_a_path() {
    let t = Tree::new("remove");
    save_imported_in(&t.dir(), &demo(), "d.xml", 1).unwrap();
    assert!(remove_imported_in(&t.dir(), "demo").unwrap());
    assert!(!remove_imported_in(&t.dir(), "demo").unwrap());
    t.file("settings.json", "{}");
    for bad in [r"..\settings", "../settings", "a/b", "", "x.json", r"C:\Windows\win"] {
        assert!(!remove_imported_in(&t.dir(), bad).unwrap(), "{bad}");
    }
    assert!(t.exists("settings.json"));
    let sneaky = Imported { id: r"..\settings".into(), ..demo() };
    assert!(save_imported_in(&t.dir(), &sneaky, "x", 1).is_err());
}

#[test]
fn custom_locations_come_first_then_every_imported_rule() {
    let t = Tree::new("order");
    assert!(user_rules(None, &t.dir()).is_empty());
    save_imported_in(&t.dir(), &demo(), "d.xml", 1).unwrap();
    let locations = json!([t.p("work"), "nonsense", r"C:\Windows"]);
    let rules = user_rules(Some(&locations), &t.dir());
    assert_eq!(rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), [CUSTOM_RULE_ID, "imp_demo_cache"]);
    assert_eq!(paths(&rules[0], false), [t.p("work")]);
    assert!(rules[1].imported);
}

#[test]
fn a_hand_edited_imported_file_cannot_gain_an_action_or_shadow_a_built_in() {
    let t = Tree::new("evil");
    t.file(
        r"imported-cleaners\evil.json",
        &json!({ "id": "evil", "label": "Evil", "rules": [
            { "id": "imp_evil_x", "category": "Evil", "name": "X", "recommended": true, "is_safe": true,
              "confirmEveryTime": true, "requiresProgram": "Steam",
              "actions": [
                  { "type": "delete", "paths": ["D:\\a"], "userDefined": false },
                  { "type": "shell", "command": "format c:" },
                  { "type": "winreg", "key": "HKCU\\Software" },
                  { "type": "wipe.freespace" },
                  { "type": "delete", "paths": [5, null, "D:\\b"] }
              ] },
            { "id": "windows_temp", "name": "Shadows a built-in id", "actions": [{ "type": "delete", "paths": ["D:\\c"] }] },
            { "id": "imp_evil_noactions", "name": "No actions", "actions": [{ "type": "shell", "command": "x" }] },
            { "id": "imp_evil_x", "name": "A second of the same id", "actions": [{ "type": "delete", "paths": ["D:\\d"] }] }
        ] })
        .to_string(),
    );
    let rules = user_rules(None, &t.dir());
    let [rule] = rules.as_slice() else { panic!("{rules:?}") };
    assert_eq!(rule.id, "imp_evil_x");
    assert!(!rule.recommended && !rule.is_safe && !rule.confirm_every_time && rule.imported);
    assert_eq!(rule.requires_program, None);
    assert!(rule.actions.iter().all(|a| matches!(a, Action::Delete { user_defined: true, .. })));
    assert_eq!(paths(rule, false), [r"D:\a", r"D:\b"]);
}

// ------------------------------------------------------- scanned and cleaned

fn custom_rule(t: &Tree) -> Rule {
    custom::rule(&[t.p("work")]).unwrap()
}

#[test]
fn the_custom_rule_is_measured_and_lists_its_files() {
    let t = Tree::new("measure");
    t.file(r"work\a.tmp", "0123456789");
    let got = scanned(&custom_rule(&t), &CleanGuards::default());
    assert_eq!((got.file_count, got.size_bytes), (Some(1), Some(10)));
    let listed = got.files.unwrap();
    assert_eq!((listed[0].path.clone(), listed[0].size_bytes), (t.p(r"work\a.tmp"), 10));
}

#[test]
fn it_is_cleaned_into_quarantine_by_default_and_deleted_when_asked() {
    let t = Tree::new("modes");
    t.file(r"work\a.tmp", "0123456789");
    let moved = run(&t, &custom_rule(&t), &CleanGuards::default());
    assert_eq!(moved.moved_bytes, 10);
    assert!(!t.exists(r"work\a.tmp") && t.exists("quarantine"));
    t.file(r"work\b.tmp", "0123456789");
    let freed = run(&t, &custom_rule(&t), &CleanGuards { removal: Removal::Delete, ..CleanGuards::default() });
    assert_eq!(freed.freed_bytes, 10);
    assert!(!t.exists(r"work\b.tmp"));
}

#[test]
fn exclusions_and_the_recent_guard_hold_for_a_custom_location() {
    let t = Tree::new("guards");
    t.file(r"work\keep\k.dat", "k");
    t.file(r"work\a.tmp", "a");
    let guards =
        CleanGuards { removal: Removal::Delete, exclude_folders: vec![t.p(r"work\keep")], ..CleanGuards::default() };
    let got = scanned(&custom_rule(&t), &guards);
    assert_eq!((got.file_count, got.held_count), (Some(1), 1));
    run(&t, &custom_rule(&t), &guards);
    assert!(t.exists(r"work\keep\k.dat") && !t.exists(r"work\a.tmp"));
    t.file(r"work\fresh.tmp", "f");
    run(&t, &custom_rule(&t), &CleanGuards { skip_recent_hours: 24.0, ..guards });
    assert!(t.exists(r"work\fresh.tmp"));
}

#[test]
fn an_imported_search_for_files_does_not_take_a_folder_of_the_same_name() {
    let t = Tree::new("files");
    t.file(r"work\Data\inside.dat", "precious");
    t.file(r"work\Data.tmp", "tmp");
    let got = option(&delete("glob", &t.p(r"work\Data*")));
    run(&t, &got.rules[0], &CleanGuards { removal: Removal::Delete, ..CleanGuards::default() });
    assert!(!t.exists(r"work\Data.tmp") && t.exists(r"work\Data\inside.dat"));
}

/// Nothing under Windows is ever removed: the permanent remover is a recorder,
/// so even a guard that failed here would delete nothing.
#[test]
fn an_imported_rule_that_names_windows_is_refused_at_scan_and_removal() {
    let t = Tree::new("windows");
    let fonts = format!(r"{}\Fonts", std::env::var("SystemRoot").unwrap());
    let got = option(&delete("walk.all", &fonts));
    let scan = scanned(&got.rules[0], &CleanGuards::default());
    assert_eq!(scan.file_count, Some(0));
    assert!(scan.held_count > 0);

    let asked = std::cell::Cell::new(0usize);
    let remove = |candidates: &[Candidate], _: u32| {
        asked.set(asked.get() + candidates.len());
        (Vec::new(), Vec::new())
    };
    let store = t.store();
    let mut hooks = Hooks::new(&store);
    hooks.wipe = &no_wipe;
    hooks.remove = &remove;
    let guards = CleanGuards { removal: Removal::Delete, ..CleanGuards::default() };
    let result = execute_rule(&got.rules[0], &guards, &hooks, &Cancel::new(), &mut |_| {});
    assert_eq!((asked.get(), result.freed_bytes, result.moved_bytes), (0, 0, 0));
    assert!(result.skipped.iter().all(|h| h.reason.starts_with("protected")) && !result.skipped.is_empty());
    // And a saved location under Windows is not accepted at all.
    assert!(custom::normalize(Some(&json!([format!(r"{fonts}\*.ttf")]))).is_empty());
}

/// The elevated copy knows Prune's own rules only: the person's and imported
/// ones live in files that need no administrator rights to change.
#[test]
fn only_prunes_own_rules_are_sent_to_the_elevated_copy() {
    let own = parse_rules(r#"[{"id":"windows_temp","paths":["C:\\x"]}]"#).unwrap();
    let ids = ["imp_demo_cache", "windows_temp", CUSTOM_RULE_ID].map(str::to_owned);
    assert_eq!(elevatable(&ids, &own), ["windows_temp"]);
    assert!(elevatable(&ids[2..], &own).is_empty());
}
