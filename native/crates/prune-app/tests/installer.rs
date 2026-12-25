//! The Installer module: what each press asks for. Nothing here starts winget
//! or opens a file; the work it asks for is looked at, not done.
use prune_app::installer::{Done, Effect, Installer, Msg, Said, Status};
use prune_core::winget::{Details, Outcome, Package, Source};

fn app(id: &str) -> Package {
    Package { id: id.into(), name: id.into(), version: "1".into(), source: Source::Winget }
}

fn published() -> Details {
    Details { publisher: Some("Someone".into()), version: Some("2".into()) }
}

fn opened() -> Installer {
    let mut s = Installer::default();
    assert_eq!(s.opened(), [Effect::Look]);
    assert_eq!(s.opened(), [], "once is enough");
    assert_eq!(s.update(Msg::Looked(true)), []);
    s
}

/// A list of these, with every publisher answered.
fn listed(ids: &[&str]) -> Installer {
    let mut s = opened();
    assert_eq!(s.update(Msg::Open), [Effect::PickList]);
    let effects = s.update(Msg::Opened(Ok(Some(("apps.json".into(), ids.iter().map(|i| app(i)).collect())))));
    for id in ids {
        s.update(Msg::Shown(1, app(id), published()));
    }
    assert!(!effects.is_empty());
    s
}

fn ticked(s: &Installer) -> Vec<&str> {
    s.rows.iter().filter(|r| r.ticked).map(|r| r.package.id.as_str()).collect()
}

#[test]
fn a_search_asks_for_publishers_a_few_at_a_time() {
    let mut s = opened();
    s.update(Msg::Query("  ".into()));
    assert_eq!(s.update(Msg::Search), [], "nothing to search for");
    s.update(Msg::Query("vlc".into()));
    assert_eq!(s.update(Msg::Search), [Effect::Search(1, "vlc".into())]);
    let found: Vec<Package> = (0..6).map(|i| app(&format!("a.b{i}"))).collect();
    let asked = s.update(Msg::Found(1, Ok(found.clone())));
    assert_eq!(asked, found[..4].iter().map(|p| Effect::Show(1, p.clone())).collect::<Vec<_>>());
    assert_eq!(s.update(Msg::Shown(1, found[1].clone(), published())), [Effect::Show(1, found[4].clone())]);
    assert_eq!(s.rows[1].details, Some(published()));
    assert!(ticked(&s).is_empty(), "nothing is ticked for the person");
}

#[test]
fn an_older_search_is_dropped() {
    let mut s = opened();
    s.update(Msg::Query("a".into()));
    s.update(Msg::Search);
    s.update(Msg::Query("b".into()));
    assert_eq!(s.update(Msg::Search), [Effect::Search(2, "b".into())]);
    assert_eq!(s.update(Msg::Found(1, Ok(vec![app("Old.App")]))), []);
    assert!(s.rows.is_empty() && s.searching);
}

#[test]
fn an_app_cannot_be_ticked_before_its_publisher_is_shown() {
    let mut s = opened();
    s.update(Msg::Query("x".into()));
    s.update(Msg::Search);
    s.update(Msg::Found(1, Ok(vec![app("A.A")])));
    s.update(Msg::Tick(app("A.A")));
    assert!(ticked(&s).is_empty());
    // Unknown is an answer, and is shown as one.
    s.update(Msg::Shown(1, app("A.A"), Details::default()));
    s.update(Msg::Tick(app("A.A")));
    assert_eq!(ticked(&s), ["A.A"]);
    s.update(Msg::Tick(app("A.A")));
    assert!(ticked(&s).is_empty());
}

