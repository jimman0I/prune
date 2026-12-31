//! The Installer module: what each press asks for. Nothing here starts winget
//! or opens a file; the work it asks for is looked at, not done.
use prune_app::installer::{Done, Effect, Installer, Msg, Said, Status};
use prune_core::popular::Category;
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
fn the_preview_is_the_popular_apps_with_nothing_chosen() {
    let preview = Installer::preview();
    assert!(preview.browsing() && preview.rows.is_empty());
}

#[test]
fn leaving_keeps_an_install_running() {
    let mut s = listed(&["A.A"]);
    s.update(Msg::TickAll);
    s.update(Msg::Ask);
    s.update(Msg::Install);
    s.left();
    assert_eq!(s.rows[0].status, Status::Installing);
}

#[test]
fn a_popular_app_is_picked_and_ticked_once_its_publisher_is_known() {
    let mut s = opened();
    assert!(s.browsing());
    let vlc = app("VideoLAN.VLC");
    assert_eq!(s.update(Msg::Pick(vlc.clone())), [Effect::Show(0, vlc.clone())]);
    assert!(s.picked(&vlc) && ticked(&s).is_empty(), "not before the publisher is there to see");
    assert!(s.browsing(), "the apps stay on screen");
    s.update(Msg::Shown(0, vlc.clone(), published()));
    assert_eq!(ticked(&s), ["VideoLAN.VLC"]);
    assert_eq!(s.chosen(), 1);
    // Pressed again, it is put back.
    assert_eq!(s.update(Msg::Pick(vlc.clone())), []);
    assert!(!s.picked(&vlc) && s.rows.is_empty());
}

#[test]
fn several_picks_are_each_asked_about_and_cleared_together() {
    let mut s = opened();
    for id in ["A.A", "B.B"] {
        assert_eq!(s.update(Msg::Pick(app(id))), [Effect::Show(0, app(id))]);
        s.update(Msg::Shown(0, app(id), published()));
    }
    assert_eq!(s.chosen(), 2);
    s.update(Msg::Ask);
    assert!(s.asking);
    assert_eq!(s.update(Msg::Clear), []);
    assert!(s.rows.is_empty() && !s.asking && s.browsing());
}

#[test]
fn a_search_replaces_the_picks_view_and_back_returns_to_the_apps() {
    let mut s = opened();
    s.update(Msg::Pick(app("A.A")));
    s.update(Msg::Shown(0, app("A.A"), published()));
    s.update(Msg::Query("x".into()));
    s.update(Msg::Search);
    assert!(!s.browsing());
    s.update(Msg::Found(1, Ok(vec![app("X.X")])));
    assert_eq!(s.rows.iter().map(|r| r.package.id.as_str()).collect::<Vec<_>>(), ["X.X", "A.A"], "a pick is kept");
    assert!(s.update(Msg::Back).is_empty());
    assert!(s.browsing() && s.query.is_empty());
    assert_eq!(s.rows.iter().map(|r| r.package.id.as_str()).collect::<Vec<_>>(), ["A.A"]);
    assert_eq!(ticked(&s), ["A.A"]);
}

#[test]
fn a_category_narrows_what_is_shown() {
    let mut s = opened();
    assert_eq!(s.category, None);
    s.update(Msg::Category(Some(Category::Games)));
    assert_eq!(s.category, Some(Category::Games));
}

#[test]
fn popular_apps_carry_their_own_icons() {
    let apps = prune_core::popular::APPS;
    let with = apps.iter().filter(|a| prune_app::installer::icons::of(a.id).is_some()).count();
    // The rest keep their first letter.
    assert_eq!(with, 37);
    assert!(prune_app::installer::icons::of("Unknown.Package").is_none());
}

fn names(s: &Installer, category: Category) -> Vec<&'static str> {
    s.shown(category).0.iter().map(|a| a.name).collect()
}

#[test]
fn a_long_group_is_folded_until_asked_for() {
    let mut s = opened();
    let (first, fold) = s.shown(Category::Utilities);
    assert!(first.len() == 8 && fold.is_some_and(|f| !f.open && f.total > 40), "{}", first.len());
    s.update(Msg::Unfold(Category::Utilities));
    let (all, fold) = s.shown(Category::Utilities);
    assert!(fold.is_some_and(|f| f.open && f.total == all.len()));
    s.update(Msg::Unfold(Category::Utilities));
    assert_eq!(s.shown(Category::Utilities).0.len(), 8);
    // A short group has nothing to unfold.
    assert!(s.shown(Category::Tools).1.is_none());
}

#[test]
fn a_picked_app_stays_in_sight_when_its_group_is_folded() {
    let mut s = opened();
    s.update(Msg::Unfold(Category::Utilities));
    let last = prune_core::popular::APPS.iter().rfind(|a| a.category == Category::Utilities).unwrap();
    s.update(Msg::Pick(last.package()));
    s.update(Msg::Unfold(Category::Utilities));
    assert_eq!(names(&s, Category::Utilities).len(), 9);
    assert!(names(&s, Category::Utilities).contains(&last.name));
}

#[test]
fn typing_narrows_the_list_and_one_group_chosen_shows_all_of_it() {
    let mut s = opened();
    s.update(Msg::Query("fire".into()));
    assert_eq!(names(&s, Category::Browsers), ["Firefox", "Firefox ESR"]);
    assert!(s.shown(Category::Browsers).1.is_none() && names(&s, Category::Games).is_empty());
    s.update(Msg::Query(String::new()));
    s.update(Msg::Category(Some(Category::Development)));
    let (all, fold) = s.shown(Category::Development);
    assert!(all.len() > 40 && fold.is_none());
}

#[test]
fn without_winget_the_apps_can_still_be_filtered() {
    use accesskit::{Action, Role};
    use prune_app::access::tree;
    use prune_app::app::{App, Message, Startup};
    use prune_app::screen::Screen;

    let mut settings = prune_core::settings::Settings::default();
    settings.set_rest("moduleInstaller", true.into());
    let mut app = App::new(Startup { settings, ..Startup::default() });
    let _ = app.update(Message::Navigate(Screen::Installer));
    let _ = app.update(Message::Installer(Msg::Looked(false)));

    let nodes = tree(&app.access_snapshot()).nodes;
    let named = |role: Role, name: &str| {
        let found = nodes.iter().find(|(_, n)| n.role() == role && n.label() == Some(name));
        found.unwrap_or_else(|| panic!("no {role:?} \"{name}\"")).1.clone()
    };
    let field = named(Role::SearchInput, "Search winget");
    assert!(field.supports_action(Action::SetValue), "the box filters Prune's own list");
    assert!(named(Role::Button, "Search").is_disabled(), "winget itself cannot be asked");
}
