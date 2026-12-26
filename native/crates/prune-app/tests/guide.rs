//! The help strip at the top of every screen: Explain, which waits to be
//! pressed, and in Simple the advanced controls folded under More options.
use accesskit::Role;
use prune_app::app::{App, Message, Startup};
use prune_app::screen::Screen;
use prune_core::settings::Settings;

const ALL: [Screen; 21] = Screen::ORDER;

fn app(settings: Settings) -> App {
    App::new(Startup { settings, reduced_motion: true, ..Startup::default() })
}

fn simple() -> Settings {
    let mut s = Settings::default();
    s.set_rest("interfaceMode", "simple".into());
    s
}

fn go(a: &mut App, screen: Screen) {
    let _ = a.update(Message::Navigate(screen));
}

fn said(a: &App) -> Vec<String> {
    let words = |n: &accesskit::Node| {
        let text = if n.role() == Role::Label { n.value() } else { n.label() };
        text.unwrap_or_default().to_owned()
    };
    a.access_snapshot().page.iter().map(|(_, n)| words(n)).collect()
}

fn explaining(a: &App, screen: Screen) -> bool {
    let start = match screen {
        Screen::Dashboard => "This is your PC at a glance",
        Screen::DiskMap => "This shows which folders",
        Screen::Applications => "These are the programs",
        Screen::Startup => "These open by themselves",
        Screen::DeepClean => "This finds files your PC no longer needs",
        Screen::Duplicates => "This finds files that are exact copies",
        Screen::Quarantine => "What Prune removed waits here",
        Screen::BrokenShortcuts => "These shortcuts point to something",
        Screen::Installer => "This finds apps",
        Screen::Settings => "How Prune looks and behaves",
        Screen::Features => "Extra tabs you can add",
        Screen::Updates => "This asks Windows' own package manager",
        Screen::Games => "The games on this PC, biggest first",
        Screen::RestorePoints => "Restore points let Windows go back",
        Screen::Organizer => "Sorts the files in a folder",
        Screen::ScheduledClean => "Clears temporary files once a week",
        Screen::StorageWatch => "Notes how big your drives and folders are",
        Screen::StorageReport => "Sums up your disk on one page",
        Screen::SimilarPhotos => "Compares pictures that look alike",
        Screen::GameAnalyzer => "Records how smoothly a game runs",
        Screen::FreshSetup => "Ticks what you want changed on a new PC",
    };
    said(a).iter().any(|w| w.starts_with(start))
}

fn press(a: &mut App, name: &str) {
    let snap = a.access_snapshot();
    let id = snap.page.iter().find(|(_, n)| n.label() == Some(name)).map(|(id, _)| *id);
    let id = id.unwrap_or_else(|| panic!("no {name:?} in {:?}", said(a)));
    let _ = a.update(Message::Access(prune_app::access::Command::Press(id)));
}

fn has(a: &App, name: &str) -> bool {
    said(a).iter().any(|w| w == name)
}

#[test]
fn every_screen_can_be_explained_and_full_waits_to_be_asked() {
    let mut a = app(Settings::default());
    for screen in ALL {
        go(&mut a, screen);
        assert!(!explaining(&a, screen), "{screen:?} speaks unasked");
        assert!(!has(&a, "More options"), "{screen:?}: Full folds nothing");
        press(&mut a, "Explain");
        assert!(explaining(&a, screen), "{screen:?}: {:?}", said(&a));
        press(&mut a, "Explain");
        assert!(!explaining(&a, screen), "{screen:?}");
    }
}

/// Nobody is told what they did not ask about: Simple waits too.
#[test]
fn simple_waits_to_be_asked_and_leaving_puts_it_away() {
    let mut a = app(simple());
    for screen in ALL {
        go(&mut a, screen);
        assert!(!explaining(&a, screen), "{screen:?} speaks unasked");
        press(&mut a, "Explain");
        assert!(explaining(&a, screen), "{screen:?}: {:?}", said(&a));
    }
    go(&mut a, ALL[0]);
    assert!(!explaining(&a, ALL[0]), "it was asked for once, not for good");
}

#[test]
fn more_options_is_simple_s_and_folds_again_on_leaving() {
    let mut a = app(simple());
    go(&mut a, Screen::Applications);
    assert!(has(&a, "More options") && !a.unfolded());
    press(&mut a, "More options");
    assert!(a.unfolded() && has(&a, "Fewer options"));
    go(&mut a, Screen::Startup);
    assert!(!a.unfolded());
    go(&mut a, Screen::Settings);
    assert!(!has(&a, "More options"), "Settings has nothing to fold");
}
