//! The help strip at the top of every screen: Explain, and in Simple the
//! advanced controls folded under More options.
use accesskit::Role;
use prune_app::app::{App, Message, Startup};
use prune_app::screen::Screen;
use prune_app::settings::Msg as Set;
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

#[test]
fn simple_explains_a_screen_on_its_first_visit_only() {
    let mut a = app(simple());
    assert!(explaining(&a, Screen::Dashboard), "the first screen is a first visit");
    for screen in ALL.into_iter().skip(1) {
        go(&mut a, screen);
        assert!(explaining(&a, screen), "{screen:?}: {:?}", said(&a));
    }
    for screen in ALL {
        go(&mut a, screen);
        assert!(!explaining(&a, screen), "{screen:?} again");
        press(&mut a, "Explain");
        assert!(explaining(&a, screen), "{screen:?} when asked");
    }
}

#[test]
fn what_was_explained_is_remembered() {
    let mut a = app(simple());
    go(&mut a, Screen::Startup);
    let mut again = app(a.settings().clone());
    assert!(!explaining(&again, Screen::Dashboard));
    go(&mut again, Screen::Startup);
    assert!(!explaining(&again, Screen::Startup));
    go(&mut again, Screen::DiskMap);
    assert!(explaining(&again, Screen::DiskMap));
}

#[test]
fn choosing_simple_explains_the_screen_that_is_open() {
    let mut a = app(Settings::default());
    go(&mut a, Screen::Applications);
    let _ = a.update(Message::Settings(Set::Set("interfaceMode", "simple".into())));
    assert!(explaining(&a, Screen::Applications));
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
