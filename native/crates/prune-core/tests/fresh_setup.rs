//! Fresh PC setup: tick-box tweaks that can be taken back, and the preinstalled
//! apps it knows. Writes go under a throwaway `HKCU\Software\PruneTest-*` key.
use prune_core::fresh_setup::{Journal, TWEAKS, apply, extras, is_done, undo};

struct Base(String);

impl Base {
    fn new(name: &str) -> Base {
        Base(format!("Software\\PruneTest-{:x}-{name}\\", std::process::id()))
    }
}

impl Drop for Base {
    fn drop(&mut self) {
        let key = format!("HKCU\\{}", self.0.trim_end_matches('\\'));
        let _ = prune_core::removal::regexe::delete_key(&key);
    }
}

#[test]
fn every_tweak_applies_and_comes_back_off() {
    let base = Base::new("fresh");
    let mut journal = Journal::default();
    for tweak in &TWEAKS {
        assert!(!is_done(&base.0, tweak.id), "{}", tweak.id);
        apply(&base.0, tweak.id, &mut journal).unwrap();
        assert!(is_done(&base.0, tweak.id) && journal.applied(tweak.id), "{}", tweak.id);
    }
    for tweak in &TWEAKS {
        undo(&base.0, tweak.id, &mut journal).unwrap();
        assert!(!is_done(&base.0, tweak.id) && !journal.applied(tweak.id), "{}", tweak.id);
    }
}

#[test]
fn only_apps_it_knows_are_listed() {
    let installed = [
        ("Microsoft.BingNews", "Microsoft.BingNews_1_x64__a", "News"),
        ("Microsoft.WindowsCalculator", "Microsoft.WindowsCalculator_1_x64__a", "Calculator"),
        ("Microsoft.MicrosoftSolitaireCollection", "Sol_1", "Solitaire"),
    ];
    let found = extras(installed.into_iter());
    let names: Vec<&str> = found.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["News", "Solitaire"]);
    assert_eq!(found[1].full_name, "Sol_1");
}
