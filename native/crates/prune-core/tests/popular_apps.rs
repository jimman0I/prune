//! The apps the Installer shows before anything is searched for.
use std::collections::HashSet;

use prune_core::popular::{APPS, Category};
use prune_core::winget::Source;

#[test]
fn every_category_has_apps_and_no_app_is_listed_twice() {
    for category in Category::ALL {
        assert!(APPS.iter().filter(|a| a.category == category).count() >= 4, "{category:?}");
    }
    let ids: HashSet<&str> = APPS.iter().map(|a| a.id).collect();
    assert_eq!(ids.len(), APPS.len());
}

#[test]
fn each_is_a_package_winget_can_be_asked_for() {
    for app in APPS {
        assert!(prune_core::winget::valid_id(app.id), "{}", app.id);
        // The Store's ids are one word, winget's own have a dot.
        assert_eq!(app.id.contains('.'), app.source == Source::Winget, "{}", app.id);
        let package = app.package();
        assert_eq!((package.id.as_str(), package.name.as_str()), (app.id, app.name));
        assert_eq!((package.source, package.version.as_str()), (app.source, ""));
    }
}

#[test]
fn the_list_is_the_whole_one() {
    assert_eq!(APPS.len(), 244);
    assert_eq!(APPS.iter().filter(|a| a.source == Source::MsStore).count(), 2);
}
