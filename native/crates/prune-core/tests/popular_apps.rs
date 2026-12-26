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
fn each_is_a_winget_package_with_an_id_winget_can_be_asked_for() {
    for app in APPS {
        assert!(app.id.contains('.') && !app.id.contains(' '), "{}", app.id);
        let package = app.package();
        assert_eq!((package.id.as_str(), package.name.as_str()), (app.id, app.name));
        assert_eq!((package.source, package.version.as_str()), (Source::Winget, ""));
    }
}
