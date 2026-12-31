//! "Freed" is said only of space that really came back. Files moved to
//! Quarantine or to the Recycle Bin still take it up until that is emptied.

use prune_app::app::App;
use prune_app::dashboard::effects::entry;
use prune_app::dashboard::words::entry_size;
use prune_app::disk_map::Ctx;
use prune_app::quarantine::words::details;
use prune_app::render::{Options, settings_app};
use prune_app::settings::fixture::Shot;
use prune_app::uninstall::result::freed_word;
use prune_core::i18n::FluentValue;
use prune_core::removal::model::Destination;
use serde_json::json;

fn app() -> App {
    settings_app(Shot::General, &Options::default())
}

fn ctx(app: &App) -> Ctx<'_> {
    Ctx { catalog: app.catalog(), palette: app.palette(), units: Default::default(), elevated: false, folded: false }
}

#[test]
fn only_a_permanent_delete_is_said_to_have_freed_space() {
    let app = app();
    assert_eq!(freed_word(Destination::Quarantine, app.catalog()), None);
    assert_eq!(freed_word(Destination::Recycle, app.catalog()), None);
    assert_eq!(freed_word(Destination::Permanent, app.catalog()).as_deref(), Some("freed"));
}

#[test]
fn what_was_only_moved_says_when_the_space_comes_back() {
    let app = app();
    let at = |d: &str| app.catalog().t(&format!("uninstallModal.result.where.{d}"), &[]);
    assert!(at("quarantine").contains("The space comes back when you empty it."), "{}", at("quarantine"));
    assert!(at("recycle").contains("when you empty the Recycle Bin"), "{}", at("recycle"));
    assert!(!at("permanent").contains("comes back"));
}

#[test]
fn a_batch_that_moved_things_does_not_say_it_freed_them() {
    let app = app();
    let said = |d: &str| {
        let args = ["programs", "items", "freed"].map(|k| (k, FluentValue::from(format!("<{k}>"))));
        app.catalog().t(&format!("batchUninstallModal.summary.{d}"), &args)
    };
    for place in ["quarantine", "recycle"] {
        assert!(!said(place).contains("freeing") && said(place).contains("<freed>"), "{}", said(place));
    }
    assert!(said("permanent").contains("freeing"));
}

#[test]
fn the_dashboard_says_freed_only_for_what_was_deleted() {
    let app = app();
    let line = |d: &str| entry_size(&entry(&json!({ "sizeBytes": 2048, "destination": d })), &ctx(&app));
    assert_eq!(line("quarantine"), "2 KB");
    assert_eq!(line("recycle"), "2 KB");
    assert_eq!(line("permanent"), "2 KB freed");
    // A line from before the destination was written down claims nothing.
    assert_eq!(entry_size(&entry(&json!({ "sizeBytes": 2048 })), &ctx(&app)), "2 KB");
}

#[test]
fn history_calls_it_a_size_unless_the_space_came_back() {
    let app = app();
    let named = |d: &str| {
        let e = json!({ "bytesFreed": 2048, "destination": d });
        let rows = details(&e, &ctx(&app));
        let row = rows.iter().find(|r| r.value == "2 KB").expect("no size row");
        row.name.clone()
    };
    assert_eq!(named("quarantine"), "Size");
    assert_eq!(named("recycle"), "Size");
    assert_eq!(named("permanent"), "Space freed");
}
