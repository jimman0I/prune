//! Against a registry key of the test's own: never the real `Run`, menu or flags.
use std::sync::{Mutex, MutexGuard};

use super::captions::{CAPTIONS, captions_for};
use super::*;
use crate::settings::LANGUAGES;

static ONE: Mutex<()> = Mutex::new(());

struct Test {
    place: Place,
    _one_at_a_time: MutexGuard<'static, ()>,
}

const EXE: &str = r"C:\Apps\Prune\Prune.exe";

impl Test {
    fn new() -> Test {
        let guard = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let software = format!(r"Software\PruneTest-i-{:x}-{nanos:x}", std::process::id());
        Test { place: Place { exe: EXE.into(), software, installed: true }, _one_at_a_time: guard }
    }
    fn at(&self, exe: &str) -> Place {
        Place { exe: exe.into(), ..self.place.clone() }
    }
    fn set(&self, path: &str, name: &str, text: &str) {
        write(&self.place.key(path), &[(name, text)]).unwrap();
    }
    fn get(&self, path: &str, name: &str) -> Option<String> {
        read(&self.place.key(path), name)
    }
    fn has(&self, path: &str) -> bool {
        Key::open(Root::CurrentUser, &self.place.key(path)).is_some()
    }
    /// Windows' own mark: an even first byte is on.
    fn mark(&self, name: &str, first: u8) {
        let key = Key::create(Root::CurrentUser, &self.place.key(APPROVED_RUN)).unwrap();
        key.set_binary(name, &[first, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).unwrap();
    }
}

impl Drop for Test {
    fn drop(&mut self) {
        let _ = regexe::delete_key(&format!(r"HKCU\{}", self.place.software));
    }
}

#[test]
fn a_copy_that_is_not_installed_writes_nothing() {
    let t = Test::new();
    let place = Place { installed: false, ..t.place.clone() };
    assert_eq!(start_with_windows::set(&place, true, true), Err(Refused::Unsupported));
    assert_eq!(run_as_admin::set(&place, true), Err(Refused::Unsupported));
    assert_eq!(explorer_menu::set(&place, true, "en"), Err(Refused::Unsupported));
    assert!(!start_with_windows::status(&place).supported && !run_as_admin::status(&place).supported);
    assert_eq!(explorer_menu::status(&place, "en").unsupported, Some(explorer_menu::Reason::NotInstalled));
    assert!(Key::open(Root::CurrentUser, &t.place.software).is_none());
    assert!(!Place::system().installed, "a test build is not an installed copy");
}

#[test]
fn only_a_full_path_to_prune_is_prune() {
    assert!(is_prune(EXE) && is_prune(r"d:\x\PRUNE.EXE"));
    for bad in ["", "prune.exe", r"\\s\x\prune.exe", r"C:\x\notprune.exe", "C:\\x\n\\prune.exe"] {
        assert!(!is_prune(bad), "{bad}");
    }
}

/* ------------------------------------------------------------ sign-in */

#[test]
fn starting_at_sign_in_goes_on_and_off() {
    let t = Test::new();
    let on = start_with_windows::set(&t.place, true, true).unwrap();
    assert!(on.enabled && on.minimized && !on.foreign && !on.stale);
    assert_eq!(t.get(RUN, "Prune").as_deref(), Some(r#""C:\Apps\Prune\Prune.exe" --start-minimized"#));
    assert!(!start_with_windows::set(&t.place, true, false).unwrap().minimized);
    assert_eq!(t.get(RUN, "Prune").as_deref(), Some(r#""C:\Apps\Prune\Prune.exe""#));
    t.set(RUN, "Other", "x.exe");
    assert!(!start_with_windows::set(&t.place, false, false).unwrap().enabled);
    assert_eq!((t.get(RUN, "Prune"), t.get(RUN, "Other").as_deref()), (None, Some("x.exe")));
}

#[test]
fn an_entry_windows_switched_off_reads_as_off_and_turning_it_on_clears_that() {
    let t = Test::new();
    start_with_windows::set(&t.place, true, true).unwrap();
    t.mark("Prune", 3);
    let off = start_with_windows::status(&t.place);
    assert!(!off.enabled && off.disabled_by_windows);
    let on = start_with_windows::set(&t.place, true, true).unwrap();
    assert!(on.enabled && !on.disabled_by_windows);
}

#[test]
fn somebody_elses_entry_of_the_same_name_is_not_taken_out() {
    let t = Test::new();
    for theirs in [r#""C:\Other\thing.exe""#, r#""C:\Apps\Prune\Prune.exe" --something"#, "Prune.exe"] {
        t.set(RUN, "Prune", theirs);
        let now = start_with_windows::set(&t.place, false, false).unwrap();
        assert!(now.foreign && !now.enabled);
        assert_eq!(t.get(RUN, "Prune").as_deref(), Some(theirs));
    }
    assert!(start_with_windows::set(&t.place, true, true).unwrap().enabled, "asked for, it takes the name");
}

#[test]
fn a_moved_prune_repairs_its_entry_and_keeps_how_it_starts() {
    let t = Test::new();
    start_with_windows::set(&t.at(r"D:\Old\Prune.exe"), true, true).unwrap();
    assert!(start_with_windows::status(&t.place).stale);
    assert_eq!(start_with_windows::repair(&t.place), Ok(true));
    let now = start_with_windows::status(&t.place);
    assert!(!now.stale && now.minimized);
    assert_eq!(start_with_windows::repair(&t.place), Ok(false));
}

/* ------------------------------------------------------- administrator */

#[test]
fn the_administrator_flag_stands_beside_the_others() {
    use run_as_admin::{add_token, has_token, remove_token};
    assert_eq!(add_token(""), "~ RUNASADMIN");
    assert_eq!(add_token("~ HIGHDPIAWARE"), "~ HIGHDPIAWARE RUNASADMIN");
    assert_eq!(add_token("WIN7RTM"), "WIN7RTM RUNASADMIN");
    assert_eq!(add_token("~ RunAsAdmin X RUNASADMIN"), "~ RunAsAdmin X");
    assert_eq!(remove_token("~ RUNASADMIN"), "");
    assert_eq!(remove_token("~ runasadmin HIGHDPIAWARE"), "~ HIGHDPIAWARE");
    assert!(has_token("~ runasadmin") && !has_token("NOTRUNASADMIN"));

    let t = Test::new();
    const LAYERS: &str = r"Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers";
    assert!(run_as_admin::set(&t.place, true).unwrap().enabled);
    assert_eq!(t.get(LAYERS, EXE).as_deref(), Some("~ RUNASADMIN"));
    assert!(!run_as_admin::set(&t.place, false).unwrap().enabled);
    assert_eq!(t.get(LAYERS, EXE), None);
    t.set(LAYERS, EXE, "~ HIGHDPIAWARE");
    run_as_admin::set(&t.place, true).unwrap();
    run_as_admin::set(&t.place, false).unwrap();
    assert_eq!(t.get(LAYERS, EXE).as_deref(), Some("~ HIGHDPIAWARE"));
}

#[test]
fn administrator_and_sign_in_each_know_of_the_other() {
    let t = Test::new();
    start_with_windows::set(&t.place, true, true).unwrap();
    assert!(run_as_admin::set(&t.place, true).unwrap().starts_with_windows);
    assert!(start_with_windows::status(&t.place).run_as_admin);
    t.mark("Prune", 3);
    assert!(!run_as_admin::status(&t.place).starts_with_windows, "switched off, it does not start");
}

/* ----------------------------------------------------- right-click menu */

const SHRED: &str = r"Classes\*\shell\PruneShred";
const FIND: &str = r"Classes\lnkfile\shell\PruneFindProgram";

#[test]
fn the_menu_goes_in_whole_and_comes_out_whole() {
    let t = Test::new();
    // Another program's verb beside Prune's.
    t.set(r"Classes\exefile\shell\Theirs\command", "", "x");
    let on = explorer_menu::set(&t.place, true, "en").unwrap();
    assert!(on.enabled && !on.incomplete && !on.stale && !on.foreign);
    assert_eq!(t.get(SHRED, ""), Some(captions_for("en").shred));
    assert_eq!(t.get(SHRED, "Icon").as_deref(), Some(r#""C:\Apps\Prune\Prune.exe",0"#));
    let command = t.get(&format!(r"{FIND}\command"), "");
    assert_eq!(command.as_deref(), Some(r#""C:\Apps\Prune\Prune.exe" --find-program "%1""#));
    assert!(!explorer_menu::set(&t.place, false, "en").unwrap().enabled);
    assert!(!t.has(r"Classes\*") && !t.has(r"Classes\lnkfile") && t.has(r"Classes\exefile\shell\Theirs"));
}

#[test]
fn a_verb_that_is_not_prunes_is_kept_until_asked_for() {
    let t = Test::new();
    t.set(&format!(r"{SHRED}\command"), "", r#""C:\Other\x.exe" "%1""#);
    let now = explorer_menu::set(&t.place, false, "en").unwrap();
    assert!(now.foreign && !now.enabled && t.has(SHRED));
    let on = explorer_menu::set(&t.place, true, "en").unwrap();
    assert!(on.enabled && !on.foreign && !on.incomplete);
}

#[test]
fn a_menu_with_pieces_missing_says_so_and_half_a_verb_is_cleared_away() {
    let t = Test::new();
    explorer_menu::set(&t.place, true, "en").unwrap();
    delete_key(&t.place.key(FIND)).unwrap();
    assert!(explorer_menu::status(&t.place, "en").incomplete);
    t.set(FIND, "Icon", "x");
    explorer_menu::set(&t.place, false, "en").unwrap();
    assert!(!t.has(FIND) && !t.has(SHRED));
}

#[test]
fn the_menu_follows_a_move_and_a_new_language() {
    let t = Test::new();
    assert_eq!(explorer_menu::repair(&t.place, "en"), Ok(false), "nothing is made that was not asked for");
    explorer_menu::set(&t.at(r"D:\Old\Prune.exe"), true, "en").unwrap();
    assert!(explorer_menu::status(&t.place, "en").stale);
    assert_eq!(explorer_menu::repair(&t.place, "en"), Ok(true));
    assert!(!explorer_menu::status(&t.place, "en").stale);
    assert_eq!(explorer_menu::repair(&t.place, "el"), Ok(true));
    assert_eq!(t.get(SHRED, ""), Some(captions_for("el").shred));
    assert_eq!(explorer_menu::repair(&t.place, "el"), Ok(false));
}

#[test]
fn a_folder_no_command_line_can_name_gets_no_menu() {
    let t = Test::new();
    for exe in [r"C:\100%\Prune.exe".to_owned(), format!(r"C:\{}\Prune.exe", "x".repeat(400))] {
        let place = t.at(&exe);
        assert_eq!(explorer_menu::status(&place, "en").unsupported, Some(explorer_menu::Reason::UnsafePath));
        assert_eq!(explorer_menu::set(&place, true, "en"), Err(Refused::Unsupported));
    }
    assert!(!t.has("Classes"));
}

#[test]
fn every_language_has_its_own_menu_words() {
    assert_eq!(CAPTIONS.len(), LANGUAGES.len());
    for language in LANGUAGES {
        let words = captions_for(language);
        assert!(!words.shred.is_empty() && !words.find.is_empty() && words.shred != words.find, "{language}");
        assert!(language == "en" || words != captions_for("en"), "{language} is English");
    }
    assert_eq!(captions_for("xx"), captions_for("en"));
}