#[test]
fn installing_is_asked_about_and_then_goes_one_at_a_time() {
    let mut s = listed(&["A.A", "B.B", "C.C"]);
    assert_eq!(s.update(Msg::Ask), []);
    assert!(!s.asking, "nothing is ticked");
    s.update(Msg::TickAll);
    assert_eq!(s.update(Msg::Install), [], "not without being asked first");
    s.update(Msg::Ask);
    assert!(s.asking);
    assert_eq!(s.update(Msg::Install), [Effect::Install(app("A.A"))]);
    assert_eq!(s.rows[0].status, Status::Installing);
    assert_eq!(s.rows[1].status, Status::Waiting);
    // The list stays as it is while winget works.
    assert_eq!(s.update(Msg::Open), []);
    assert_eq!(s.update(Msg::Install), []);
    s.update(Msg::Query("x".into()));
    assert_eq!(s.update(Msg::Search), []);
    assert_eq!(s.update(Msg::Installed(app("A.A"), Outcome::Already)), [Effect::Install(app("B.B"))]);
    let failed = Outcome::Failed("exit code 1".into());
    assert_eq!(s.update(Msg::Installed(app("B.B"), failed)), [Effect::Install(app("C.C"))]);
    let end = s.update(Msg::Installed(app("C.C"), Outcome::Installed));
    assert_eq!(end, [Effect::Say(Said::Done(Done { installed: 2, failed: 1 }))]);
    assert_eq!(s.rows[1].status, Status::Failed("exit code 1".into()));
    // What failed stays ticked, to try again; what is there is not.
    assert_eq!(ticked(&s), ["B.B"]);
}

#[test]
fn stopping_lets_the_one_being_installed_finish() {
    let mut s = listed(&["A.A", "B.B"]);
    s.update(Msg::TickAll);
    s.update(Msg::Ask);
    s.update(Msg::Install);
    assert_eq!(s.update(Msg::Stop), []);
    assert_eq!((&s.rows[0].status, &s.rows[1].status), (&Status::Installing, &Status::Idle));
    let end = s.update(Msg::Installed(app("A.A"), Outcome::Installed));
    assert_eq!(end, [Effect::Say(Said::Done(Done { installed: 1, failed: 0 }))]);
}

#[test]
fn without_winget_nothing_is_asked_of_it() {
    let mut s = Installer::default();
    s.opened();
    s.update(Msg::Looked(false));
    s.update(Msg::Query("vlc".into()));
    assert_eq!(s.update(Msg::Search), []);
    assert_eq!(s.update(Msg::Open), []);
    assert_eq!(s.update(Msg::Save), []);
}

#[test]
fn saving_says_how_many_and_where() {
    let mut s = opened();
    assert_eq!(s.update(Msg::Save), [Effect::PickSave]);
    assert_eq!(s.update(Msg::Save), [], "one at a time");
    let effects = s.update(Msg::Saved(Ok(Some(("apps.json".into(), 12)))));
    assert_eq!(effects, [Effect::Say(Said::Saved { name: "apps.json".into(), count: 12 })]);
    assert_eq!(s.update(Msg::Save), [Effect::PickSave]);
    assert_eq!(s.update(Msg::Saved(Ok(None))), []);
}

#[test]
fn the_preview_shows_made_up_apps_and_asks_for_nothing() {
    let mut s = Installer::default();
    assert_eq!(s.update(Msg::Preview), []);
    assert!(s.sample && s.rows.len() >= 3);
    for msg in [Msg::Search, Msg::Open, Msg::Save, Msg::TickAll, Msg::Ask, Msg::Install] {
        assert_eq!(s.update(msg), []);
    }
    assert_eq!(s.update(Msg::SwitchOn), [Effect::SwitchOn, Effect::Look]);
    assert!(!s.sample && s.rows.is_empty());
}

#[test]
fn leaving_puts_a_preview_away_but_keeps_an_install_running() {
    let mut s = listed(&["A.A"]);
    s.update(Msg::TickAll);
    s.update(Msg::Ask);
    s.update(Msg::Install);
    s.left();
    assert_eq!(s.rows[0].status, Status::Installing);
    let mut preview = Installer::default();
    preview.update(Msg::Preview);
    preview.left();
    assert!(!preview.sample && preview.rows.is_empty());
}
